//! The resource `liquidity-turnover`: how many times the liquidity deposited changed hands, by
//! protocol and for the protocols combined.

mod liquidity_turnover_response;
mod protocol;
mod totals;

pub(crate) use totals::LiquidityTurnoverTotalsResponse;
