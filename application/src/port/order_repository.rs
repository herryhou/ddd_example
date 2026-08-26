//! Port: persistence for the Order aggregate.

use async_trait::async_trait;
use domain::order::{Order, OrderId};

#[async_trait]
pub trait OrderRepository {
    async fn save(
        &mut self,
        order: Order,
    ) -> Result<(), RepositoryError>;

    async fn find_by_id(
        &mut self,
        id: &OrderId,
    ) -> Result<Option<Order>, RepositoryError>;
}

#[derive(Debug, thiserror::Error)]
#[error("repository operation failed")]
pub struct RepositoryError;