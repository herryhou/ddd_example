//! Input messages (queries) for the order read side.

use domain::OrderId;

pub struct GetOrderQuery {
    pub order_id: OrderId,
}
