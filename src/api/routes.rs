use axum::{
    routing::post,
    Router,
};
use crate::api::handlers::create_order;
use crate::infra::channels::EngineChannels;

pub fn create_router(channels: EngineChannels) -> Router {
    Router::new()
        // API Route: POST /api/orders -> Handlers ke create_order function par jayega
        .route("/api/orders", post(create_order))
        // Global state inject ki taake handler channels ko access kar sake
        .with_state(channels)
}