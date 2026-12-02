//! The swaps, read live, and their measures: their totals, their series, by token — for every
//! protocol, one protocol, or one pool.

pub(in crate::http) mod by_token;
pub(in crate::http) mod list;
pub(in crate::http) mod series;
pub(in crate::http) mod totals;

#[cfg(test)]
#[path = "swaps_tests.rs"]
mod tests;
