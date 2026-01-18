use async_trait::async_trait;
use crate::types::CreditOrder;
use crate::error::Result;
use uuid::Uuid;

/// Pluggable persistence layer for the Matching Engine.
/// Allows swapping InMemory for Redis/Postgres/S3 without changing core logic.
#[async_trait]
pub trait PersistenceLayer: Send + Sync {
    /// Save a new order state (UPSERT)
    async fn save_order(&self, order: &CreditOrder) -> Result<()>;
    
    /// Retrieve an open order
    async fn load_order(&self, id: &Uuid) -> Result<Option<CreditOrder>>;
    
    /// Log a match event (WAL - Write Ahead Log)
    async fn log_match(&self, match_event: &crate::events::MatchEvent) -> Result<()>;
    
    /// Load all open orders to rebuild OrderBook on restart
    async fn load_open_orders(&self) -> Result<Vec<CreditOrder>>;
}

pub struct InMemoryPersistence;

#[async_trait]
impl PersistenceLayer for InMemoryPersistence {
    async fn save_order(&self, _order: &CreditOrder) -> Result<()> {
        Ok(())
    }
    async fn load_order(&self, _id: &Uuid) -> Result<Option<CreditOrder>> {
        Ok(None)
    }
    async fn log_match(&self, _match_event: &crate::events::MatchEvent) -> Result<()> {
        Ok(())
    }
    async fn load_open_orders(&self) -> Result<Vec<CreditOrder>> {
        Ok(vec![])
    }
}
