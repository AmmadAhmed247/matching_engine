use axum::{Json, extract::State, http::StatusCode};
use chrono::Utc;
use serde::Deserialize;
use uuid::Uuid;
use crossbeam_channel::unbounded;


use crate::models::order::{Order , OrderSide , OrderType};
use crate::infra::channels::EngineChannels;





#[derive(Deserialize)]


pub struct CreateOrderRequest{
    pub user_id:Uuid ,
    pub price:u64,
    pub quantity:u64,
    pub side:OrderSide,
    pub order_type:OrderType
}


pub async fn create_order(State(channels):State<EngineChannels> , Json(payload):Json<CreateOrderRequest>)->Result<StatusCode , (StatusCode , String)>{
    let new_order=Order{
        id:Uuid::new_v4(),
        user_id:payload.user_id,
        price:payload.price,
        quantity:payload.quantity,
        side:payload.side,
        order_type:payload.order_type,
        timestamp:Utc::now(),
    };

    if let Err(e)=channels.order_sender.send(new_order){
        return Err((
            StatusCode::INTERNAL_SERVER_ERROR,
            format!("failed to route order to execution queue{}",e),
        ));
    }
    Ok(StatusCode::ACCEPTED)
}

pub async fn get_book(
    State(channels): State<EngineChannels>,
) -> Result<Json<crate::models::book::BookSnapshot>, (StatusCode, String)> {
    let (reply_sender, reply_receiver) = unbounded();

    if let Err(e) = channels.book_query_sender.send(reply_sender) {
        return Err((
            StatusCode::INTERNAL_SERVER_ERROR,
            format!("failed to query engine: {}", e),
        ));
    }

    // Blocking recv here is fine since it's near-instant (engine replies between orders),
    // but it does block the async worker thread briefly — tokio::task::spawn_blocking
    // would be the "proper" version once you care about that.
    match reply_receiver.recv() {
        Ok(snapshot) => Ok(Json(snapshot)),
        Err(e) => Err((
            StatusCode::INTERNAL_SERVER_ERROR,
            format!("engine did not respond: {}", e),
        )),
    }
}