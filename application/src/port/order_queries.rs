//! Port: the read side for orders. `OrderView` is the read
//! model queries return.

use crate::port::order_repository::RepositoryError;
use async_trait::async_trait;
use domain::order::OrderId;

// The read model: plain data with no domain types, so query
// consumers never depend on the aggregate.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OrderView {
    pub order_id: String,
    pub customer_id: String,
    pub status: String,
    pub total_cents: i64,
    pub discount_percent: u32,
}

#[async_trait]
pub trait OrderQueries {
    async fn find_order(&mut self, id: &OrderId) -> Result<Option<OrderView>, RepositoryError>;
}
