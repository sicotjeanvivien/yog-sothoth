//! The TVL, a reading at an instant: the last reading, one reading per hour of a window, and its
//! change over a window.

pub(in crate::http) mod by_token;
pub(in crate::http) mod reading;
pub(in crate::http) mod series;
pub(in crate::http) mod totals;

#[cfg(test)]
#[path = "tvl_tests.rs"]
mod tests;
