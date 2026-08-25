// application/get_order.rs

use crate::{
    order_queries::{
        OrderQueries,
        OrderView,
    },
    order_repository::RepositoryError,
    queries::GetOrderQuery,
};

pub struct GetOrderQueryService;

impl GetOrderQueryService {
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

// Payloads are read in tests and by future error handling.
#[allow(dead_code)]
#[derive(Debug)]
pub enum GetOrderError {
    Repository(RepositoryError),
}

impl From<RepositoryError> for GetOrderError {
    fn from(error: RepositoryError) -> Self {
        Self::Repository(error)
    }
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
            order_id: OrderId::new("order-1"),
        }
    }

    #[tokio::test]
    async fn get_order_returns_view() {
        let mut queries = FakeOrderQueries {
            view: Some(view()),
        };

        let result =
            GetOrderQueryService::execute(&mut queries, query())
                .await
                .unwrap();

        assert_eq!(result, Some(view()));
    }

    #[tokio::test]
    async fn missing_order_returns_none() {
        let mut queries = FakeOrderQueries { view: None };

        let result =
            GetOrderQueryService::execute(&mut queries, query())
                .await
                .unwrap();

        assert!(result.is_none());
    }
}
