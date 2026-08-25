// application/confirm_order.rs

use crate::{
    commands::ConfirmOrderCommand,
    event_handler::{
        DomainEventHandler,
        EventHandlerError,
    },
    order_repository::{
        OrderRepository,
        RepositoryError,
    },
};
use domain::order::OrderError;

pub struct ConfirmOrderService<H> {
    event_handler: H,
}

impl<H> ConfirmOrderService<H>
where
    H: DomainEventHandler,
{
    pub fn new(event_handler: H) -> Self {
        Self { event_handler }
    }

    pub async fn execute<R>(
        &mut self,
        repository: &mut R,
        command: ConfirmOrderCommand,
    ) -> Result<(), ConfirmOrderError>
    where
        R: OrderRepository,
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
            self.event_handler.handle(event).await?;
        }

        Ok(())
    }
}

// Payloads are read in tests and by future error handling.
#[allow(dead_code)]
#[derive(Debug)]
pub enum ConfirmOrderError {
    OrderNotFound,
    Repository(RepositoryError),
    Domain(OrderError),
    Event(EventHandlerError),
}

impl From<RepositoryError> for ConfirmOrderError {
    fn from(error: RepositoryError) -> Self {
        Self::Repository(error)
    }
}

impl From<OrderError> for ConfirmOrderError {
    fn from(error: OrderError) -> Self {
        Self::Domain(error)
    }
}

impl From<EventHandlerError> for ConfirmOrderError {
    fn from(error: EventHandlerError) -> Self {
        Self::Event(error)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use async_trait::async_trait;
    use domain::{
        CustomerId,
        Money,
        OrderId,
        ProductId,
    };
    use domain::order::{
        DomainEvent,
        Order,
        OrderError,
    };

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

    #[derive(Default)]
    struct FakeEventHandler {
        events: Vec<DomainEvent>,
    }

    #[async_trait]
    impl DomainEventHandler for FakeEventHandler {
        async fn handle(
            &mut self,
            event: DomainEvent,
        ) -> Result<(), EventHandlerError> {
            self.events.push(event);

            Ok(())
        }
    }

    fn draft_order() -> Order {
        let mut order = Order::create(
            OrderId::new("order-1"),
            CustomerId::new("customer-1"),
        );

        order
            .add_item(
                ProductId::new("product-1"),
                2,
                Money::new(5000),
            )
            .unwrap();

        order
    }

    fn command() -> ConfirmOrderCommand {
        ConfirmOrderCommand {
            order_id: OrderId::new("order-1"),
        }
    }

    #[tokio::test]
    async fn confirm_publishes_order_confirmed() {
        let mut repository =
            FakeOrderRepository::with_order(draft_order());
        let mut service =
            ConfirmOrderService::new(FakeEventHandler::default());

        service
            .execute(&mut repository, command())
            .await
            .unwrap();

        assert_eq!(
            service.event_handler.events.len(),
            1
        );
        assert!(matches!(
            service.event_handler.events[0],
            DomainEvent::OrderConfirmed { .. }
        ));
    }

    #[tokio::test]
    async fn confirming_twice_is_rejected() {
        let mut repository =
            FakeOrderRepository::with_order(draft_order());
        let mut service =
            ConfirmOrderService::new(FakeEventHandler::default());

        service
            .execute(&mut repository, command())
            .await
            .unwrap();

        let error = service
            .execute(&mut repository, command())
            .await
            .unwrap_err();

        assert!(matches!(
            error,
            ConfirmOrderError::Domain(
                OrderError::AlreadyConfirmed
            )
        ));
    }
}
