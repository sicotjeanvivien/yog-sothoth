//! The rotation runs: a protocol's list, totals and series, and a pool's list. The lists and
//! totals end at the last tranche written, the series at `asOf`.

pub(in crate::http) mod list;
pub(in crate::http) mod series;
pub(in crate::http) mod totals;

#[cfg(test)]
#[path = "rotation_runs_tests.rs"]
mod tests;
