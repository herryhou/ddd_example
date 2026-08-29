//! Application layer: use cases, their input messages, and the
//! ports (traits) that adapters implement.
//!
//! Layout by role: `dto/` input messages, `usecase/` one module
//! per use case, `port/` traits and their errors.
//!
//! Convention: use cases are stateless — collaborators are
//! passed to `execute` per call, the input message last.
//! Commands are named `<Verb><Entity>Service`, queries
//! `<Verb><Entity>Handler`.

pub mod dto;
pub mod policy;
pub mod port;
pub mod usecase;
