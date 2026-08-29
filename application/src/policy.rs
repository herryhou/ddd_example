//! Policies: react to domain events by triggering follow-up
//! commands, then forward the event to the next handler.

use crate::port::{
    event_handler::{DomainEventHandler, EventHandlerError},
    shipping::{ShippingError, ShippingScheduler},
};
use async_trait::async_trait;
use domain::order::DomainEvent;

pub struct ShipmentPolicy<H, S> {
    event_handler: H,
    shipping: S,
}

impl<H, S> ShipmentPolicy<H, S> {
    pub fn new(event_handler: H, shipping: S) -> Self {
        Self {
            event_handler,
            shipping,
        }
    }
}

#[async_trait]
impl<H, S> DomainEventHandler for ShipmentPolicy<H, S>
where
    H: DomainEventHandler + Send,
    S: ShippingScheduler + Send,
{
    async fn handle(&mut self, event: DomainEvent) -> Result<(), EventHandlerError> {
        // Forward first so consumers observe the event before its
        // consequences; then react by triggering the command.
        let confirmed_order = match &event {
            DomainEvent::OrderConfirmed { order_id } => Some(order_id.clone()),
            _ => None,
        };

        self.event_handler.handle(event).await?;

        if let Some(order_id) = confirmed_order {
            self.shipping.schedule(order_id).await?;
        }

        Ok(())
    }
}

impl From<ShippingError> for EventHandlerError {
    fn from(_: ShippingError) -> Self {
        Self
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use domain::{Money, OrderId, ProductId};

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

    #[derive(Default)]
    struct FakeShippingScheduler {
        scheduled: Vec<OrderId>,
    }

    #[async_trait]
    impl ShippingScheduler for FakeShippingScheduler {
        async fn schedule(&mut self, order_id: OrderId) -> Result<(), ShippingError> {
            self.scheduled.push(order_id);

            Ok(())
        }
    }

    #[tokio::test]
    async fn order_confirmed_schedules_a_shipment_and_forwards() {
        let mut policy = ShipmentPolicy::new(FakeEventHandler::default(), FakeShippingScheduler::default());

        policy
            .handle(DomainEvent::OrderConfirmed {
                order_id: OrderId::new("order-1").unwrap(),
            })
            .await
            .unwrap();

        assert_eq!(policy.event_handler.events.len(), 1);
        assert_eq!(policy.shipping.scheduled.len(), 1);
    }

    #[tokio::test]
    async fn other_events_forward_without_scheduling() {
        let mut policy = ShipmentPolicy::new(FakeEventHandler::default(), FakeShippingScheduler::default());

        policy
            .handle(DomainEvent::ItemAdded {
                order_id: OrderId::new("order-1").unwrap(),
                product_id: ProductId::new("product-1").unwrap(),
                quantity: 1,
                unit_price: Money::new(5000).unwrap(),
            })
            .await
            .unwrap();

        assert_eq!(policy.event_handler.events.len(), 1);
        assert!(policy.shipping.scheduled.is_empty());
    }
}
