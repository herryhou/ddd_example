//! The Order aggregate root: value objects, domain events, and
//! the invariants that guard them.

use super::money::Money;

#[derive(Debug, Clone)]
pub enum DomainEvent {
    OrderConfirmed {
        order_id: OrderId,
    },
}

#[derive(Debug, thiserror::Error)]
pub enum IdError {
    #[error("id must not be empty")]
    Empty,
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct ProductId(String);

impl ProductId {
    pub fn new(value: impl Into<String>) -> Result<Self, IdError> {
        let value = value.into();

        if value.is_empty() {
            return Err(IdError::Empty);
        }

        Ok(Self(value))
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct OrderId(String);

impl OrderId {
    pub fn new(value: impl Into<String>) -> Result<Self, IdError> {
        let value = value.into();

        if value.is_empty() {
            return Err(IdError::Empty);
        }

        Ok(Self(value))
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct CustomerId(String);

impl CustomerId {
    pub fn new(value: impl Into<String>) -> Result<Self, IdError> {
        let value = value.into();

        if value.is_empty() {
            return Err(IdError::Empty);
        }

        Ok(Self(value))
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

#[derive(Debug, Clone)]
pub struct OrderItem {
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

        // One line per product: adding the same product again
        // increases the quantity of the existing line at its
        // original unit price.
        if let Some(item) = self
            .items
            .iter_mut()
            .find(|item| item.product_id == product_id)
        {
            item.quantity += quantity;

            return Ok(());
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

#[derive(Debug, thiserror::Error, PartialEq, Eq)]
pub enum OrderError {
    #[error("quantity must be greater than zero")]
    InvalidQuantity,
    #[error("cannot confirm an empty order")]
    CannotConfirmEmptyOrder,
    #[error("order is already confirmed")]
    AlreadyConfirmed,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn empty_ids_are_rejected() {
        assert!(matches!(
            OrderId::new(""),
            Err(IdError::Empty)
        ));
        assert!(matches!(
            CustomerId::new(""),
            Err(IdError::Empty)
        ));
        assert!(matches!(
            ProductId::new(""),
            Err(IdError::Empty)
        ));
    }

    #[test]
    fn adding_same_product_twice_merges_into_one_line() {
        let mut order = Order::create(
            OrderId::new("order-1").unwrap(),
            CustomerId::new("customer-1").unwrap(),
        );

        order
            .add_item(
                ProductId::new("product-1").unwrap(),
                2,
                Money::new(3000).unwrap(),
            )
            .unwrap();
        order
            .add_item(
                ProductId::new("product-1").unwrap(),
                3,
                Money::new(5000).unwrap(),
            )
            .unwrap();

        // One line at the first unit price: 5 x 3000.
        assert_eq!(
            order.total(),
            Money::new(15000).unwrap()
        );
    }
}
