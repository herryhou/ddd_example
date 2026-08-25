// domain/order.rs
use super::money::Money;

#[derive(Debug, Clone)]
pub enum DomainEvent {
    OrderConfirmed {
        order_id: OrderId,
    },
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct ProductId(String);

impl ProductId {
    pub fn new(value: impl Into<String>) -> Self {
        Self(value.into())
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct OrderId(String);

impl OrderId {
    pub fn new(value: impl Into<String>) -> Self {
        Self(value.into())
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct CustomerId(String);

impl CustomerId {
    pub fn new(value: impl Into<String>) -> Self {
        Self(value.into())
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

#[derive(Debug, Clone)]
pub struct OrderItem {
    // Not read by the demo flow yet; part of the model.
    #[allow(dead_code)]
    product_id: ProductId,
    quantity: u32,
    unit_price: Money,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum OrderStatus {
    Draft,
    Confirmed,
}

#[derive(Debug, Clone)]
pub struct Order {
    id: OrderId,
    customer_id: CustomerId,
    items: Vec<OrderItem>,
    status: OrderStatus,
    events: Vec<DomainEvent>,
}

impl Order {
    pub fn create(
        id: OrderId,
        customer_id: CustomerId,
    ) -> Self {
        Self {
            id,
            customer_id,
            items: Vec::new(),
            status: OrderStatus::Draft,
            events: Vec::new(),
        }
    }

    pub fn add_item(
        &mut self,
        product_id: ProductId,
        quantity: u32,
        unit_price: Money,
    ) -> Result<(), OrderError> {
        if quantity == 0 {
            return Err(OrderError::InvalidQuantity);
        }

        self.items.push(OrderItem {
            product_id,
            quantity,
            unit_price,
        });

        Ok(())
    }

    pub fn confirm(&mut self) -> Result<(), OrderError> {
        if self.items.is_empty() {
            return Err(OrderError::CannotConfirmEmptyOrder);
        }

        if self.status != OrderStatus::Draft {
            return Err(OrderError::AlreadyConfirmed);
        }

        self.status = OrderStatus::Confirmed;

        self.events.push(
            DomainEvent::OrderConfirmed {
                order_id: self.id.clone(),
            },
        );

        Ok(())
    }

    pub fn total(&self) -> Money {
        self.items.iter().fold(
            Money::zero(),
            |sum, item| {
                sum + item.unit_price
                    * item.quantity
            },
        )
    }

    pub fn pull_events(&mut self) -> Vec<DomainEvent> {
        std::mem::take(&mut self.events)
    }

    pub fn id(&self) -> &OrderId {
        &self.id
    }

    pub fn customer_id(&self) -> &CustomerId {
        &self.customer_id
    }

    pub fn status(&self) -> &OrderStatus {
        &self.status
    }
}

#[derive(Debug, PartialEq, Eq)]
pub enum OrderError {
    InvalidQuantity,
    CannotConfirmEmptyOrder,
    AlreadyConfirmed,
}
