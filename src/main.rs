//! Local server for the Indigo Bailey portfolio.

#![deny(unsafe_code)]

use std::io::{Error, ErrorKind};
use std::net::SocketAddr;

use indigobailey::{router, AppState};

fn main() {
    if let Err(err) = serve() {
        eprintln!("error: {err}");
        std::process::exit(1);
    }
}

#[tokio::main]
async fn serve() -> Result<(), Error> {
    let port = listen_port()?;
    let host = std::env::var("BIND").unwrap_or_else(|_| "127.0.0.1".to_string());
    let addr: SocketAddr = format!("{host}:{port}")
        .parse()
        .map_err(|_| Error::new(ErrorKind::InvalidInput, "BIND must be an IP address"))?;
    let state = AppState::new();
    let app = router(state);
    let listener = tokio::net::TcpListener::bind(addr).await?;
    eprintln!("Indigo Bailey listening on http://{addr}");
    axum::serve(listener, app)
        .with_graceful_shutdown(shutdown())
        .await
}

fn listen_port() -> Result<u16, Error> {
    let raw = std::env::var("PORT").unwrap_or_else(|_| "3000".to_string());
    let port: u16 = raw.parse().map_err(|_| {
        Error::new(
            ErrorKind::InvalidInput,
            "PORT must be a number from 1 to 65535",
        )
    })?;
    if port == 0 {
        return Err(Error::new(
            ErrorKind::InvalidInput,
            "PORT must be a number from 1 to 65535",
        ));
    }
    Ok(port)
}

async fn shutdown() {
    let _ = tokio::signal::ctrl_c().await;
}
