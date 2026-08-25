// main.rs

use application::{
    commands::{
        ConfirmOrderCommand,
        CreateOrderCommand,
        OrderItemCommand,
    },
    confirm_order::ConfirmOrderService,
    create_order::CreateOrderService,
    get_order::GetOrderQueryService,
    queries::GetOrderQuery,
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
    // Composition root: the only place that knows both the
    // use cases and the concrete infrastructure.
    let mut repository = InMemoryOrderRepository::new();

    // Use case: create a draft order.
    CreateOrderService::execute(
        &mut repository,
        CreateOrderCommand {
            order_id: OrderId::new("order-1"),
            customer_id: CustomerId::new("customer-1"),
            items: vec![OrderItemCommand {
                product_id: ProductId::new("product-1"),
                quantity: 2,
                unit_price: Money::new(5000),
            }],
        },
    )
    .await
    .unwrap();

    // Read side: query → query service → OrderView DTO.
    let view = GetOrderQueryService::execute(
        &mut repository,
        GetOrderQuery {
            order_id: OrderId::new("order-1"),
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

    // Use case: confirm it.
    let mut service = ConfirmOrderService::new(ConsoleOrderEventHandler);

    service
        .execute(
            &mut repository,
            ConfirmOrderCommand {
                order_id: OrderId::new("order-1"),
            },
        )
        .await
        .unwrap();
}
