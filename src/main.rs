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
        App::new()
            .app_data(web::Data::new(db_pool.clone()))
            .app_data(config_data.clone())
            .wrap(middleware::Logger::default())
            .wrap(middleware::Compress::default())
            .configure(api::configure_routes)
    })
    .bind(&bind_addr)?
    .run()
    .await
}

