use axum::Router;
use log::info;
use tower_http::{cors::{self, CorsLayer}, services::{ServeDir, ServeFile}};

use crate::http_server::config::CONFIG;

pub mod config;
pub mod handlers;
pub mod jwt;

fn build_router() -> Router {
    let not_found_page = {
        let conf = CONFIG.get().unwrap();
        conf.not_found_page.clone()
    };
    let cors = CorsLayer::new()
        .allow_origin(cors::Any);
    let serve_dir = ServeDir::new("web").not_found_service(ServeFile::new(not_found_page));
    Router::new()
        .nest("/api", handlers::router())
        .fallback_service(serve_dir)
        .layer(cors)
}

fn initialize() {
    config::load_config_from_file();
}

pub async fn start() -> Result<(), Box<dyn std::error::Error>> {
    initialize();
    let router = build_router();

    let addr = {
        let conf = CONFIG.get().unwrap();
        conf.addr.clone()
    };

    info!("web server is running on {}", addr);
    let listener = tokio::net::TcpListener::bind(addr).await?;
    axum::serve(listener, router).await?;
    Ok(())
}
