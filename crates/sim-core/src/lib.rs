//! Deterministic, in-memory educational network model.
mod model;
pub use model::*;
mod engine;
pub use engine::*;
#[cfg(test)]
mod tests;
