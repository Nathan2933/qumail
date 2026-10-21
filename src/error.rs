//! One error shape for the whole API:
//!
//! ```json
//! {"error": {"code": "UPPER_SNAKE_CASE", "message": "...", "retryable": false, "details": {}}}
//! ```
//!
//! Handler errors go through [`AppError`]. Errors raised by actix itself
//! (bad JSON, unknown route, payload too large) are rewritten into the same
//! shape by [`json_error_handlers`] and the extractor configs in `lib.rs`.

use actix_web::body::{BoxBody, MessageBody};
use actix_web::dev::ServiceResponse;
use actix_web::http::header::{self, HeaderValue};
use actix_web::middleware::{ErrorHandlerResponse, ErrorHandlers};
use actix_web::{error::ResponseError, http::StatusCode, HttpResponse};
use serde::Serialize;
use serde_json::{json, Value};

#[derive(Debug, thiserror::Error)]
pub enum AppError {
    #[error("Database error: {0}")]
    Database(#[from] sqlx::Error),

    #[error("Cryptographic error: {0}")]
    Crypto(String),

    #[error("{0}")]
    Auth(String),

    #[error("{0}")]
    Validation(String),

    #[error("{0}")]
    NotFound(String),

    #[error("Internal server error")]
    Internal,

    /// Anything that needs its own code, status or details.
    #[error("{message}")]
    Coded {
        status: StatusCode,
        code: &'static str,
        message: String,
        retryable: bool,
        details: Value,
    },
}

impl AppError {
    pub fn coded(status: StatusCode, code: &'static str, message: impl Into<String>) -> Self {
        AppError::Coded {
            status,
            code,
            message: message.into(),
            retryable: status.is_server_error() || status == StatusCode::TOO_MANY_REQUESTS,
            details: json!({}),
        }
    }

    pub fn with_details(self, details: Value) -> Self {
        match self {
            AppError::Coded { status, code, message, retryable, .. } => {
                AppError::Coded { status, code, message, retryable, details }
            }
            other => other,
        }
    }

    pub fn with_retryable(self, retryable: bool) -> Self {
        match self {
            AppError::Coded { status, code, message, details, .. } => {
                AppError::Coded { status, code, message, retryable, details }
            }
            other => other,
        }
    }

    fn is_unique_violation(&self) -> bool {
        matches!(self, AppError::Database(sqlx::Error::Database(e)) if e.is_unique_violation())
    }

    pub fn code(&self) -> &'static str {
        match self {
            _ if self.is_unique_violation() => "ALREADY_EXISTS",
            AppError::Database(_) => "DATABASE_ERROR",
            AppError::Crypto(_) => "CRYPTO_ERROR",
            AppError::Auth(_) => "UNAUTHORIZED",
            AppError::Validation(_) => "VALIDATION_ERROR",
            AppError::NotFound(_) => "NOT_FOUND",
            AppError::Internal => "INTERNAL_ERROR",
            AppError::Coded { code, .. } => code,
        }
    }

    pub fn retryable(&self) -> bool {
        match self {
            _ if self.is_unique_violation() => false,
            AppError::Database(_) | AppError::Internal => true,
            AppError::Coded { retryable, .. } => *retryable,
            _ => false,
        }
    }

    fn details(&self) -> Value {
        match self {
            AppError::Coded { details, .. } => details.clone(),
            _ => json!({}),
        }
    }

    /// The message clients see. Database errors are not echoed back.
    fn public_message(&self) -> String {
        match self {
            _ if self.is_unique_violation() => "A record with these values already exists".to_string(),
            AppError::Database(_) => "The database could not complete the request".to_string(),
            other => other.to_string(),
        }
    }
}

#[derive(Debug, Serialize)]
pub struct ErrorBody {
    pub code: String,
    pub message: String,
    pub retryable: bool,
    pub details: Value,
}

#[derive(Debug, Serialize)]
pub struct ErrorEnvelope {
    pub error: ErrorBody,
}

pub fn error_json(code: &str, message: impl Into<String>, retryable: bool, details: Value) -> Value {
    json!({ "error": { "code": code, "message": message.into(), "retryable": retryable, "details": details } })
}

impl ResponseError for AppError {
    fn status_code(&self) -> StatusCode {
        match self {
            _ if self.is_unique_violation() => StatusCode::CONFLICT,
            AppError::Database(_) => StatusCode::SERVICE_UNAVAILABLE,
            AppError::Crypto(_) => StatusCode::INTERNAL_SERVER_ERROR,
            AppError::Auth(_) => StatusCode::UNAUTHORIZED,
            AppError::Validation(_) => StatusCode::BAD_REQUEST,
            AppError::NotFound(_) => StatusCode::NOT_FOUND,
            AppError::Internal => StatusCode::INTERNAL_SERVER_ERROR,
            AppError::Coded { status, .. } => *status,
        }
    }

    fn error_response(&self) -> HttpResponse {
        if let AppError::Database(e) = self {
            tracing::error!(error = %e, "database error");
        }
        HttpResponse::build(self.status_code()).json(ErrorEnvelope {
            error: ErrorBody {
                code: self.code().to_string(),
                message: self.public_message(),
                retryable: self.retryable(),
                details: self.details(),
            },
        })
    }
}

/// Code used when actix (not a handler) produced the error response.
pub fn code_for_status(status: StatusCode) -> &'static str {
    match status {
        StatusCode::BAD_REQUEST => "BAD_REQUEST",
        StatusCode::UNAUTHORIZED => "UNAUTHORIZED",
        StatusCode::FORBIDDEN => "FORBIDDEN",
        StatusCode::NOT_FOUND => "ROUTE_NOT_FOUND",
        StatusCode::METHOD_NOT_ALLOWED => "METHOD_NOT_ALLOWED",
        StatusCode::CONFLICT => "CONFLICT",
        StatusCode::PAYLOAD_TOO_LARGE => "PAYLOAD_TOO_LARGE",
        StatusCode::UNSUPPORTED_MEDIA_TYPE => "UNSUPPORTED_MEDIA_TYPE",
        StatusCode::TOO_MANY_REQUESTS => "RATE_LIMITED",
        StatusCode::SERVICE_UNAVAILABLE => "SERVICE_UNAVAILABLE",
        s if s.is_server_error() => "INTERNAL_ERROR",
        _ => "REQUEST_FAILED",
    }
}

/// Rewrites any 4xx/5xx response that is not already JSON into the standard
/// error shape. Handler errors are JSON already and pass through untouched.
pub fn json_error_handlers<B: MessageBody + 'static>() -> ErrorHandlers<B> {
    ErrorHandlers::new().default_handler(|res: ServiceResponse<B>| {
        let is_json = res
            .headers()
            .get(header::CONTENT_TYPE)
            .and_then(|v| v.to_str().ok())
            .map(|v| v.starts_with("application/json"))
            .unwrap_or(false);
        if is_json {
            return Ok(ErrorHandlerResponse::Response(res.map_into_left_body()));
        }

        let status = res.status();
        let (req, mut res) = res.into_parts();
        let message = res
            .error()
            .map(|e| e.to_string())
            .filter(|m| !m.is_empty())
            .unwrap_or_else(|| status.canonical_reason().unwrap_or("Request failed").to_string());
        let (message, details) = match status {
            StatusCode::NOT_FOUND | StatusCode::METHOD_NOT_ALLOWED => (
                format!("{} {}: {}", req.method(), req.path(), message),
                json!({ "method": req.method().as_str(), "path": req.path() }),
            ),
            _ => (message, json!({})),
        };
        let body = error_json(
            code_for_status(status),
            message,
            status.is_server_error() || status == StatusCode::TOO_MANY_REQUESTS,
            details,
        )
        .to_string();
        res.headers_mut()
            .insert(header::CONTENT_TYPE, HeaderValue::from_static("application/json"));
        let res = res.set_body(BoxBody::new(body));
        Ok(ErrorHandlerResponse::Response(
            ServiceResponse::new(req, res).map_into_right_body(),
        ))
    })
}

pub type Result<T> = std::result::Result<T, AppError>;
