use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use uuid::Uuid;
use crate::error::{CreditError, Result};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum OrderSide {
    Lend,   // Offering capital (Ask)
    Borrow, // Requesting capital (Bid)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum OrderType {
    Limit,
    Market,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum OrderStatus {
    Open,
    PartiallyFilled,
    Filled,
    Cancelled,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CreditOrder {
    pub id: Uuid,
    pub vault_id: String,
    pub side: OrderSide,
    pub order_type: OrderType,
    pub amount: Decimal,
    pub filled_amount: Decimal, // New: Track partial fills
    pub rate: Decimal,          // APY
    pub duration_seconds: u64,
    pub status: OrderStatus,
    pub created_at: i64,
}

impl CreditOrder {
    pub fn new(
        vault_id: String,
        side: OrderSide,
        amount: Decimal,
        rate: Decimal,
        duration_seconds: u64,
    ) -> Self {
        Self {
            id: Uuid::new_v4(),
            vault_id,
            side,
            order_type: OrderType::Limit,
            amount,
            filled_amount: Decimal::ZERO,
            rate,
            duration_seconds,
            status: OrderStatus::Open,
            created_at: chrono::Utc::now().timestamp(),
        }
    }

    pub fn remaining_amount(&self) -> Decimal {
        self.amount - self.filled_amount
    }

    pub fn is_filled(&self) -> bool {
        self.filled_amount >= self.amount
    }

    /// Safely fill a specific amount
    pub fn fill(&mut self, amount: Decimal) -> Result<()> {
        if self.filled_amount + amount > self.amount {
            return Err(CreditError::MathOverflow);
        }
        self.filled_amount += amount;
        
        if self.filled_amount == self.amount {
            self.status = OrderStatus::Filled;
        } else {
            self.status = OrderStatus::PartiallyFilled;
        }
        Ok(())
    }
}