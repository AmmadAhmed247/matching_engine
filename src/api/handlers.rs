use axum::{Json, extract::State, http::StatusCode};
use chrono::Utc;
use serde::Deserialize;
use uuid::Uuid;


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
