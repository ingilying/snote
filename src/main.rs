use env_logger::Env;
use snote::http_server;

#[tokio::main]
async fn main() {
    env_logger::Builder::from_env(Env::default().default_filter_or("info"))
        .format_timestamp_secs()
        .filter_module("hyper", log::LevelFilter::Info)
        .init();
    if let Err(e) = http_server::start().await {
        log::error!("Server error: {}", e);
    }
}
