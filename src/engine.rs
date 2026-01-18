use crate::error::Result;
use crate::orderbook::OrderBook;
use crate::types::{CreditOrder, OrderSide};
use crate::events::MatchEvent;
use tracing::info;
use uuid::Uuid;

pub struct MatchingEngine {
    book: OrderBook,
    // In SSS Tier, we would emit events to a channel or persistence layer.
    // For this struct, we return them or log them.
    match_history: Vec<MatchEvent>, 
}

impl MatchingEngine {
    pub fn new() -> Self {
        Self {
            book: OrderBook::new(),
            match_history: Vec::new(),
        }
    }

    /// The Core Matching Loop (O(N) where N is number of matches needed to fill)
    pub fn process_order(&mut self, mut order: CreditOrder) -> Result<Vec<MatchEvent>> {
        let mut events = Vec::new();

        loop {
            if order.is_filled() {
                break;
            }

            // 1. Check if there is a matchable order in the book
            //    We PEEK first to check rate constraints before popping.
            let best_rate = self.book.peek_best_rate(order.side);
            
            let is_matchable = match (order.side, best_rate) {
                (OrderSide::Borrow, Some(ask_rate)) => order.rate >= ask_rate, // Borrower pays >= Lender asks
                (OrderSide::Lend, Some(bid_rate)) => order.rate <= bid_rate,   // Lender accepts <= Borrower bids
                _ => false,
            };

            if !is_matchable {
                break; // No more matching liquidity
            }

            // 2. Pop the best candidate
            if let Some(mut candidate) = self.book.pop_best_candidate(order.side) {
                // 3. Calculate match amount (Min of remaining on both)
                let match_amount = order.remaining_amount().min(candidate.remaining_amount());

                // 4. Update both orders
                order.fill(match_amount)?;
                candidate.fill(match_amount)?;

                info!("MATCH: {} filled with {} at rate {}", order.id, match_amount, candidate.rate);

                // 5. Generate Event
                let event = MatchEvent {
                    match_id: Uuid::new_v4(),
                    maker_order_id: candidate.id,
                    taker_order_id: order.id,
                    amount: match_amount,
                    rate: candidate.rate, // Maker sets the price (usually)
                    timestamp: chrono::Utc::now().timestamp(),
                };
                events.push(event.clone());
                self.match_history.push(event);

                // 6. If candidate still has partial fill remaining, put it back!
                if !candidate.is_filled() {
                    self.book.place_order(candidate)?;
                }
            }
        }

        // 7. If incoming order is still open/partial, put it in the book
        if !order.is_filled() {
            self.book.place_order(order)?;
        }

        Ok(events)
    }
}
