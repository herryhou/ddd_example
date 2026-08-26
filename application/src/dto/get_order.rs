//! Input message for the get-order query.

use domain::OrderId;

pub struct GetOrderQuery {
    pub order_id: OrderId,
}
