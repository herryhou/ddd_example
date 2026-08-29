//! Composition root: the only place that wires concrete
//! infrastructure adapters to the controller.

mod controller;

use application::policy::ShipmentPolicy;
use controller::{OrderController, OrderLineInput};
use infrastructure::{
    console_shipping::ConsoleShippingScheduler,
    in_memory_order_repository::InMemoryOrderRepository,
    order_event_handler::ConsoleOrderEventHandler,
};

#[tokio::main]
async fn main() {
    // Event-driven policy: forwards events to the console handler
    // and reacts to OrderConfirmed by scheduling a shipment.
    let event_handler = ShipmentPolicy::new(ConsoleOrderEventHandler, ConsoleShippingScheduler);
    let mut app = OrderController::new(InMemoryOrderRepository::new(), event_handler);

    // Use case: create a draft order.
    app.create_draft_order(
        "order-1",
        "customer-1",
        &[OrderLineInput {
            product_id: "product-1",
            quantity: 2,
            unit_price_cents: 5000,
        }],
    )
    .await
    .unwrap();

    // Read side: query → handler → OrderView DTO.
    let view = app
        .show_order("order-1")
        .await
        .unwrap()
        .expect("order exists");

    println!(
        "Order {} for {}: {} cents ({})",
        view.order_id, view.customer_id, view.total_cents, view.status,
    );

    // Use case: confirm it and publish the domain event.
    app.confirm_order("order-1").await.unwrap();
}
