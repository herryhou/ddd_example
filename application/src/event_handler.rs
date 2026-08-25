// application/event_handler.rs

use domain::order::DomainEvent;

pub trait DomainEventHandler {
    fn handle(
        &mut self,
        event: DomainEvent,
    ) -> Result<(), EventHandlerError>;
}

#[derive(Debug)]
pub struct EventHandlerError;