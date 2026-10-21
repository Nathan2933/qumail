use actix_multipart::Multipart;
use actix_web::http::header::{ContentType, CONTENT_TYPE, LOCATION};
use actix_web::http::StatusCode;
use actix_web::{web, HttpRequest, HttpResponse};
use futures_util::StreamExt;
use serde::Deserialize;
use serde_json::json;
use uuid::Uuid;

use crate::error::{AppError, Result};
use crate::jobs::{BenchmarkRequest, EncryptFileRequest, JobSpec};
use crate::middleware::correlation_id;
use crate::storage::safe_file_name;
use crate::AppState;

fn accepted(state: &AppState, req: &HttpRequest, job_id: &str) -> HttpResponse {
    let url = format!("{}/api/v1/jobs/{}", state.config.base_url_for(req), job_id);
    HttpResponse::Accepted()
        .insert_header((LOCATION, url.clone()))
        .json(json!({ "job_id": job_id, "status": "queued", "links": { "self": url } }))
}

async fn create_benchmark(
    state: web::Data<AppState>,
    req: HttpRequest,
    body: web::Json<BenchmarkRequest>,
) -> Result<HttpResponse> {
    let id = state.jobs.submit(JobSpec::Benchmark(body.into_inner()), &correlation_id(&req)).await?;
    Ok(accepted(&state, &req, &id))
}

#[derive(Deserialize)]
struct EncryptFileJson {
    recipient_email: String,
    sender_email: Option<String>,
    file_url: String,
    callback_url: Option<String>,
}

/// Takes either a multipart upload (`file`, `recipient_email`, optional
/// `sender_email` and `callback_url`) or JSON with a `file_url`.
async fn create_encrypt_file(
    state: web::Data<AppState>,
    req: HttpRequest,
    mut payload: web::Payload,
) -> Result<HttpResponse> {
    let content_type = req
        .headers()
        .get(CONTENT_TYPE)
        .and_then(|v| v.to_str().ok())
        .unwrap_or("")
        .to_ascii_lowercase();
    let limit = state.config.max_upload_bytes;
    let job_id = Uuid::new_v4().to_string();

    let spec = if content_type.starts_with("multipart/form-data") {
        let mut form = Multipart::new(req.headers(), payload);
        let mut fields = std::collections::HashMap::new();
        let mut file: Option<(String, Vec<u8>)> = None;
        while let Some(field) = form.next().await {
            let mut field = field.map_err(|e| {
                AppError::coded(StatusCode::BAD_REQUEST, "INVALID_MULTIPART", format!("Bad multipart body: {}", e))
            })?;
            let name = field.name().unwrap_or("").to_string();
            let file_name = field.content_disposition().and_then(|cd| cd.get_filename()).map(str::to_string);
            let mut bytes = Vec::new();
            while let Some(chunk) = field.next().await {
                let chunk = chunk.map_err(|e| {
                    AppError::coded(StatusCode::BAD_REQUEST, "INVALID_MULTIPART", format!("Bad multipart body: {}", e))
                })?;
                bytes.extend_from_slice(&chunk);
                if bytes.len() > limit {
                    return Err(AppError::coded(
                        StatusCode::PAYLOAD_TOO_LARGE,
                        "FILE_TOO_LARGE",
                        format!("The file is larger than {} bytes", limit),
                    )
                    .with_details(json!({ "max_upload_bytes": limit })));
                }
            }
            if name == "file" {
                file = Some((file_name.unwrap_or_else(|| "file".into()), bytes));
            } else {
                fields.insert(name, String::from_utf8_lossy(&bytes).trim().to_string());
            }
        }
        let Some((file_name, bytes)) = file else {
            return Err(AppError::coded(StatusCode::BAD_REQUEST, "MISSING_FILE", "The multipart body has no `file` field"));
        };
        let input_key = format!("jobs/{}/input/{}", job_id, safe_file_name(&file_name));
        let spec = JobSpec::EncryptFile(EncryptFileRequest {
            recipient_email: fields.remove("recipient_email").unwrap_or_default(),
            sender_email: fields.remove("sender_email").filter(|s| !s.is_empty()),
            file_url: None,
            input_key: Some(input_key.clone()),
            file_name: Some(file_name),
            callback_url: fields.remove("callback_url").filter(|s| !s.is_empty()),
        });
        // Check the request before keeping the upload.
        state.jobs.validate(&spec)?;
        state.storage.put(&input_key, &bytes).await?;
        spec
    } else if content_type.starts_with("application/json") {
        let mut body = Vec::new();
        while let Some(chunk) = payload.next().await {
            let chunk = chunk.map_err(|e| AppError::coded(StatusCode::BAD_REQUEST, "INVALID_BODY", e.to_string()))?;
            body.extend_from_slice(&chunk);
        }
        let parsed: EncryptFileJson = serde_json::from_slice(&body)
            .map_err(|e| AppError::coded(StatusCode::BAD_REQUEST, "INVALID_JSON", e.to_string()))?;
        JobSpec::EncryptFile(EncryptFileRequest {
            recipient_email: parsed.recipient_email,
            sender_email: parsed.sender_email,
            file_url: Some(parsed.file_url),
            input_key: None,
            file_name: None,
            callback_url: parsed.callback_url,
        })
    } else {
        return Err(AppError::coded(
            StatusCode::UNSUPPORTED_MEDIA_TYPE,
            "UNSUPPORTED_MEDIA_TYPE",
            "Send multipart/form-data with a `file` field, or application/json with a `file_url`",
        ));
    };

    let id = state.jobs.submit_with_id(job_id, spec, &correlation_id(&req)).await?;
    Ok(accepted(&state, &req, &id))
}

async fn get_job(state: web::Data<AppState>, req: HttpRequest, id: web::Path<String>) -> Result<HttpResponse> {
    let view = state.jobs.view(&id, &state.config.base_url_for(&req)).await?;
    Ok(HttpResponse::Ok().content_type(ContentType::json()).json(view))
}

pub fn configure(cfg: &mut web::ServiceConfig) {
    cfg.service(
        web::scope("/jobs")
            .route("/benchmark", web::post().to(create_benchmark))
            .route("/encrypt-file", web::post().to(create_encrypt_file))
            .route("/{id}", web::get().to(get_job)),
    );
}
