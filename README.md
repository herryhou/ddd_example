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
└── infrastructure/     adapters; implements application's ports
```

Dependency direction (all arrows point inward):

```
 main ──▶ infrastructure ──▶ application ──▶ domain
```

`domain` has no dependencies. `application` defines port traits
(`OrderRepository`, `DomainEventHandler`, `OrderQueries`) and depends
only on `domain`. `infrastructure` implements those ports with concrete
types (in-memory store, console event handler). `main` is the only
place that knows both sides.

Try it: add `use application::…` inside `domain/src/` — it will not
compile.

## Write path (command side)

```
CreateOrderCommand  ─▶ CreateOrderService::execute(&mut repo, cmd)
ConfirmOrderCommand ─▶ ConfirmOrderService::execute(&mut repo, cmd, handler)
```

1. The service loads the aggregate through the repository port.
2. The aggregate enforces its own invariants (`confirm` rejects an
   empty or already-confirmed order; `add_item` rejects quantity 0)
   and records domain events.
3. The service saves, then publishes the pulled events. (Save + publish
   is not atomic here — a real system would use an outbox.)

## Read path (query side)

```
GetOrderQuery ─▶ GetOrderQueryService::execute(&mut queries, qry) ─▶ OrderView
```

The read port (`OrderQueries`) returns `OrderView`, a DTO of plain
primitives — query consumers never see the aggregate or domain types.
A missing order is `None`, not an error. Write and read share one
in-memory store but separate ports; swapping in a projected read model
later touches only `infrastructure`.

|                | write                    | read                       |
| -------------- | ------------------------ | -------------------------- |
| message        | `commands.rs`            | `queries.rs`               |
| service        | `*Service::execute(…)`   | `GetOrderQueryService`     |
| port           | `OrderRepository`        | `OrderQueries`             |
| returns        | `()` (events as side effect) | `Option<OrderView>`    |

## Design decisions

- **Services borrow the repository per call** instead of owning it.
  Several use cases share one store; `&mut R` at the call site makes
  that a compile-time guarantee and marks the unit-of-work boundary —
  in a real system this is where a transaction would open and commit.
- **Ports live in `application`**, implemented in `infrastructure` —
  dependency inversion, so the use cases stay unaware of storage or
  delivery details.
- **Tests use only ports**: every service test runs against in-test
  fakes; no infrastructure is loaded.

## Run it

```sh
cargo run
```

```
Order order-1 for customer-1: 10000 cents (Draft)
Order OrderId("order-1") was confirmed from domain-event
```

```sh
cargo test --workspace
```
