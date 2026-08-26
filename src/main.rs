//! Composition root: the only place that wires concrete
//! infrastructure adapters to the application-layer use cases.

use application::{
    dto::confirm_order::ConfirmOrderCommand,
    dto::create_order::{
        CreateOrderCommand,
        OrderItemCommand,
    },
    dto::get_order::GetOrderQuery,
    usecase::confirm_order::ConfirmOrderService,
    usecase::create_order::CreateOrderService,
    usecase::get_order::GetOrderHandler,
};
use domain::{
    CustomerId,
    Money,
    OrderId,
    ProductId,
};
use infrastructure::{
    in_memory_order_repository::InMemoryOrderRepository,
    order_event_handler::ConsoleOrderEventHandler,
};

#[tokio::main]
async fn main() {
    let mut repository = InMemoryOrderRepository::new();

    // Use case: create a draft order.
    CreateOrderService::execute(
        &mut repository,
        CreateOrderCommand {
            order_id: OrderId::new("order-1").expect("valid id"),
            customer_id: CustomerId::new("customer-1")
                .expect("valid id"),
            items: vec![OrderItemCommand {
                product_id: ProductId::new("product-1")
                    .expect("valid id"),
                quantity: 2,
                unit_price: Money::new(5000)
                    .expect("positive amount"),
            }],
        },
    )
    .await
    .unwrap();

    // Read side: query → handler → OrderView DTO.
    let view = GetOrderHandler::execute(
        &mut repository,
        GetOrderQuery {
            order_id: OrderId::new("order-1").expect("valid id"),
        },
    )
    .await
    .unwrap()
    .unwrap();

    println!(
        "Order {} for {}: {} cents ({})",
        view.order_id,
        view.customer_id,
        view.total_cents,
        view.status,
    );

    // Use case: confirm it and publish the domain event.
    let mut event_handler = ConsoleOrderEventHandler;

    ConfirmOrderService::execute(
        &mut repository,
        &mut event_handler,
        ConfirmOrderCommand {
            order_id: OrderId::new("order-1").expect("valid id"),
        },
    )
    .await
    .unwrap();
}
