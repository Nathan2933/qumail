use actix_web::HttpServer;
use tracing::{info, warn};
use tracing_subscriber::EnvFilter;

use qumail::config::Config;
use qumail::crypto;
use qumail::{build_app, AppState};

fn init_logging(format: &str) {
    let filter = EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new("info"));
    if format == "pretty" {
        tracing_subscriber::fmt().with_env_filter(filter).init();
    } else {
        // One JSON object per line: timestamp, level, message, and the
        // request/job span fields (correlation_id, job_id).
        tracing_subscriber::fmt()
            .json()
            .with_env_filter(filter)
            .with_current_span(true)
            .with_span_list(false)
            .flatten_event(true)
            .init();
    }
}

#[actix_web::main]
async fn main() -> std::io::Result<()> {
    dotenv::dotenv().ok();
    let config = Config::from_env().unwrap_or_else(|e| {
        eprintln!("Invalid configuration: {}", e);
        std::process::exit(2);
    });
    init_logging(&config.log_format);

    info!(host = %config.host, port = config.port, "starting QuMail");
    for (name, value) in [
        ("JWT_SECRET", &config.jwt_secret),
        ("ADMIN_JWT_SECRET", &config.admin_jwt_secret),
        ("LINK_SIGNING_SECRET", &config.link_signing_secret),
        ("CALLBACK_SIGNING_SECRET", &config.callback_signing_secret),
    ] {
        if value.contains("change-in-production") {
            warn!(setting = name, "using the development default; set it before real use");
        }
    }

    let state = AppState::init(config.clone()).await.unwrap_or_else(|e| {
        eprintln!("Startup failed: {}", e);
        std::process::exit(1);
    });
    info!("database ready");

    crypto::mlkem::test_availability();
    crypto::mldsa::test_availability();

    let bind_addr = format!("{}:{}", config.host, config.port);
    HttpServer::new(move || build_app(state.clone()))
        .bind(&bind_addr)?
        .run()
        .await
}
