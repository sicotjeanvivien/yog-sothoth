use chrono::{TimeZone, Utc};
use rust_decimal::Decimal;
use serde_json::json;
use yog_core::domain::{PositionFirstDeposits, Protocol, ProtocolBucket};

use super::super::protocol_totals::ProtocolPositionFirstDepositsResponse;
use super::ProtocolPositionFirstDepositsBucketResponse;

/// Mutation: two counts or the two values exchanged, an unknown value written 0, or the bucket's
/// start dropped.
#[test]
fn each_value_of_the_first_deposits_is_under_its_name() {
    let known = PositionFirstDeposits {
        deposits: 3,
        deposits_valued: 2,
        mean_usd: Some(Decimal::from(5)),
        median_usd: Some(Decimal::from(4)),
    };
    let total = ProtocolPositionFirstDepositsResponse::new(Protocol::MeteoraDammV2, known);
    assert_eq!(
        serde_json::to_value(total).unwrap(),
        json!({
            "protocol": Protocol::MeteoraDammV2.as_str(),
            "deposits": 3,
            "depositsValued": 2,
            "meanUsd": "5",
            "medianUsd": "4",
        })
    );

    let bucket = ProtocolPositionFirstDepositsBucketResponse::from(ProtocolBucket {
        protocol: Protocol::MeteoraDammV2,
        from: Utc.with_ymd_and_hms(2026, 12, 3, 12, 0, 0).unwrap(),
        value: PositionFirstDeposits {
            deposits: 1,
            deposits_valued: 0,
            mean_usd: None,
            median_usd: None,
        },
    });
    assert_eq!(
        serde_json::to_value(bucket).unwrap(),
        json!({
            "from": "2026-12-03T12:00:00Z",
            "protocol": Protocol::MeteoraDammV2.as_str(),
            "deposits": 1,
            "depositsValued": 0,
            "meanUsd": null,
            "medianUsd": null,
        })
    );
}
