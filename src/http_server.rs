use std::{net::SocketAddr, str::FromStr};

use http_body_util::{BodyExt, Empty, Full, combinators::BoxBody};
use hyper::{Request, Response, body::Bytes, server::conn::http1, service::service_fn};
use hyper_util::rt::TokioIo;
use tokio::net::TcpListener;

use crate::http_server::config::{CONFIG, load_config_from_file};
pub mod config;
pub mod jwt;

pub struct HttpServer;

#[derive(Clone)]
pub struct TokioExecutor;

impl<F> hyper::rt::Executor<F> for TokioExecutor
where
    F: std::future::Future + Send + 'static,
    F::Output: Send + 'static,
{
    fn execute(&self, fut: F) {
        tokio::spawn(fut);
    }
}

#[derive(Debug)]
struct NoNotFoundPageError;

impl std::fmt::Display for NoNotFoundPageError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "No not found page configured")
    }
}

impl std::error::Error for NoNotFoundPageError {}

impl HttpServer {
    pub fn new() -> Self {
        HttpServer {}
    }

    pub async fn initialize(&self) -> Result<(), Box<dyn std::error::Error>> {
        // load web config
        load_config_from_file();
        Ok(())
    }
    pub async fn start(&self) -> std::result::Result<(), Box<dyn std::error::Error>> {
        self.initialize().await?;
        let addr;
        if let Some(conf) = CONFIG.get() {
            addr = conf.addr.clone();
            log::info!("Loaded configuration: {:?}", conf);
        } else {
            return Err(Box::new(NoNotFoundPageError));
        }
        let real_addr = SocketAddr::from_str(addr.as_str())?;
        let listener = TcpListener::bind(real_addr).await?;
        log::info!("Starting HTTP Server...");
        log::info!("HTTP Server listening on {}", addr);
        loop {
            let (stream, addr) = listener.accept().await?;
            log::info!("Accepted connection from {}", addr);
            let io = TokioIo::new(stream);
            tokio::spawn(async move {
                if let Err(err) = http1::Builder::new()
                    .serve_connection(io, service_fn(HttpServer::serve))
                    .await
                {
                    log::error!("Error server connection : {} ", err);
                }
            });
        }
    }

    async fn serve(
        req: Request<hyper::body::Incoming>,
    ) -> Result<Response<BoxBody<Bytes, hyper::Error>>, hyper::Error> {
        // The real process function
        let path = req.uri().path();
        if path.starts_with("/api") {
            if let Ok(resp_body) = Self::api_serve(req).await {
                Ok(resp_body)
            } else {
                if let Ok(resp) = Self::not_found_serve() {
                    Ok(resp)
                } else {
                    Ok(Response::new(Self::empty()))
                }
            }
        } else {
            // static file
            let real_path = format!("web{}", path);
            if let Ok(file_content) = std::fs::read(real_path) {
                Ok(Response::new(Self::full(file_content)))
            } else {
                if let Ok(resp) = Self::not_found_serve() {
                    Ok(resp)
                } else {
                    Ok(Response::new(Self::empty()))
                }
            }
        }
    }

    async fn api_serve(
        req: Request<hyper::body::Incoming>,
    ) -> Result<Response<BoxBody<Bytes, hyper::Error>>, hyper::Error> {
        // Process API requests here
        Ok(Response::new(Self::empty()))
    }

    fn full<T: Into<Bytes>>(data: T) -> BoxBody<Bytes, hyper::Error> {
        Full::new(data.into()).map_err(|err| match err {}).boxed()
    }

    fn empty() -> BoxBody<Bytes, hyper::Error> {
        Empty::new().map_err(|nerver| match nerver {}).boxed()
    }
    fn not_found_serve()
    -> Result<Response<BoxBody<Bytes, hyper::Error>>, Box<dyn std::error::Error>> {
        if let Some(conf) = CONFIG.get() {
            let page = std::fs::read(conf.not_found_page.clone())?;
            let mut full = Response::new(Self::full(page));
            *full.status_mut() = hyper::StatusCode::NOT_FOUND;
            Ok(full)
        } else {
            Ok(Response::new(Self::empty()))
        }
    }
}
