// application/commands.rs

use domain::{
    CustomerId,
    Money,
    OrderId,
    ProductId,
};

pub struct OrderItemCommand {
    pub product_id: ProductId,
    pub quantity: u32,
    pub unit_price: Money,
}

pub struct CreateOrderCommand {
    pub order_id: OrderId,
    pub customer_id: CustomerId,
    pub items: Vec<OrderItemCommand>,
}

pub struct ConfirmOrderCommand {
    pub order_id: OrderId,
}
