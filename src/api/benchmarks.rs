use actix_web::{web, get, HttpResponse};
use std::fs;

#[get("/benchmarks")]
pub async fn get_benchmarks() -> HttpResponse {
    match fs::read_to_string("benchmark_results_final.csv") {
        Ok(contents) => {
            HttpResponse::Ok()
                .content_type("text/csv")
                .body(contents)
        }
        Err(_) => HttpResponse::NotFound().body("Benchmarks not found"),
    }
}

pub fn configure(cfg: &mut web::ServiceConfig) {
    cfg.service(get_benchmarks);
}
