mod models;
mod engine;
mod infra;
mod api;

use std::thread;
use tokio::net::TcpListener;
use crate::infra::channels::EngineChannels;
use crate::api::routes::create_router;

#[tokio::main]
async fn main() {
   tracing_subscriber::fmt()
    .with_env_filter(
        tracing_subscriber::EnvFilter::try_from_default_env()
            .unwrap_or_else(|_| tracing_subscriber::EnvFilter::new("info"))
    )
    .init();
    
    tracing::info!("Initializing hyper-scale ingestion framework...");

    let channels = EngineChannels::new();
    let engine_channels = channels.clone();
    let api_channels = channels.clone();

    let app = create_router(api_channels);
    let listener = TcpListener::bind("127.0.0.1:3000").await.expect("Failed to bind to port 3000");
    
    tracing::info!(" Axum Gateway live and listening on http://127.0.0.1:3000");

    thread::spawn(move || {
        engine::run_engine(engine_channels);
    });
    tracing::info!(" Matching engine core runner spawned successfully.");

    // 5. Run Axum Server (Yeh main async runtime ko alive rakhega)
    axum::serve(listener, app).await.expect("Axum server failed to execute");
}