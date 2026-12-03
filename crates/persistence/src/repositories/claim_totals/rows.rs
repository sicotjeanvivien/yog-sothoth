use chrono::{DateTime, Utc};
use sqlx::types::BigDecimal;
use yog_core::{
    RepositoryError,
    domain::{ClaimTotals, ProtocolBucket},
};

use crate::repositories::helper::{convert_bigdecimal_to_decimal, parse_protocol};

pub(super) struct ClaimTotalsRow {
    pub(super) claims: i64,
    pub(super) claims_valued: i64,
    pub(super) amount_usd: BigDecimal,
    pub(super) owners: i64,
}

impl TryFrom<ClaimTotalsRow> for ClaimTotals {
    type Error = RepositoryError;

    fn try_from(row: ClaimTotalsRow) -> Result<Self, Self::Error> {
        Ok(Self {
            claims: row.claims,
            claims_valued: row.claims_valued,
            amount_usd: convert_bigdecimal_to_decimal(row.amount_usd, "amount_usd")?,
            owners: row.owners,
        })
    }
}

pub(super) struct ClaimBucketRow {
    pub(super) protocol: String,
    pub(super) bucket_from: DateTime<Utc>,
    pub(super) claims: i64,
    pub(super) claims_valued: i64,
    pub(super) amount_usd: BigDecimal,
    pub(super) owners: i64,
}

impl TryFrom<ClaimBucketRow> for ProtocolBucket<ClaimTotals> {
    type Error = RepositoryError;

    fn try_from(row: ClaimBucketRow) -> Result<Self, Self::Error> {
        Ok(Self {
            protocol: parse_protocol(&row.protocol)?,
            from: row.bucket_from,
            value: ClaimTotals::try_from(ClaimTotalsRow {
                claims: row.claims,
                claims_valued: row.claims_valued,
                amount_usd: row.amount_usd,
                owners: row.owners,
            })?,
        })
    }
}
