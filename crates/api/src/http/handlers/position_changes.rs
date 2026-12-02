//! The position changes of the pools, read live: every protocol's, one protocol's, one pool's.
//! The life cycle of a protocol's positions, counted by yog-analytic: its totals and series.

pub(in crate::http) mod list;
pub(in crate::http) mod series;
pub(in crate::http) mod totals;
