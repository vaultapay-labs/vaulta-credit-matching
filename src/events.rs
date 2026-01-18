use serde::{Serialize, Deserialize};
use uuid::Uuid;
use rust_decimal::Decimal;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MatchEvent {
    pub match_id: Uuid,
    pub maker_order_id: Uuid,
    pub taker_order_id: Uuid,
    pub amount: Decimal,
    pub rate: Decimal,
    pub timestamp: i64,
}
