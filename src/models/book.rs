use serde::Serialize;

#[derive(Debug, Serialize, Clone)]
pub struct PriceLevel {
    pub price: u64,
    pub quantity: u64,
}

#[derive(Debug, Serialize, Clone)]
pub struct BookSnapshot {
    pub bids: Vec<PriceLevel>, // highest price first
    pub asks: Vec<PriceLevel>, // lowest price first
}