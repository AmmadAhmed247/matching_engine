use axum::{routing::{get, post}, Router};
use crate::api::handlers::{create_order, get_book};
use crate::infra::channels::EngineChannels;

pub fn create_router(channels: EngineChannels) -> Router {
    Router::new()
        .route("/api/orders", post(create_order))
        .route("/api/book", get(get_book))
        .with_state(channels)
}