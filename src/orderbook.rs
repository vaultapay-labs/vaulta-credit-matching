use crate::error::{CreditError, Result};
use crate::types::{CreditOrder, OrderSide};
use rust_decimal::Decimal;
use std::collections::{BTreeMap, VecDeque, HashMap};
use uuid::Uuid;

/// Institutional-grade OrderBook with Price-Time Priority
pub struct OrderBook {
    /// Bids: Rate -> Queue of Orders. 
    bids: BTreeMap<Decimal, VecDeque<CreditOrder>>, 
    
    /// Asks: Rate -> Queue of Orders.
    asks: BTreeMap<Decimal, VecDeque<CreditOrder>>,

    /// Quick lookup for cancellation
    order_map: HashMap<Uuid, (OrderSide, Decimal)>, // ID -> (Side, Rate)
}

impl OrderBook {
    pub fn new() -> Self {
        Self {
            bids: BTreeMap::new(),
            asks: BTreeMap::new(),
            order_map: HashMap::new(),
        }
    }

    pub fn place_order(&mut self, order: CreditOrder) -> Result<()> {
        let id = order.id;
        let side = order.side;
        let rate = order.rate;

        self.order_map.insert(id, (side, rate));

        match side {
            OrderSide::Borrow => {
                self.bids.entry(rate).or_default().push_back(order);
            }
            OrderSide::Lend => {
                self.asks.entry(rate).or_default().push_back(order);
            }
        }
        Ok(())
    }

    pub fn pop_best_candidate(&mut self, side: OrderSide) -> Option<CreditOrder> {
        match side {
            OrderSide::Borrow => {
                // I am borrowing, so look for cheapest Lenders (Asks)
                let mut entry = self.asks.first_entry()?;
                let queue = entry.get_mut();
                let order = queue.pop_front()?;
                
                if queue.is_empty() {
                    entry.remove_entry();
                }
                
                self.order_map.remove(&order.id);
                Some(order)
            }
            OrderSide::Lend => {
                // I am lending, so look for highest paying Borrowers (Bids)
                let mut entry = self.bids.last_entry()?;
                let queue = entry.get_mut();
                let order = queue.pop_front()?;

                if queue.is_empty() {
                    entry.remove_entry();
                }

                self.order_map.remove(&order.id);
                Some(order)
            }
        }
    }

    pub fn peek_best_rate(&self, side: OrderSide) -> Option<Decimal> {
        match side {
            OrderSide::Borrow => self.asks.keys().next().cloned(), // Lowest Ask
            OrderSide::Lend => self.bids.keys().next_back().cloned(), // Highest Bid
        }
    }

    pub fn cancel_order(&mut self, id: &Uuid) -> Result<()> {
        if let Some((side, rate)) = self.order_map.remove(id) {
            let found = match side {
                OrderSide::Borrow => Self::remove_from_queue_static(&mut self.bids, rate, id),
                OrderSide::Lend => Self::remove_from_queue_static(&mut self.asks, rate, id),
            };
            if found { Ok(()) } else { Err(CreditError::OrderNotFound(id.to_string())) }
        } else {
            Err(CreditError::OrderNotFound(id.to_string()))
        }
    }

    /// Static helper to avoid borrow checker issues with &self
    fn remove_from_queue_static(
        book: &mut BTreeMap<Decimal, VecDeque<CreditOrder>>, 
        rate: Decimal, 
        id: &Uuid
    ) -> bool {
        if let Some(queue) = book.get_mut(&rate) {
            if let Some(pos) = queue.iter().position(|o| o.id == *id) {
                queue.remove(pos);
                if queue.is_empty() {
                    book.remove(&rate);
                }
                return true;
            }
        }
        false
    }
}
