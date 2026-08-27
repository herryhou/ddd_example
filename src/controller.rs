//! Interface adapter: owns the ports and translates raw input
//! into use-case calls, so `main` only wires concrete adapters
//! and plays the scenario.

use application::{
    dto::{
        confirm_order::ConfirmOrderCommand,
        create_order::{CreateOrderCommand, OrderItemCommand},
        get_order::GetOrderQuery,
    },
    port::{
        event_handler::DomainEventHandler,
        order_queries::{OrderQueries, OrderView},
        order_repository::OrderRepository,
    },
    usecase::{
        confirm_order::{ConfirmOrderError, ConfirmOrderService},
        create_order::{CreateOrderError, CreateOrderService},
        get_order::{GetOrderError, GetOrderHandler},
    },
};
use domain::money::MoneyError;
use domain::order::IdError;
use domain::{CustomerId, Money, OrderId, ProductId};

/// One order line as raw input: identifiers are plain strings
/// until the controller parses them into value objects.
pub struct OrderLineInput<'a> {
    pub product_id: &'a str,
    pub quantity: u32,
    pub unit_price_cents: i64,
}

pub struct OrderController<R, H> {
    repository: R,
    event_handler: H,
}

impl<R, H> OrderController<R, H>
where
    R: OrderRepository + OrderQueries,
    H: DomainEventHandler,
{
    pub fn new(repository: R, event_handler: H) -> Self {
        Self {
            repository,
            event_handler,
        }
    }

    pub async fn create_draft_order(
        &mut self,
        order_id: &str,
        customer_id: &str,
        items: &[OrderLineInput<'_>],
    ) -> Result<(), ControllerError> {
        let command = CreateOrderCommand {
            order_id: OrderId::new(order_id)?,
            customer_id: CustomerId::new(customer_id)?,
            items: items
                .iter()
                .map(|item| {
                    Ok(OrderItemCommand {
                        product_id: ProductId::new(item.product_id)?,
                        quantity: item.quantity,
                        unit_price: Money::new(item.unit_price_cents)?,
                    })
                })
                .collect::<Result<Vec<_>, ControllerError>>()?,
        };

        CreateOrderService::execute(&mut self.repository, &mut self.event_handler, command).await?;

        Ok(())
    }

    pub async fn show_order(
        &mut self,
        order_id: &str,
    ) -> Result<Option<OrderView>, ControllerError> {
        let view = GetOrderHandler::execute(
            &mut self.repository,
            GetOrderQuery {
                order_id: OrderId::new(order_id)?,
            },
        )
        .await?;

        Ok(view)
    }

    pub async fn confirm_order(&mut self, order_id: &str) -> Result<(), ControllerError> {
        ConfirmOrderService::execute(
            &mut self.repository,
            &mut self.event_handler,
            ConfirmOrderCommand {
                order_id: OrderId::new(order_id)?,
            },
        )
        .await?;

        Ok(())
    }
}

#[derive(Debug, thiserror::Error)]
pub enum ControllerError {
    #[error(transparent)]
    InvalidId(#[from] IdError),
    #[error(transparent)]
    InvalidAmount(#[from] MoneyError),
    #[error(transparent)]
    Create(#[from] CreateOrderError),
    #[error(transparent)]
    Confirm(#[from] ConfirmOrderError),
    #[error(transparent)]
    Get(#[from] GetOrderError),
}

#[cfg(test)]
mod tests {
    use super::*;

    // Test double: records events instead of printing them.
    struct FakeEventHandler {
        events: Vec<domain::order::DomainEvent>,
    }

    #[async_trait::async_trait]
    impl DomainEventHandler for FakeEventHandler {
        async fn handle(
            &mut self,
            event: domain::order::DomainEvent,
        ) -> Result<(), application::port::event_handler::EventHandlerError> {
            self.events.push(event);

            Ok(())
        }
    }

    fn controller() -> OrderController<
        infrastructure::in_memory_order_repository::InMemoryOrderRepository,
        FakeEventHandler,
    > {
        OrderController::new(
            infrastructure::in_memory_order_repository::InMemoryOrderRepository::new(),
            FakeEventHandler { events: Vec::new() },
        )
    }

    fn line(
        product_id: &'static str,
        quantity: u32,
        unit_price_cents: i64,
    ) -> OrderLineInput<'static> {
        OrderLineInput {
            product_id,
            quantity,
            unit_price_cents,
        }
    }

    #[tokio::test]
    async fn create_show_confirm_scenario() {
        let mut app = controller();

        app.create_draft_order("order-1", "customer-1", &[line("product-1", 2, 5000)])
            .await
            .unwrap();

        let draft = app
            .show_order("order-1")
            .await
            .unwrap()
            .expect("order exists");

        assert_eq!(draft.status, "Draft");
        assert_eq!(draft.total_cents, 10000);

        app.confirm_order("order-1").await.unwrap();

        let confirmed = app
            .show_order("order-1")
            .await
            .unwrap()
            .expect("order exists");

        assert_eq!(confirmed.status, "Confirmed");

        // create publishes OrderCreated + ItemAdded, confirm
        // publishes OrderConfirmed.
        assert_eq!(
            app.event_handler.events.len(),
            3,
            "create should publish 2 events and confirm 1"
        );
        assert!(matches!(
            app.event_handler.events[2],
            domain::order::DomainEvent::OrderConfirmed { .. }
        ));
    }

    #[tokio::test]
    async fn invalid_id_is_an_error_not_a_panic() {
        let mut app = controller();

        let result = app
            .create_draft_order("", "customer-1", &[line("product-1", 1, 100)])
            .await;

        assert!(matches!(result, Err(ControllerError::InvalidId(_))));
    }

    #[tokio::test]
    async fn missing_order_shows_none() {
        let mut app = controller();

        let view = app.show_order("nope").await.unwrap();

        assert_eq!(view, None);
    }
}
