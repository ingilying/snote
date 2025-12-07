use env_logger::Env;
use log::info;

pub mod core;
pub mod http_server;

#[cfg(test)]
pub mod test;

#[tokio::main]
async fn main() {
    env_logger::Builder::from_env(Env::default().default_filter_or("info"))
        .format_timestamp_secs()
        .filter_module("hyper", log::LevelFilter::Info)
        .init();
    let server = http_server::HttpServer::new();
    info!("HTTP Server initialized.");
    if let Err(e) = server.start().await {
        log::error!("Server error: {}", e);
    }
}
