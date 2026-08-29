# ddd — Clean Architecture + DDD demo in Rust

A small order-management demo showing how the ideas behind Clean
Architecture, Domain-Driven Design, and CQRS map onto Rust — with the
dependency rule enforced by the compiler, not by convention.

The point of the project: **the outside world triggers use cases by
sending commands (and queries) to application services. Domain objects
are never touched directly.**

## Workspace layout

Each layer is its own crate, so an illegal dependency is a build error:

```
ddd/
├── src/main.rs         composition root — wires concrete infra to use cases
├── domain/             the business model; depends on nothing
├── application/        use cases; depends only on domain
│   ├── dto/            *Command / *Query messages the outside world sends
│   ├── policy.rs       event-driven policies: react to events, trigger commands
│   ├── port/           traits the use cases depend on (repo, queries, events)
│   └── usecase/        one module per use case
└── infrastructure/     adapters; implements application's ports
```

Dependency direction (all arrows point inward):

```
 main ──▶ infrastructure ──▶ application ──▶ domain
```

`domain` has no dependencies. `application` defines port traits
(`OrderRepository`, `DomainEventHandler`, `OrderQueries`,
`ShippingScheduler`) and depends only on `domain`. `infrastructure`
implements those ports with concrete
types (in-memory store, console event handler). `main` is the only
place that knows both sides.

Try it: add `use application::…` inside `domain/src/` — it will not
compile.

## Write path (command side)

```
CreateOrderCommand  ─▶ CreateOrderService::execute(&mut repo, handler, cmd)
ConfirmOrderCommand ─▶ ConfirmOrderService::execute(&mut repo, handler, cmd)
```

1. The service creates the aggregate (`Order::create`) or loads it
   through the repository port.
2. The aggregate enforces its own invariants (`confirm` rejects an
   empty or already-confirmed order; `add_item` rejects quantity 0)
   and records domain events (`OrderCreated`, `ItemAdded` per call —
   reporting what was added, not the merged line — `OrderConfirmed`).
3. The service saves, then publishes the pulled events. (Save + publish
   is not atomic here — a real system would use an outbox.)

## Read path (query side)

```
GetOrderQuery ─▶ GetOrderHandler::execute(&mut queries, qry) ─▶ OrderView
```

The read port (`OrderQueries`) returns `OrderView`, a DTO of plain
primitives — query consumers never see the aggregate or domain types.
A missing order is `None`, not an error. Write and read share one
in-memory store but separate ports; swapping in a projected read model
later touches only `infrastructure`.

|              | write                        | read                    |
| ------------ | ---------------------------- | ----------------------- |
| message      | `*Command` (in `dto/`)       | `*Query` (in `dto/`)    |
| use case     | `*Service::execute(…)`       | `*Handler::execute(…)`  |
| port         | `OrderRepository`            | `OrderQueries`          |
| returns      | `()` (events as side effect) | `Option<OrderView>`     |

### Naming rules (CQRS)

A name's suffix says which side of the CQRS split it lives on:

- **`Command` / `Service`** — write side. The service loads the
  aggregate, runs domain logic, saves through `OrderRepository`, and
  publishes events.
- **`Query` / `Handler`** — read side. The handler delegates to
  `OrderQueries` and returns a view DTO; no aggregate, no writes, no
  events.

So the read use case is `GetOrderHandler::execute(GetOrderQuery)`,
not `GetOrderService::execute(GetOrderCommand)`: a "Service" taking a
"Command" promises state changes this body never makes.

## Event-driven policies

Events are not only observed — a **policy** reacts to them by
triggering a follow-up command:

```
OrderConfirmed ─▶ ShipmentPolicy ─▶ ShippingScheduler::schedule(order_id)
```

`ShipmentPolicy` (`application/src/policy.rs`) is a decorator: it
implements `DomainEventHandler` itself, forwards every event to the
wrapped handler, and on `OrderConfirmed` invokes the
`ShippingScheduler` port. The use cases never know a policy sits in
the chain — `main` wires `ShipmentPolicy::new(ConsoleOrderEventHandler,
ConsoleShippingScheduler)` and every service publishes through it
unchanged.

## Design decisions

- **Services borrow the repository per call** instead of owning it.
  Several use cases share one store; `&mut R` at the call site makes
  that a compile-time guarantee and marks the unit-of-work boundary —
  in a real system this is where a transaction would open and commit.
- **Ports live in `application`**, implemented in `infrastructure` —
  dependency inversion, so the use cases stay unaware of storage or
  delivery details.
- **Ports and use cases are async** (`#[async_trait]`, `async fn
  execute`, tokio in `main`), so I/O-backed adapters drop in without
  touching use-case code.
- **A policy is just another event handler**: reactions to events
  (ship on confirm) compose by decoration at the composition root, so
  a new reaction needs no use-case changes.
- **Tests use only ports**: every service test runs against in-test
  fakes; no infrastructure is loaded.

## Run it

```sh
cargo run
```

```
Order OrderId("order-1") was created for customer CustomerId("customer-1") from domain-event
Order OrderId("order-1") had 2 x ProductId("product-1") at Money { cents: 5000 } added from domain-event
Order order-1 for customer-1: 10000 cents (Draft)
Order OrderId("order-1") was confirmed from domain-event
Shipment scheduled for order OrderId("order-1") from policy
```

```sh
cargo test --workspace
```
