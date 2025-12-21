use env_logger::Env;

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
    if let Err(e) = http_server::start().await {
        log::error!("Server error: {}", e);
    }
}
