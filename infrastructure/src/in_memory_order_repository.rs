//! Adapter: an in-memory OrderRepository and OrderQueries.

use std::collections::HashMap;

use application::port::order_queries::{OrderQueries, OrderView};
use application::port::order_repository::{OrderRepository, RepositoryError};
use async_trait::async_trait;
use domain::order::{CustomerId, Order, OrderId, OrderStatus};

pub struct InMemoryOrderRepository {
    orders: HashMap<OrderId, Order>,
}

impl InMemoryOrderRepository {
    pub fn new() -> Self {
        Self {
            orders: HashMap::new(),
        }
    }
}

#[async_trait]
impl OrderRepository for InMemoryOrderRepository {
    /// Blindly overwrites any previously saved version of the
    /// order: there is no optimistic concurrency check, so two
    /// interleaved find → mutate → save sequences on the same
    /// order silently lose one writer's changes. Add a version
    /// field with compare-and-swap before any real use.
    async fn save(&mut self, order: Order) -> Result<(), RepositoryError> {
        self.orders.insert(order.id().clone(), order);

        Ok(())
    }

    async fn find_by_id(&mut self, id: &OrderId) -> Result<Option<Order>, RepositoryError> {
        Ok(self.orders.get(id).cloned())
    }

    async fn find_confirmed_by_customer(
        &mut self,
        customer_id: &CustomerId,
    ) -> Result<Vec<Order>, RepositoryError> {
        Ok(self
            .orders
            .values()
            .filter(|order| {
                order.customer_id() == customer_id && order.status() == &OrderStatus::Confirmed
            })
            .cloned()
            .collect())
    }
}

#[async_trait]
impl OrderQueries for InMemoryOrderRepository {
    async fn find_order(&mut self, id: &OrderId) -> Result<Option<OrderView>, RepositoryError> {
        Ok(self.orders.get(id).map(|order| OrderView {
            order_id: order.id().as_str().to_string(),
            customer_id: order.customer_id().as_str().to_string(),
            status: match order.status() {
                OrderStatus::Draft => "Draft",
                OrderStatus::Confirmed => "Confirmed",
            }
            .to_string(),
            total_cents: order.total().cents(),
            discount_percent: order.discount().percent(),
        }))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use application::port::order_queries::OrderView;
    use domain::order::Order;
    use domain::{CustomerId, Discount, Money, ProductId};

    #[tokio::test]
    async fn find_confirmed_by_customer_returns_only_that_customers_confirmed_orders() {
        let mut store = InMemoryOrderRepository::new();

        let mut confirmed = Order::create(
            OrderId::new("order-1").unwrap(),
            CustomerId::new("customer-1").unwrap(),
        );
        confirmed
            .add_item(
                ProductId::new("product-1").unwrap(),
                1,
                Money::new(5000).unwrap(),
            )
            .unwrap();
        confirmed.confirm().unwrap();

        let mut draft = Order::create(
            OrderId::new("order-2").unwrap(),
            CustomerId::new("customer-1").unwrap(),
        );
        draft
            .add_item(
                ProductId::new("product-2").unwrap(),
                1,
                Money::new(3000).unwrap(),
            )
            .unwrap();

        let mut other_customer = Order::create(
            OrderId::new("order-3").unwrap(),
            CustomerId::new("customer-2").unwrap(),
        );
        other_customer
            .add_item(
                ProductId::new("product-3").unwrap(),
                1,
                Money::new(2000).unwrap(),
            )
            .unwrap();
        other_customer.confirm().unwrap();

        for order in [confirmed, draft, other_customer] {
            store.save(order).await.unwrap();
        }

        let history = store
            .find_confirmed_by_customer(&CustomerId::new("customer-1").unwrap())
            .await
            .unwrap();

        // The draft and the other customer's order are excluded.
        assert_eq!(history.len(), 1);
        assert_eq!(history[0].id(), &OrderId::new("order-1").unwrap());
    }

    #[tokio::test]
    async fn read_side_maps_saved_order_to_view() {
        let mut store = InMemoryOrderRepository::new();

        let mut order = Order::create(
            OrderId::new("order-1").unwrap(),
            CustomerId::new("customer-1").unwrap(),
        );

        order
            .add_item(
                ProductId::new("product-1").unwrap(),
                2,
                Money::new(5000).unwrap(),
            )
            .unwrap();
        order.apply_discount(Discount::new(10).unwrap());

        store.save(order).await.unwrap();

        let view = store
            .find_order(&OrderId::new("order-1").unwrap())
            .await
            .unwrap()
            .unwrap();

        assert_eq!(
            view,
            OrderView {
                order_id: "order-1".to_string(),
                customer_id: "customer-1".to_string(),
                status: "Draft".to_string(),
                total_cents: 9000,
                discount_percent: 10,
            }
        );
    }
}
