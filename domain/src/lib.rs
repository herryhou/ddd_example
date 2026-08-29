//! The order domain: the aggregate, its value objects, and its
//! events. No IO, no framework dependencies.

pub mod discount;
pub mod money;
pub mod order;

pub use discount::{Discount, LoyaltyDiscountRule};
pub use money::Money;
pub use order::{CustomerId, OrderId, ProductId};
