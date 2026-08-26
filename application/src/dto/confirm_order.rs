//! Input message for the confirm-order use case.

use domain::OrderId;

pub struct ConfirmOrderCommand {
    pub order_id: OrderId,
}
