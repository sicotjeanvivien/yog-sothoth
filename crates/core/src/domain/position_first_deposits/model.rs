//! The first deposit of each position opened in a pool that already existed, valued once by
//! yog-analytic, summed by protocol.

use rust_decimal::Decimal;

/// A protocol's first deposits over a period. The mean and the median skip the deposits not
/// valued, which `deposits - deposits_valued` counts; `None` when none is valued.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PositionFirstDeposits {
    pub deposits: i64,
    pub deposits_valued: i64,
    pub mean_usd: Option<Decimal>,
    /// Over the period: it does not combine across periods.
    pub median_usd: Option<Decimal>,
}
