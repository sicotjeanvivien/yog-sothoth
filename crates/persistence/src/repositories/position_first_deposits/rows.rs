use chrono::{DateTime, Utc};
use sqlx::types::BigDecimal;
use yog_core::{
    RepositoryError,
    domain::{PositionFirstDeposits, ProtocolBucket},
};

use crate::repositories::helper::{convert_bigdecimal_to_decimal, parse_protocol};

pub(super) struct FirstDepositsRow {
    pub(super) deposits: i64,
    pub(super) deposits_valued: i64,
    pub(super) mean_usd: Option<BigDecimal>,
    pub(super) median_usd: Option<BigDecimal>,
}

impl TryFrom<FirstDepositsRow> for PositionFirstDeposits {
    type Error = RepositoryError;

    fn try_from(row: FirstDepositsRow) -> Result<Self, Self::Error> {
        Ok(Self {
            deposits: row.deposits,
            deposits_valued: row.deposits_valued,
            // ⚠️ `AVG` answers at a scale of 16 or more: `5.0000000000000000` on the wire.
            mean_usd: row
                .mean_usd
                .map(|v| convert_bigdecimal_to_decimal(v, "mean_usd").map(|d| d.normalize()))
                .transpose()?,
            median_usd: row
                .median_usd
                .map(|v| convert_bigdecimal_to_decimal(v, "median_usd"))
                .transpose()?,
        })
    }
}

pub(super) struct FirstDepositsBucketRow {
    pub(super) protocol: String,
    pub(super) bucket_from: DateTime<Utc>,
    pub(super) deposits: i64,
    pub(super) deposits_valued: i64,
    pub(super) mean_usd: Option<BigDecimal>,
    pub(super) median_usd: Option<BigDecimal>,
}

impl TryFrom<FirstDepositsBucketRow> for ProtocolBucket<PositionFirstDeposits> {
    type Error = RepositoryError;

    fn try_from(row: FirstDepositsBucketRow) -> Result<Self, Self::Error> {
        Ok(Self {
            protocol: parse_protocol(&row.protocol)?,
            from: row.bucket_from,
            value: PositionFirstDeposits::try_from(FirstDepositsRow {
                deposits: row.deposits,
                deposits_valued: row.deposits_valued,
                mean_usd: row.mean_usd,
                median_usd: row.median_usd,
            })?,
        })
    }
}
