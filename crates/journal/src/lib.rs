//! Trading journal — audit trail for all trade decisions.
//!
//! Every signal, order, rejection, and AI review is recorded.
//! Journal entries are immutable — never update, only insert.

pub mod repository;

pub use repository::*;
