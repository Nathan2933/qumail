pub mod api;
pub mod batch;
pub mod config;
pub mod crypto;
pub mod db;
pub mod error;
pub mod jobs;
pub mod manifest;
pub mod middleware;
pub mod storage;
pub mod models;

use actix_web::body::MessageBody;
use actix_web::dev::{ServiceFactory, ServiceRequest, ServiceResponse};
use actix_web::{error::InternalError, web, App, HttpResponse};
use serde_json::json;
use sqlx::SqlitePool;

use config::Config;
use error::{error_json, json_error_handlers};
use jobs::JobRunner;
use storage::Storage;

/// Everything a request handler may need.
#[derive(Clone)]
pub struct AppState {
    pub pool: SqlitePool,
    pub config: Config,
    pub storage: Storage,
    pub jobs: JobRunner,
}

impl AppState {
    /// Opens the database, prepares storage and marks jobs left over from a
    /// previous run as failed.
    pub async fn init(config: Config) -> Result<Self, Box<dyn std::error::Error>> {
        let pool = db::create_pool(&config.database_url, config.db_max_connections).await?;
        let storage = Storage::from_config(&config);
        tokio::fs::create_dir_all(storage.dir()).await?;
        let jobs = JobRunner::new(pool.clone(), config.clone(), storage.clone());
        let interrupted = jobs.fail_interrupted_jobs().await?;
        if interrupted > 0 {
            tracing::warn!(count = interrupted, "marked interrupted jobs as failed");
        }
        Ok(Self { pool, config, storage, jobs })
    }
}

fn bad_request(code: &'static str, message: String) -> actix_web::Error {
    InternalError::from_response(
        message.clone(),
        HttpResponse::BadRequest().json(error_json(code, message, false, json!({}))),
    )
    .into()
}

/// The full application, shared by `main.rs` and the HTTP tests.
pub fn build_app(
    state: AppState,
) -> App<
    impl ServiceFactory<
        ServiceRequest,
        Config = (),
        Response = ServiceResponse<impl MessageBody>,
        Error = actix_web::Error,
        InitError = (),
    >,
> {
    let cors = {
        let origins = &state.config.cors_allowed_origins;
        let mut cors = actix_cors::Cors::default()
            .allowed_methods(vec!["GET", "POST", "PUT", "DELETE", "OPTIONS"])
            .allowed_headers(vec![
                actix_web::http::header::AUTHORIZATION,
                actix_web::http::header::ACCEPT,
                actix_web::http::header::CONTENT_TYPE,
                actix_web::http::header::HeaderName::from_static(middleware::IDEMPOTENCY_HEADER),
                actix_web::http::header::HeaderName::from_static(middleware::CORRELATION_HEADER),
            ])
            .expose_headers(vec![
                actix_web::http::header::HeaderName::from_static(middleware::CORRELATION_HEADER),
                actix_web::http::header::HeaderName::from_static(middleware::REPLAYED_HEADER),
            ])
            .max_age(3600);
        if origins.iter().any(|o| o == "*") {
            cors = cors.allow_any_origin();
        } else {
            for origin in origins {
                cors = cors.allowed_origin(origin);
            }
            cors = cors.supports_credentials();
        }
        cors
    };

    // Uploads may be multipart, so leave some room above the file limit.
    let body_limit = state.config.max_upload_bytes + 64 * 1024;

    App::new()
        .app_data(web::Data::new(state.clone()))
        .app_data(web::Data::new(state.pool.clone()))
        .app_data(web::Data::new(state.config.clone()))
        .app_data(web::PayloadConfig::new(body_limit))
        .app_data(
            web::JsonConfig::default()
                .limit(body_limit)
                .error_handler(|err, _| bad_request("INVALID_JSON", err.to_string())),
        )
        .app_data(web::PathConfig::default().error_handler(|err, _| bad_request("INVALID_PATH", err.to_string())))
        .app_data(web::QueryConfig::default().error_handler(|err, _| bad_request("INVALID_QUERY", err.to_string())))
        .wrap(json_error_handlers())
        .wrap(actix_web::middleware::from_fn(middleware::idempotency))
        .wrap(actix_web::middleware::Compress::default())
        .wrap(cors)
        .wrap(actix_web::middleware::from_fn(middleware::correlation))
        // No default_service: unmatched paths get actix's 404 and wrong
        // methods its 405, and json_error_handlers gives both the error shape.
        .configure(api::configure_routes)
}
