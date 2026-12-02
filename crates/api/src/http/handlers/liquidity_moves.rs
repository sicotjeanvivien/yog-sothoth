//! The valued liquidity moves: a protocol's totals and series, and the moves of a protocol or a
//! pool. Their coverage is the liquidity's, measured from a later hour than the swaps.

pub(in crate::http) mod list;
pub(in crate::http) mod series;
pub(in crate::http) mod totals;

#[cfg(test)]
#[path = "liquidity_moves_tests.rs"]
mod tests;
