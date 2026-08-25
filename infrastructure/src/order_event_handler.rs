// infrastructure/order_event_handler.rs

use application::event_handler::{
    DomainEventHandler,
    EventHandlerError,
};
use domain::order::DomainEvent;

pub struct ConsoleOrderEventHandler;

impl DomainEventHandler for ConsoleOrderEventHandler {
    fn handle(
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