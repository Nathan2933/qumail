use actix_web::{web, App, HttpServer, middleware};
use tracing::{info, Level};
use tracing_subscriber;

mod config;
mod crypto;
mod api;
mod models;
mod db;
mod error;

use config::Config;

#[actix_web::main]
async fn main() -> std::io::Result<()> {
    // Initialize logging
    tracing_subscriber::fmt()
        .with_max_level(Level::INFO)
        .init();

    // Load configuration
    dotenv::dotenv().ok();
    let config = Config::from_env().expect("Failed to load configuration");

    info!("🚀 Starting QuMail - Quantum-Safe Messaging Platform");
    info!("📍 Server binding to {}:{}", config.host, config.port);
    
    // Initialize database pool
    let db_pool = db::create_pool(&config.database_url)
        .await
        .expect("Failed to create database pool");

    info!("✅ Database connection established");
    info!("🔐 Initializing Post-Quantum Cryptography modules...");
    
    // Test PQC initialization
    crypto::mlkem::test_availability();
    crypto::mldsa::test_availability();
    
    info!("✅ ML-KEM and ML-DSA ready");

    let bind_addr = format!("{}:{}", config.host, config.port);
    let config_data = web::Data::new(config.clone());
    
    // Start HTTP server
    HttpServer::new(move || {
        // Configure CORS - Allow all localhost ports for development
        let cors = actix_cors::Cors::default()
            .allowed_origin("http://localhost:5173")
            .allowed_origin("http://localhost:5174")
            .allowed_origin("http://localhost:3000")
            .allowed_methods(vec!["GET", "POST", "PUT", "DELETE", "OPTIONS"])
            .allowed_headers(vec![
                actix_web::http::header::AUTHORIZATION,
                actix_web::http::header::ACCEPT,
                actix_web::http::header::CONTENT_TYPE,
            ])
            .supports_credentials()
            .max_age(3600);

        App::new()
            .app_data(web::Data::new(db_pool.clone()))
            .app_data(config_data.clone())
            .wrap(cors)
            .wrap(middleware::Logger::default())
            .wrap(middleware::Compress::default())
            .configure(api::configure_routes)
    })
    .bind(&bind_addr)?
    .run()
    .await
}

