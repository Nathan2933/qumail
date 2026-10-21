//! Request middleware: correlation ids, request logs and Idempotency-Key.

use std::time::Instant;

use actix_web::body::{to_bytes, BoxBody, MessageBody};
use actix_web::dev::{Payload, ServiceRequest, ServiceResponse};
use actix_web::http::header::{HeaderName, HeaderValue, CONTENT_TYPE, LOCATION};
use actix_web::http::{Method, StatusCode};
use actix_web::middleware::Next;
use actix_web::web::{Bytes, Data};
use actix_web::{HttpMessage, HttpResponse, ResponseError};
use sha2::{Digest, Sha256};
use sqlx::Row;
use tracing::{info, warn, Instrument};
use uuid::Uuid;

use crate::error::AppError;
use crate::AppState;

pub const CORRELATION_HEADER: &str = "x-correlation-id";
pub const IDEMPOTENCY_HEADER: &str = "idempotency-key";
pub const REPLAYED_HEADER: &str = "idempotent-replayed";

/// The correlation id of the current request, available as a request extension.
#[derive(Debug, Clone)]
pub struct CorrelationId(pub String);

fn usable_header_value(value: &str, max: usize) -> bool {
    !value.is_empty() && value.len() <= max && value.chars().all(|c| c.is_ascii_graphic())
}

/// Passes `X-Correlation-Id` through (or makes one), puts it on the response,
/// and writes one JSON log line per request inside a span carrying the id.
pub async fn correlation(
    req: ServiceRequest,
    next: Next<impl MessageBody + 'static>,
) -> Result<ServiceResponse<impl MessageBody>, actix_web::Error> {
    let id = req
        .headers()
        .get(CORRELATION_HEADER)
        .and_then(|v| v.to_str().ok())
        .filter(|v| usable_header_value(v, 128))
        .map(str::to_string)
        .unwrap_or_else(|| Uuid::new_v4().to_string());
    req.extensions_mut().insert(CorrelationId(id.clone()));

    let span = tracing::info_span!(
        "request",
        correlation_id = %id,
        method = %req.method(),
        path = %req.path(),
    );
    let started = Instant::now();
    let mut res = next.call(req).instrument(span.clone()).await?;
    let status = res.status().as_u16();
    span.in_scope(|| {
        let latency_ms = started.elapsed().as_secs_f64() * 1000.0;
        if status >= 500 {
            warn!(status, latency_ms, "request finished");
        } else {
            info!(status, latency_ms, "request finished");
        }
    });
    if let Ok(value) = HeaderValue::from_str(&id) {
        res.headers_mut().insert(HeaderName::from_static(CORRELATION_HEADER), value);
    }
    Ok(res)
}

pub fn correlation_id(req: &actix_web::HttpRequest) -> String {
    req.extensions()
        .get::<CorrelationId>()
        .map(|c| c.0.clone())
        .unwrap_or_else(|| Uuid::new_v4().to_string())
}

/// Clients pick a new multipart boundary for every send, so a retried upload
/// would never match. Swap the boundary for a fixed marker before hashing.
fn normalize_multipart(content_type: &str, body: &[u8]) -> Vec<u8> {
    let boundary = content_type
        .split(';')
        .find_map(|p| p.trim().strip_prefix("boundary="))
        .map(|b| b.trim_matches('"'))
        .filter(|b| !b.is_empty());
    let Some(boundary) = boundary else {
        return body.to_vec();
    };
    let needle = boundary.as_bytes();
    let mut out = Vec::with_capacity(body.len());
    let mut i = 0;
    while i < body.len() {
        if body[i..].starts_with(needle) {
            out.extend_from_slice(b"BOUNDARY");
            i += needle.len();
        } else {
            out.push(body[i]);
            i += 1;
        }
    }
    out
}

fn reply(req: ServiceRequest, err: AppError) -> ServiceResponse<BoxBody> {
    req.into_response(err.error_response())
}

/// `Idempotency-Key` for every POST.
///
/// * First time a key is seen, the request runs and its response is stored.
/// * Same key, same request: the stored response comes back with
///   `Idempotent-Replayed: true` and nothing runs again.
/// * Same key, different request: `409 IDEMPOTENCY_KEY_REUSED`.
/// * Same key while the first request is still running:
///   `409 IDEMPOTENCY_REQUEST_IN_PROGRESS` (retryable).
///
/// 5xx responses are not stored, so a failed request can be retried with the
/// same key.
pub async fn idempotency(
    mut req: ServiceRequest,
    next: Next<impl MessageBody + 'static>,
) -> Result<ServiceResponse<BoxBody>, actix_web::Error> {
    if req.method() != Method::POST {
        return next.call(req).await.map(|r| r.map_into_boxed_body());
    }
    let Some(raw_key) = req.headers().get(IDEMPOTENCY_HEADER).cloned() else {
        return next.call(req).await.map(|r| r.map_into_boxed_body());
    };
    let key = match raw_key.to_str() {
        Ok(k) if usable_header_value(k, 255) => k.to_string(),
        _ => {
            return Ok(reply(
                req,
                AppError::coded(
                    StatusCode::BAD_REQUEST,
                    "INVALID_IDEMPOTENCY_KEY",
                    "Idempotency-Key must be 1 to 255 visible ASCII characters",
                ),
            ))
        }
    };
    let Some(state) = req.app_data::<Data<AppState>>().cloned() else {
        return next.call(req).await.map(|r| r.map_into_boxed_body());
    };

    let body = match req.extract::<Bytes>().await {
        Ok(b) => b,
        Err(e) => return Ok(req.error_response(e)),
    };
    let mut hasher = Sha256::new();
    hasher.update(req.method().as_str());
    hasher.update(b"\n");
    hasher.update(req.uri().path_and_query().map(|p| p.as_str()).unwrap_or(""));
    hasher.update(b"\n");
    let content_type = req.headers().get(CONTENT_TYPE).and_then(|v| v.to_str().ok()).unwrap_or("");
    hasher.update(content_type.split(';').next().unwrap_or("").trim());
    hasher.update(b"\n");
    hasher.update(normalize_multipart(content_type, &body));
    let fingerprint = hex::encode(hasher.finalize());
    req.set_payload(Payload::from(body));

    let pool = &state.pool;
    let now = chrono::Utc::now();
    let cutoff = (now - chrono::Duration::hours(state.config.idempotency_ttl_hours)).to_rfc3339();
    let _ = sqlx::query("DELETE FROM idempotency_keys WHERE created_at < ?").bind(&cutoff).execute(pool).await;

    let inserted = sqlx::query(
        "INSERT OR IGNORE INTO idempotency_keys (key, fingerprint, state, created_at) VALUES (?, ?, 'in_progress', ?)",
    )
    .bind(&key)
    .bind(&fingerprint)
    .bind(now.to_rfc3339())
    .execute(pool)
    .await;
    let inserted = match inserted {
        Ok(r) => r.rows_affected() == 1,
        Err(e) => return Ok(reply(req, AppError::Database(e))),
    };

    if !inserted {
        let row = sqlx::query(
            "SELECT fingerprint, state, status_code, content_type, location, body FROM idempotency_keys WHERE key = ?",
        )
        .bind(&key)
        .fetch_optional(pool)
        .await;
        let row = match row {
            Ok(Some(row)) => row,
            Ok(None) => {
                return Ok(reply(
                    req,
                    AppError::coded(StatusCode::CONFLICT, "IDEMPOTENCY_REQUEST_IN_PROGRESS", "Retry this request")
                        .with_retryable(true),
                ))
            }
            Err(e) => return Ok(reply(req, AppError::Database(e))),
        };
        let stored_fingerprint: String = row.get(0);
        let stored_state: String = row.get(1);
        if stored_fingerprint != fingerprint {
            return Ok(reply(
                req,
                AppError::coded(
                    StatusCode::CONFLICT,
                    "IDEMPOTENCY_KEY_REUSED",
                    "This Idempotency-Key was already used with a different request",
                )
                .with_retryable(false)
                .with_details(serde_json::json!({ "idempotency_key": key })),
            ));
        }
        if stored_state != "done" {
            return Ok(reply(
                req,
                AppError::coded(
                    StatusCode::CONFLICT,
                    "IDEMPOTENCY_REQUEST_IN_PROGRESS",
                    "A request with this Idempotency-Key is still running",
                )
                .with_retryable(true),
            ));
        }
        let status = StatusCode::from_u16(row.get::<i64, _>(2) as u16).unwrap_or(StatusCode::OK);
        let mut res = HttpResponse::build(status);
        if let Some(ct) = row.get::<Option<String>, _>(3) {
            res.insert_header((CONTENT_TYPE, ct));
        }
        if let Some(loc) = row.get::<Option<String>, _>(4) {
            res.insert_header((LOCATION, loc));
        }
        res.insert_header((REPLAYED_HEADER, "true"));
        let body: Vec<u8> = row.get::<Option<Vec<u8>>, _>(5).unwrap_or_default();
        return Ok(req.into_response(res.body(body)));
    }

    let res = match next.call(req).await {
        Ok(res) => res,
        Err(e) => {
            let _ = sqlx::query("DELETE FROM idempotency_keys WHERE key = ?").bind(&key).execute(pool).await;
            return Err(e);
        }
    };
    let (http_req, http_res) = res.into_parts();
    let status = http_res.status();
    let content_type = http_res.headers().get(CONTENT_TYPE).and_then(|v| v.to_str().ok()).map(str::to_string);
    let location = http_res.headers().get(LOCATION).and_then(|v| v.to_str().ok()).map(str::to_string);
    let (head, body) = http_res.into_parts();
    let bytes = match to_bytes(body).await {
        Ok(b) => b,
        Err(_) => {
            let _ = sqlx::query("DELETE FROM idempotency_keys WHERE key = ?").bind(&key).execute(pool).await;
            return Ok(ServiceResponse::new(http_req, AppError::Internal.error_response()));
        }
    };

    if status.is_server_error() {
        let _ = sqlx::query("DELETE FROM idempotency_keys WHERE key = ?").bind(&key).execute(pool).await;
    } else {
        let _ = sqlx::query(
            "UPDATE idempotency_keys SET state = 'done', status_code = ?, content_type = ?, location = ?, body = ? WHERE key = ?",
        )
        .bind(status.as_u16() as i64)
        .bind(content_type)
        .bind(location)
        .bind(bytes.to_vec())
        .bind(&key)
        .execute(pool)
        .await;
    }

    let mut res = head.set_body(bytes).map_into_boxed_body();
    res.headers_mut().insert(HeaderName::from_static(REPLAYED_HEADER), HeaderValue::from_static("false"));
    Ok(ServiceResponse::new(http_req, res))
}
