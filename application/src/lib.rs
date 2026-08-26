//! Application layer: one use case per module, plus the ports
//! (traits) that adapters implement.
//!
//! Convention: use cases are stateless — collaborators are
//! passed to `execute` per call, the input message last.
//! Commands are named `<Verb><Entity>Service`, queries
//! `<Verb><Entity>Handler`.

pub mod commands;
pub mod confirm_order;
pub mod create_order;
pub mod event_handler;
pub mod get_order;
pub mod order_queries;
pub mod order_repository;
pub mod queries;
