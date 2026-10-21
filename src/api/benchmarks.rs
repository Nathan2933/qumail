use actix_web::{web, HttpResponse};
use actix_web::http::StatusCode;

use crate::config::Config;
use crate::error::{AppError, Result};

/// The CSV written by `cargo run --release --bin benchmark` (BENCHMARK_CSV_PATH).
async fn get_benchmarks(config: web::Data<Config>) -> Result<HttpResponse> {
    match tokio::fs::read_to_string(&config.benchmark_csv_path).await {
        Ok(contents) => Ok(HttpResponse::Ok().content_type("text/csv").body(contents)),
        Err(_) => Err(AppError::coded(
            StatusCode::NOT_FOUND,
            "BENCHMARKS_NOT_FOUND",
            "No benchmark results yet. Run the benchmark binary or POST /api/v1/jobs/benchmark.",
        )),
    }
}

pub fn configure(cfg: &mut web::ServiceConfig) {
    cfg.route("/benchmarks", web::get().to(get_benchmarks));
}
