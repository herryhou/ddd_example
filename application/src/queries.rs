// application/queries.rs

use domain::OrderId;

pub struct GetOrderQuery {
    pub order_id: OrderId,
}
