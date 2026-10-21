use actix_web::{web, HttpResponse};
use serde::Deserialize;

use crate::error::{AppError, Result};
use crate::AppState;

#[derive(Deserialize)]
struct LinkQuery {
    expires: Option<i64>,
    signature: Option<String>,
}

/// Serves a stored file when the link's signature and expiry check out.
async fn download(
    state: web::Data<AppState>,
    key: web::Path<String>,
    query: web::Query<LinkQuery>,
) -> Result<HttpResponse> {
    let (Some(expires), Some(signature)) = (query.expires, query.signature.as_deref()) else {
        return Err(AppError::coded(
            actix_web::http::StatusCode::FORBIDDEN,
            "INVALID_LINK_SIGNATURE",
            "Download links need expires and signature query parameters",
        ));
    };
    state.storage.verify(&key, expires, signature)?;
    let bytes = state.storage.get(&key).await?;
    let content_type = match key.rsplit('.').next() {
        Some("json") => "application/json",
        Some("csv") => "text/csv",
        Some("txt") => "text/plain",
        _ => "application/octet-stream",
    };
    let file_name = key.rsplit('/').next().unwrap_or("file");
    Ok(HttpResponse::Ok()
        .content_type(content_type)
        .insert_header(("Content-Disposition", format!("attachment; filename=\"{}\"", file_name)))
        .body(bytes))
}

pub fn configure(cfg: &mut web::ServiceConfig) {
    cfg.route("/files/{key:.+}", web::get().to(download));
}
