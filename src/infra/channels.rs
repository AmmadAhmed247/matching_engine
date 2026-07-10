use crossbeam_channel::{unbounded, Receiver, Sender};
use crate::models::order::{Order, TradeExecution};

/// Global messaging pipeline structure
#[derive(Clone)]
pub struct EngineChannels {
    pub order_sender: Sender<Order>,
    pub order_receiver: Receiver<Order>,
    pub execution_sender: Sender<TradeExecution>,
    pub execution_receiver: Receiver<TradeExecution>,
}

impl EngineChannels {
    pub fn new() -> Self {
        let (order_sender, order_receiver) = unbounded::<Order>();
        let (execution_sender, execution_receiver) = unbounded::<TradeExecution>();

        Self {
            order_sender,
            order_receiver,
            execution_sender,
            execution_receiver,
        }
    }
}