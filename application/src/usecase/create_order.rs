//! Use case: create a draft order, persist it, and hand its
//! domain events to a handler.

use crate::{
    dto::create_order::CreateOrderCommand,
    port::event_handler::{DomainEventHandler, EventHandlerError},
    port::order_repository::{OrderRepository, RepositoryError},
};
use domain::order::{Order, OrderError};
use domain::{Discount, LoyaltyDiscountRule, Money};

pub struct CreateOrderService;

impl CreateOrderService {
    pub async fn execute<R, H>(
        repository: &mut R,
        event_handler: &mut H,
        command: CreateOrderCommand,
    ) -> Result<(), CreateOrderError>
    where
        R: OrderRepository,
        H: DomainEventHandler,
    {
        let mut order = Order::create(command.order_id, command.customer_id);

        for item in command.items {
            order.add_item(item.product_id, item.quantity, item.unit_price)?;
        }

        // The purchasing history earns a discount on this order:
        // past confirmed orders only, read before the save so this
        // order never counts toward itself.
        let history = repository
            .find_confirmed_by_customer(order.customer_id())
            .await?;
        let past_spend = history
            .iter()
            .fold(Money::zero(), |sum, past| sum + past.total());
        let discount = LoyaltyDiscountRule.discount_for(past_spend);
        if discount != Discount::none() {
            order.apply_discount(discount);
        }

        let events = order.pull_events();

        repository.save(order).await?;

        // The order is already saved when events are handed to
        // the handler; see confirm_order for the outbox caveat.
        for event in events {
            event_handler.handle(event).await?;
        }

        Ok(())
    }
}

#[derive(Debug, thiserror::Error)]
pub enum CreateOrderError {
    #[error(transparent)]
    Domain(#[from] OrderError),
    #[error(transparent)]
    Repository(#[from] RepositoryError),
    #[error(transparent)]
    Event(#[from] EventHandlerError),
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::dto::create_order::OrderItemCommand;
    use crate::port::event_handler::{DomainEventHandler, EventHandlerError};
    use async_trait::async_trait;
    use domain::order::{DomainEvent, OrderStatus};
    use domain::{CustomerId, Discount, Money, OrderId, ProductId};

    // Test doubles: the ports defined by the application layer
    // are all a test needs — no infrastructure required.
    struct FakeOrderRepository {
        orders: Vec<Order>,
    }

    impl FakeOrderRepository {
        fn empty() -> Self {
            Self { orders: Vec::new() }
        }

        fn with_order(order: Order) -> Self {
            Self {
                orders: vec![order],
            }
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

    fn command(quantity: u32) -> CreateOrderCommand {
        CreateOrderCommand {
            order_id: OrderId::new("order-1").unwrap(),
            customer_id: CustomerId::new("customer-1").unwrap(),
            items: vec![OrderItemCommand {
                product_id: ProductId::new("product-1").unwrap(),
                quantity,
                unit_price: Money::new(5000).unwrap(),
            }],
        }
    }

    // A confirmed order that counts toward the customer's
    // purchasing history.
    fn history_order(spend_cents: i64) -> Order {
        let mut order = Order::create(
            OrderId::new("history-1").unwrap(),
            CustomerId::new("customer-1").unwrap(),
        );

        order
            .add_item(
                ProductId::new("product-9").unwrap(),
                1,
                Money::new(spend_cents).unwrap(),
            )
            .unwrap();
        order.confirm().unwrap();
        order.pull_events();

        order
    }

    #[tokio::test]
    async fn create_applies_discount_from_purchase_history() {
        let mut repository = FakeOrderRepository::with_order(history_order(50000));
        let mut event_handler = FakeEventHandler::default();

        CreateOrderService::execute(&mut repository, &mut event_handler, command(1))
            .await
            .unwrap();

        let saved = repository
            .find_by_id(&OrderId::new("order-1").unwrap())
            .await
            .unwrap()
            .unwrap();

        // 5000 cents less the 5% history discount.
        assert_eq!(saved.total(), Money::new(4750).unwrap());
        assert_eq!(saved.discount(), Discount::new(5).unwrap());
        assert!(matches!(
            event_handler.events.last(),
            Some(DomainEvent::DiscountApplied { percent: 5, .. })
        ));
    }

    #[tokio::test]
    async fn create_saves_order_with_item_total() {
        let mut repository = FakeOrderRepository::empty();
        let mut event_handler = FakeEventHandler::default();

        CreateOrderService::execute(&mut repository, &mut event_handler, command(2))
            .await
            .unwrap();

        let saved = repository
            .find_by_id(&OrderId::new("order-1").unwrap())
            .await
            .unwrap()
            .unwrap();

        assert_eq!(saved.total(), Money::new(10000).unwrap());
    }

    #[tokio::test]
    async fn zero_quantity_item_is_rejected() {
        let mut repository = FakeOrderRepository::empty();
        let mut event_handler = FakeEventHandler::default();

        let error = CreateOrderService::execute(&mut repository, &mut event_handler, command(0))
            .await
            .unwrap_err();

        assert!(matches!(
            error,
            CreateOrderError::Domain(OrderError::InvalidQuantity)
        ));
    }

    #[tokio::test]
    async fn create_publishes_order_created_and_item_added() {
        let mut repository = FakeOrderRepository::empty();
        let mut event_handler = FakeEventHandler::default();

        CreateOrderService::execute(&mut repository, &mut event_handler, command(2))
            .await
            .unwrap();

        assert_eq!(
            event_handler.events,
            vec![
                DomainEvent::OrderCreated {
                    order_id: OrderId::new("order-1").unwrap(),
                    customer_id: CustomerId::new("customer-1").unwrap(),
                },
                DomainEvent::ItemAdded {
                    order_id: OrderId::new("order-1").unwrap(),
                    product_id: ProductId::new("product-1").unwrap(),
                    quantity: 2,
                    unit_price: Money::new(5000).unwrap(),
                },
            ]
        );
    }
}
