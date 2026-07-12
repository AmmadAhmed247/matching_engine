use std::collections::{BTreeMap, VecDeque};
use std::cmp::Reverse;
use chrono::Utc;
use crate::models::order::{Order, OrderSide, TradeExecution};
use crate::infra::channels::EngineChannels;
use tracing::{info, error};
use crate::models::book::{BookSnapshot, PriceLevel};

pub struct OrderBook {
    // Bids: High price to low price -> BTreeMap sorted in Reverse
    pub bids: BTreeMap<Reverse<u64>, VecDeque<Order>>,
    // Asks: Low price to high price -> Standard ascending BTreeMap
    pub asks: BTreeMap<u64, VecDeque<Order>>,
}

impl OrderBook {
    pub fn new() -> Self {
        Self {
            bids: BTreeMap::new(),
            asks: BTreeMap::new(),
        }
    }

    pub fn process_order(&mut self, mut incoming: Order) -> Vec<TradeExecution> {
        let mut executions = Vec::new();

        match incoming.side {
            OrderSide::Buy => {
                while incoming.quantity > 0 {
                    if let Some(mut first_ask_entry) = self.asks.first_entry() {
                        let ask_price = *first_ask_entry.key();

                        if incoming.order_type == crate::models::order::OrderType::Limit && incoming.price < ask_price {
                            break;
                        }

                        let queue = first_ask_entry.get_mut();


                        while incoming.quantity > 0 {
                            let Some(mut resting_ask) = queue.pop_front() else { break };

                            let match_quantity = std::cmp::min(incoming.quantity, resting_ask.quantity);
                            incoming.quantity -= match_quantity;
                            resting_ask.quantity -= match_quantity;

                            executions.push(TradeExecution {
                                make_order_id: resting_ask.id,
                                take_order_id: incoming.id,
                                price: ask_price,
                                quantity: match_quantity,
                                timestamp: Utc::now(),
                            });

                            if resting_ask.quantity > 0 {
                                queue.push_front(resting_ask);
                                
                            }
                        }

                        if queue.is_empty() {
                            first_ask_entry.remove();
                        }
                    } else {
                        break;
                    }
                }

                if incoming.quantity > 0 && incoming.order_type == crate::models::order::OrderType::Limit {
                    self.bids
                        .entry(Reverse(incoming.price))
                        .or_insert_with(VecDeque::new)
                        .push_back(incoming);
                }
            }

            OrderSide::Sell => {
                while incoming.quantity > 0 {
                    if let Some(mut first_bid_entry) = self.bids.first_entry() {
                        let bid_price = first_bid_entry.key().0;

                        if incoming.order_type == crate::models::order::OrderType::Limit && incoming.price > bid_price {
                            break;
                        }

                        let queue = first_bid_entry.get_mut();

                        while incoming.quantity > 0 {
                            let Some(mut resting_bid) = queue.pop_front() else { break };

                            let match_quantity = std::cmp::min(incoming.quantity, resting_bid.quantity);
                            incoming.quantity -= match_quantity;
                            resting_bid.quantity -= match_quantity;

                            executions.push(TradeExecution {
                                make_order_id: resting_bid.id,
                                take_order_id: incoming.id,
                                price: bid_price,
                                quantity: match_quantity,
                                timestamp: Utc::now(),
                            });

                            if resting_bid.quantity > 0 {
                                queue.push_front(resting_bid);
                            }
                        }

                        if queue.is_empty() {
                            first_bid_entry.remove();
                        }
                    } else {
                        break;
                    }
                }

                if incoming.quantity > 0 && incoming.order_type == crate::models::order::OrderType::Limit {
                    self.asks
                        .entry(incoming.price)
                        .or_insert_with(VecDeque::new)
                        .push_back(incoming);
                }
            }
        }

        executions
    }

    pub fn snapshot(&self) -> BookSnapshot {
        let bids = self.bids.iter()
            .map(|(Reverse(price), queue)| PriceLevel {
                price: *price,
                quantity: queue.iter().map(|o| o.quantity).sum(),
            })
            .collect();

        let asks = self.asks.iter()
            .map(|(price, queue)| PriceLevel {
                price: *price,
                quantity: queue.iter().map(|o| o.quantity).sum(),
            })
            .collect();

        BookSnapshot { bids, asks }
    }
}


pub fn run_engine(channels: EngineChannels) {
    tracing::info!("Initializing core in-memory order book engine execution loop...");
    let mut order_book = OrderBook::new();

    loop {
        crossbeam_channel::select! {
            recv(channels.order_receiver) -> msg => {
                match msg {
                    Ok(order) => {
                        tracing::info!(
                            "Core Engine received order: ID={}, Price={}, Qty={}, Side={:?}",
                            order.id, order.price, order.quantity, order.side
                        );

                        let executions = order_book.process_order(order);

                        for execution in executions {
                            tracing::info!(" TRADE EXECUTED! Price={}, Quantity={}", execution.price, execution.quantity);
                            if let Err(e) = channels.execution_sender.send(execution) {
                                tracing::error!("Pipeline bottleneck error: failed to forward trade execution: {}", e);
                            }
                        }
                    }
                    Err(_) => break, // channel closed, shut down engine
                }
            }
            recv(channels.book_query_receiver) -> msg => {
                if let Ok(reply_to) = msg {
                    let snapshot = order_book.snapshot();
                    if let Err(e) = reply_to.send(snapshot) {
                        tracing::error!("Failed to send book snapshot reply: {}", e);
                    }
                }
            }
        }
    }
}