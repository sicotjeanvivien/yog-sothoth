mod kind_response;
mod lock_response;

use chrono::{DateTime, Utc};
use rust_decimal::Decimal;
use serde::Serialize;
use utoipa::ToSchema;
use yog_core::domain::{LiquidityMove, LiquidityMoveKind, LiquidityMoveLock};

use crate::http::dto::response::protocols::ProtocolResponse;
use crate::http::dto::schema::UnsignedDecimal;

use kind_response::LiquidityMoveKindResponse;
use lock_response::LiquidityMoveLockResponse;

/// One valued liquidity move, with its pool's token symbols.
#[derive(Debug, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct LiquidityMoveResponse {
    protocol: ProtocolResponse,
    at: DateTime<Utc>,
    signature: String,
    pool_address: String,
    token_a_symbol: Option<String>,
    token_b_symbol: Option<String>,
    owner: String,
    kind: LiquidityMoveKindResponse,
    /// The lock its transaction puts on a position; `null` for a move valued before it was measured.
    lock: Option<LiquidityMoveLockResponse>,
    #[schema(value_type = UnsignedDecimal)]
    amount_usd: Decimal,
}

impl From<LiquidityMove> for LiquidityMoveResponse {
    fn from(m: LiquidityMove) -> Self {
        Self {
            protocol: m.protocol.into(),
            at: m.at,
            signature: m.signature,
            pool_address: m.pool_address.to_string(),
            token_a_symbol: m.token_a_symbol,
            token_b_symbol: m.token_b_symbol,
            owner: m.owner.to_string(),
            kind: match m.kind {
                LiquidityMoveKind::Create => LiquidityMoveKindResponse::Create,
                LiquidityMoveKind::Add => LiquidityMoveKindResponse::Add,
                LiquidityMoveKind::Remove => LiquidityMoveKindResponse::Remove,
            },
            lock: m.lock.map(|lock| match lock {
                LiquidityMoveLock::None => LiquidityMoveLockResponse::None,
                LiquidityMoveLock::Vesting => LiquidityMoveLockResponse::Vesting,
                LiquidityMoveLock::Permanent => LiquidityMoveLockResponse::Permanent,
            }),
            amount_usd: m.amount_usd,
        }
    }
}

#[cfg(test)]
#[path = "tests/item_tests.rs"]
mod tests;
