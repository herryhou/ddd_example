// application/order_repository.rs

use domain::order::{Order, OrderId};

pub trait OrderRepository {
    fn save(
        &mut self,
        order: Order,
    ) -> Result<(), RepositoryError>;

    fn find_by_id(
        &mut self,
        id: &OrderId,
    ) -> Result<Option<Order>, RepositoryError>;
}

#[derive(Debug)]
pub struct RepositoryError;