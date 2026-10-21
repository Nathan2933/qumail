pub mod auth;
pub mod messages;
pub mod security;
pub mod health;
pub mod users;
pub mod admin;
pub mod admin_auth;
pub mod benchmarks;
pub mod jobs;
pub mod files;
pub mod openapi;
pub mod inspect;

use actix_web::web;

pub fn configure_routes(cfg: &mut web::ServiceConfig) {
    cfg
        // Probes stay at the root so load balancers and compose can reach them.
        .configure(health::configure)
        .service(
            web::scope("/api/v1")
                .configure(health::configure)
                .configure(openapi::configure)
                .configure(auth::configure)
                .configure(messages::configure)
                .configure(security::configure)
                .configure(users::configure)
                .configure(admin::configure)
                .configure(admin_auth::configure)
                .configure(benchmarks::configure)
                .configure(jobs::configure)
                .configure(files::configure)
        );
}
