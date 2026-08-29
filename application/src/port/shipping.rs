//! Port: scheduler that ships a confirmed order.

use async_trait::async_trait;
use domain::order::OrderId;

#[async_trait]
pub trait ShippingScheduler {
    async fn schedule(&mut self, order_id: OrderId) -> Result<(), ShippingError>;
}

#[derive(Debug, thiserror::Error)]
#[error("scheduling shipment failed")]
pub struct ShippingError;
