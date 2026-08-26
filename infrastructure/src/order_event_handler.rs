//! Adapter: handles domain events by printing them to the
//! console.

use async_trait::async_trait;
use application::port::event_handler::{
    DomainEventHandler,
    EventHandlerError,
};
use domain::order::DomainEvent;

pub struct ConsoleOrderEventHandler;

#[async_trait]
impl DomainEventHandler for ConsoleOrderEventHandler {
    async fn handle(
        &mut self,
        event: DomainEvent,
    ) -> Result<(), EventHandlerError> {
        match event {
            DomainEvent::OrderConfirmed { order_id } => {
                println!(
                    "Order {:?} was confirmed from domain-event",
                    order_id
                );
            }
        }

        Ok(())
    }
}