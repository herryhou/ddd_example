//! Use case: confirm an order and hand its domain events to a
//! handler.

use crate::{
    dto::confirm_order::ConfirmOrderCommand,
    port::event_handler::{DomainEventHandler, EventHandlerError},
    port::order_repository::{OrderRepository, RepositoryError},
};
use domain::order::OrderError;

pub struct ConfirmOrderService;

impl ConfirmOrderService {
    pub async fn execute<R, H>(
        repository: &mut R,
        event_handler: &mut H,
        command: ConfirmOrderCommand,
    ) -> Result<(), ConfirmOrderError>
    where
        R: OrderRepository,
        H: DomainEventHandler,
    {
        let mut order = repository
            .find_by_id(&command.order_id)
            .await?
            .ok_or(ConfirmOrderError::OrderNotFound)?;

        order.confirm()?;

        let events = order.pull_events();

        repository.save(order).await?;

        // The order is already saved when events are handed to
        // the handler: a failing handler loses the remaining
        // events. A real system would use an outbox to make
        // save + publish atomic.
        for event in events {
            event_handler.handle(event).await?;
        }

        Ok(())
    }
}

#[derive(Debug, thiserror::Error)]
pub enum ConfirmOrderError {
    #[error("no order with the given id")]
    OrderNotFound,
    #[error(transparent)]
    Repository(#[from] RepositoryError),
    #[error(transparent)]
    Domain(#[from] OrderError),
    #[error(transparent)]
    Event(#[from] EventHandlerError),
}

#[cfg(test)]
mod tests {
    use super::*;
    use async_trait::async_trait;
    use domain::order::{DomainEvent, Order, OrderError, OrderStatus};
    use domain::{CustomerId, Money, OrderId, ProductId};

    // Test doubles: the ports defined by the application layer
    // are all a test needs — no infrastructure required.
    struct FakeOrderRepository {
        orders: Vec<Order>,
    }

    impl FakeOrderRepository {
        fn with_order(order: Order) -> Self {
            Self {
                orders: vec![order],
            }
        }
    }

    #[async_trait]
    impl OrderRepository for FakeOrderRepository {
        async fn save(&mut self, order: Order) -> Result<(), RepositoryError> {
            self.orders.retain(|o| o.id() != order.id());
            self.orders.push(order);

            Ok(())
        }

        async fn find_by_id(&mut self, id: &OrderId) -> Result<Option<Order>, RepositoryError> {
            Ok(self.orders.iter().find(|o| o.id() == id).cloned())
        }

        async fn find_confirmed_by_customer(
            &mut self,
            customer_id: &CustomerId,
        ) -> Result<Vec<Order>, RepositoryError> {
            Ok(self
                .orders
                .iter()
                .filter(|order| {
                    order.customer_id() == customer_id && order.status() == &OrderStatus::Confirmed
                })
                .cloned()
                .collect())
        }
    }

    #[derive(Default)]
    struct FakeEventHandler {
        events: Vec<DomainEvent>,
    }

    #[async_trait]
    impl DomainEventHandler for FakeEventHandler {
        async fn handle(&mut self, event: DomainEvent) -> Result<(), EventHandlerError> {
            self.events.push(event);

            Ok(())
        }
    }

    fn draft_order() -> Order {
        let mut order = Order::create(
            OrderId::new("order-1").unwrap(),
            CustomerId::new("customer-1").unwrap(),
        );

        order
            .add_item(
                ProductId::new("product-1").unwrap(),
                2,
                Money::new(5000).unwrap(),
            )
            .unwrap();

        // A stored draft went through CreateOrderService, which
        // already published the creation events.
        order.pull_events();

        order
    }

    fn command() -> ConfirmOrderCommand {
        ConfirmOrderCommand {
            order_id: OrderId::new("order-1").unwrap(),
        }
    }

    #[tokio::test]
    async fn confirm_publishes_order_confirmed() {
        let mut repository = FakeOrderRepository::with_order(draft_order());
        let mut event_handler = FakeEventHandler::default();

        ConfirmOrderService::execute(&mut repository, &mut event_handler, command())
            .await
            .unwrap();

        assert_eq!(event_handler.events.len(), 1);
        assert!(matches!(
            event_handler.events[0],
            DomainEvent::OrderConfirmed { .. }
        ));
    }

    #[tokio::test]
    async fn confirming_twice_is_rejected() {
        let mut repository = FakeOrderRepository::with_order(draft_order());
        let mut event_handler = FakeEventHandler::default();

        ConfirmOrderService::execute(&mut repository, &mut event_handler, command())
            .await
            .unwrap();

        let error = ConfirmOrderService::execute(&mut repository, &mut event_handler, command())
            .await
            .unwrap_err();

        assert!(matches!(
            error,
            ConfirmOrderError::Domain(OrderError::AlreadyConfirmed)
        ));
    }
}
