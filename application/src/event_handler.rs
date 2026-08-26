//! Port: subscriber for domain events raised by the aggregate.

use async_trait::async_trait;
use domain::order::DomainEvent;

#[async_trait]
pub trait DomainEventHandler {
    async fn handle(
        &mut self,
        event: DomainEvent,
    ) -> Result<(), EventHandlerError>;
}

#[derive(Debug, thiserror::Error)]
#[error("event handler failed")]
pub struct EventHandlerError;