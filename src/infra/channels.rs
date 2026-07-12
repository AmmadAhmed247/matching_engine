use crossbeam_channel::{unbounded, Receiver, Sender};
use crate::models::order::{Order, TradeExecution};
use crate::models::book::BookSnapshot;

#[derive(Clone)]
pub struct EngineChannels {
    pub order_sender: Sender<Order>,
    pub order_receiver: Receiver<Order>,
    pub execution_sender: Sender<TradeExecution>,
    pub execution_receiver: Receiver<TradeExecution>,
    pub book_query_sender: Sender<Sender<BookSnapshot>>,
    pub book_query_receiver: Receiver<Sender<BookSnapshot>>,
}

impl EngineChannels {
    pub fn new() -> Self {
        let (order_sender, order_receiver) = unbounded::<Order>();
        let (execution_sender, execution_receiver) = unbounded::<TradeExecution>();
        let (book_query_sender, book_query_receiver) = unbounded::<Sender<BookSnapshot>>();

        Self {
            order_sender,
            order_receiver,
            execution_sender,
            execution_receiver,
            book_query_sender,
            book_query_receiver,
        }
    }
}