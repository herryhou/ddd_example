//! Adapter: handles domain events by printing them to the
//! console.

use application::port::event_handler::{DomainEventHandler, EventHandlerError};
use async_trait::async_trait;
use domain::order::DomainEvent;

pub struct ConsoleOrderEventHandler;

#[async_trait]
impl DomainEventHandler for ConsoleOrderEventHandler {
    async fn handle(&mut self, event: DomainEvent) -> Result<(), EventHandlerError> {
        match event {
            DomainEvent::OrderCreated {
                order_id,
                customer_id,
            } => {
                println!(
                    "Order {:?} was created for customer {:?} from domain-event",
                    order_id, customer_id
                );
            }
            DomainEvent::ItemAdded {
                order_id,
                product_id,
                quantity,
                unit_price,
            } => {
                println!(
                    "Order {:?} had {:?} x {:?} at {:?} added from domain-event",
                    order_id, quantity, product_id, unit_price
                );
            }
            DomainEvent::OrderConfirmed { order_id } => {
                println!("Order {:?} was confirmed from domain-event", order_id);
            }
            DomainEvent::DiscountApplied { order_id, percent } => {
                println!(
                    "Order {:?} received a {}% discount from domain-event",
                    order_id, percent
                );
            }
        }

        Ok(())
    }
}
