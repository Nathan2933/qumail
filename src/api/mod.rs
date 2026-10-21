pub mod auth;
pub mod messages;
pub mod security;
pub mod health;
pub mod users;
pub mod admin;
pub mod admin_auth;
pub mod benchmarks;

use actix_web::web;

pub fn configure_routes(cfg: &mut web::ServiceConfig) {
    cfg
        .service(
            web::scope("/api")
                .configure(health::configure)
                .configure(auth::configure)
                .configure(messages::configure)
                .configure(security::configure)
                .configure(users::configure)
                .configure(admin::configure)
                .configure(admin_auth::configure)
                .configure(benchmarks::configure)
        );
}

