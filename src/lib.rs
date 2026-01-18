pub mod engine;
pub mod error;
pub mod events;
pub mod orderbook;
pub mod persistence;
pub mod types;

pub use engine::MatchingEngine;
pub use error::CreditError;
pub use orderbook::OrderBook;
pub use types::{CreditOrder, OrderSide, OrderType, OrderStatus};

/// Initialize the credit matching subsystem with default configuration.
pub fn init() {
    tracing::info!("Vaulta Credit Matching Protocol initialized (Tier SSS Logic Ready).");
}