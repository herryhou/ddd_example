// application/event_handler.rs

use async_trait::async_trait;
use domain::order::DomainEvent;

#[async_trait]
pub trait DomainEventHandler {
    async fn handle(
        &mut self,
        event: DomainEvent,
    ) -> Result<(), EventHandlerError>;
}

#[derive(Debug)]
pub struct EventHandlerError;