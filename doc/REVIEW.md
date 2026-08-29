**Real issues**

- **Event/state mismatch on merged line items** (`domain/src/order.rs`, `add_item`): when the same `product_id` is added twice, the stored total uses the *first* call's unit price, but the emitted `ItemAdded` events carry each call's own (possibly different) quantity/price. Any consumer reconstructing state from the event stream (event sourcing, audit log, projections) will compute a different total than the aggregate itself. Either emit a corrected/merged event, or reject a second add at a different price.

- **No optimistic concurrency**: `InMemoryOrderRepository::save` blindly overwrites (`orders.insert`). Two concurrent `find_by_id` → mutate → `save` calls on the same order will silently lose one writer's changes. Fine for a demo, but worth a comment/TODO given the rest of the code is careful about documenting the save+publish non-atomicity.

- **Overflow**: `Money::new` validates non-negative but not overflow; `Money::mul`/`Add` can wrap/panic in debug on large `quantity`/`cents`. Not urgent for a demo, but `cents: i64` combined with `u32` quantity multiplication is the one spot a malicious/bad input could realistically overflow.

**Minor / style**

- `confirm()` checks `items.is_empty()` before `status != Draft` — harmless today (can't have a confirmed empty order) but if you ever add item removal, an emptied *confirmed* order would report `CannotConfirmEmptyOrder` instead of `AlreadyConfirmed`, which is the more accurate error. Consider swapping the order of the checks.

- `OrderItem` has no accessor/getter — fine now since nothing needs it, but `OrderQueries`/`OrderView` will need one if you ever want line-item detail in the read model.

- Root `Cargo.toml` pulls in `domain`/`application`/`infrastructure` as direct dependencies of the binary crate in addition to `src/controller.rs` using them — correct, just flagging that `main.rs`'s only real job is composition root + a hardcoded demo scenario; there's no way to run a different scenario without editing code (acceptable for a demo, not for anything real).
