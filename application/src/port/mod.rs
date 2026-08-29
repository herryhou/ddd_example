//! Ports: the traits that adapters implement to serve the use
//! cases. Traits live here, implementations in infrastructure.

pub mod event_handler;
pub mod order_queries;
pub mod order_repository;
pub mod shipping;
