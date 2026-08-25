// application/create_order.rs

use crate::{
    commands::CreateOrderCommand,
    order_repository::{
        OrderRepository,
        RepositoryError,
    },
};
use domain::order::{
    Order,
    OrderError,
};

pub struct CreateOrderService;

impl CreateOrderService {
    pub async fn execute<R>(
        repository: &mut R,
        command: CreateOrderCommand,
    ) -> Result<(), CreateOrderError>
    where
        R: OrderRepository,
    {
        let mut order = Order::create(
            command.order_id,
            command.customer_id,
        );

        for item in command.items {
            order.add_item(
                item.product_id,
                item.quantity,
                item.unit_price,
            )?;
        }

        repository.save(order).await?;

        Ok(())
    }
}

// Payloads are read in tests and by future error handling.
#[allow(dead_code)]
#[derive(Debug)]
pub enum CreateOrderError {
    Domain(OrderError),
    Repository(RepositoryError),
}

impl From<OrderError> for CreateOrderError {
    fn from(error: OrderError) -> Self {
        Self::Domain(error)
    }
}

impl From<RepositoryError> for CreateOrderError {
    fn from(error: RepositoryError) -> Self {
        Self::Repository(error)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::commands::OrderItemCommand;
    use async_trait::async_trait;
    use domain::{
        CustomerId,
        Money,
        OrderId,
        ProductId,
    };

    // Test doubles: the ports defined by the application layer
    // are all a test needs — no infrastructure required.
    struct FakeOrderRepository {
        orders: Vec<Order>,
    }

    impl FakeOrderRepository {
        fn empty() -> Self {
            Self {
                orders: Vec::new(),
            }
        }
    }

    #[async_trait]
    impl OrderRepository for FakeOrderRepository {
        async fn save(
            &mut self,
            order: Order,
        ) -> Result<(), RepositoryError> {
            self.orders
                .retain(|o| o.id() != order.id());
            self.orders.push(order);

            Ok(())
        }

        async fn find_by_id(
            &mut self,
            id: &OrderId,
        ) -> Result<Option<Order>, RepositoryError> {
            Ok(self
                .orders
                .iter()
                .find(|o| o.id() == id)
                .cloned())
        }
    }

    fn command(quantity: u32) -> CreateOrderCommand {
        CreateOrderCommand {
            order_id: OrderId::new("order-1"),
            customer_id: CustomerId::new("customer-1"),
            items: vec![OrderItemCommand {
                product_id: ProductId::new("product-1"),
                quantity,
                unit_price: Money::new(5000),
            }],
        }
    }

    #[tokio::test]
    async fn create_saves_order_with_item_total() {
        let mut repository = FakeOrderRepository::empty();

        CreateOrderService::execute(
            &mut repository,
            command(2),
        )
        .await
        .unwrap();

        let saved = repository
            .find_by_id(&OrderId::new("order-1"))
            .await
            .unwrap()
            .unwrap();

        assert_eq!(saved.total(), Money::new(10000));
    }

    #[tokio::test]
    async fn zero_quantity_item_is_rejected() {
        let mut repository = FakeOrderRepository::empty();

        let error = CreateOrderService::execute(
            &mut repository,
            command(0),
        )
        .await
        .unwrap_err();

        assert!(matches!(
            error,
            CreateOrderError::Domain(
                OrderError::InvalidQuantity
            )
        ));
    }
}
