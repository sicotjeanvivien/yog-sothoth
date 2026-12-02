//! `/api/protocols`: the catalogue, read live, and one protocol's entry of it.

pub(in crate::http) mod get;
pub(in crate::http) mod list;

#[cfg(test)]
#[path = "protocols_tests.rs"]
mod tests;
