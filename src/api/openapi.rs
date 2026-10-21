use actix_web::{web, HttpResponse};

/// The OpenAPI 3.1 document kept at the repository root. A test checks that
/// every operation in it is routed by the running service.
pub const OPENAPI_JSON: &str = include_str!("../../openapi.json");

async fn openapi() -> HttpResponse {
    HttpResponse::Ok().content_type("application/json").body(OPENAPI_JSON)
}

pub fn configure(cfg: &mut web::ServiceConfig) {
    cfg.route("/openapi.json", web::get().to(openapi));
}
