//! Query use case: fetch an order's read model by id.

use crate::{
    dto::get_order::GetOrderQuery,
    port::order_queries::{
        OrderQueries,
        OrderView,
    },
    port::order_repository::RepositoryError,
};

pub struct GetOrderHandler;

impl GetOrderHandler {
    pub async fn execute<Q>(
        queries: &mut Q,
        query: GetOrderQuery,
    ) -> Result<Option<OrderView>, GetOrderError>
    where
        Q: OrderQueries,
    {
        let view = queries.find_order(&query.order_id).await?;

        Ok(view)
    }
}

#[derive(Debug, thiserror::Error)]
pub enum GetOrderError {
    #[error(transparent)]
    Repository(#[from] RepositoryError),
}

#[cfg(test)]
mod tests {
    use super::*;
    use async_trait::async_trait;
    use domain::OrderId;

    // Test doubles: the ports defined by the application layer
    // are all a test needs — no infrastructure required.
    struct FakeOrderQueries {
        view: Option<OrderView>,
    }

    #[async_trait]
    impl OrderQueries for FakeOrderQueries {
        async fn find_order(
            &mut self,
            _id: &OrderId,
        ) -> Result<Option<OrderView>, RepositoryError> {
            Ok(self.view.clone())
        }
    }

    fn view() -> OrderView {
        OrderView {
            order_id: "order-1".to_string(),
            customer_id: "customer-1".to_string(),
            status: "Draft".to_string(),
            total_cents: 10000,
        }
    }

    fn query() -> GetOrderQuery {
        GetOrderQuery {
            order_id: OrderId::new("order-1").unwrap(),
        }
    }

    #[tokio::test]
    async fn get_order_returns_view() {
        let mut queries = FakeOrderQueries {
            view: Some(view()),
        };

        let result =
            GetOrderHandler::execute(&mut queries, query())
                .await
                .unwrap();

        assert_eq!(result, Some(view()));
    }

    #[tokio::test]
    async fn missing_order_returns_none() {
        let mut queries = FakeOrderQueries { view: None };

        let result =
            GetOrderHandler::execute(&mut queries, query())
                .await
                .unwrap();

        assert!(result.is_none());
    }
}
