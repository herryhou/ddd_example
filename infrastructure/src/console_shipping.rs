//! Adapter: schedules shipments by printing them to the console.

use application::port::shipping::{ShippingError, ShippingScheduler};
use async_trait::async_trait;
use domain::order::OrderId;

pub struct ConsoleShippingScheduler;

#[async_trait]
impl ShippingScheduler for ConsoleShippingScheduler {
    async fn schedule(&mut self, order_id: OrderId) -> Result<(), ShippingError> {
        println!("Shipment scheduled for order {:?} from policy", order_id);

        Ok(())
    }
}
