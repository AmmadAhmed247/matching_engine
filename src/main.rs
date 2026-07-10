mod models;
mod engine;
mod infra;
mod api;

use std::thread;
use crate::infra::channels::EngineChannels;

#[tokio::main]
async fn main() {
    tracing_subscriber::fmt()
        .with_env_filter(tracing_subscriber::EnvFilter::from_default_env())
        .init();
    
    tracing::info!("Initializing hyper-scale ingestion framework...");
    let channels = EngineChannels::new();
    let engine_channels = channels.clone();
    thread::spawn(move || {
        engine::run_engine(engine_channels);
    });

    tracing::info!("Matching engine core online and listening on channel pipes.");

    // Keep the main runtime alive for now (we will attach the Axum HTTP server here next)
    tokio::signal::ctrl_c().await.unwrap();
    tracing::info!("System shutdown signal received cleanly.");
}