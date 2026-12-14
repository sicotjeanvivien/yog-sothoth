//! Unit tests for the envelopes that add a `total` or `bucketTotals`: two protocols, which the prod
//! does not have.

use chrono::{DateTime, Utc};
use rust_decimal::Decimal;
use serde_json::{Value, json, to_value};
use yog_core::domain::{
    FrozenHours, FrozenPeriod, LiquidityTurnover, MeteoraDammV2BirthLock, MeteoraDammV2LpFeeSplit,
    MeteoraDammV2PoolBirthLocks, PoolCreationsPart, Protocol, ProtocolBucket,
    ProtocolLiquidityTurnover, ProtocolPoolCreations, ProtocolSwapActivity, ProtocolTvlChange,
    SwapActivity, SwapActivityPart, TvlReading, Window,
};

use super::{
    LiquidityTurnoverTotalsResponse, PoolCreationTotalsResponse, ProtocolSwapSeriesResponse,
    ProtocolSwapTotalsResponse, TvlTotalsResponse,
};
use crate::application::{Measured, SeriesInterval, SwapTotals};
use crate::http::dto::response::{
    ProtocolPoolCreationsResponse, ProtocolSwapActivityBucketResponse,
    ProtocolSwapActivityResponse, ProtocolTvlChangeResponse,
};
use crate::testing::at_october;

const BOTH: [Protocol; 2] = [Protocol::MeteoraDammV2, Protocol::MeteoraDlmm];

fn period() -> FrozenPeriod {
    FrozenPeriod::of(
        FrozenHours {
            first: at_october(1, 0),
            last_frozen: at_october(20, 12),
        },
        Window::Day,
        None,
    )
}

fn activity() -> SwapActivity {
    SwapActivity {
        swaps: 2,
        volume_usd: Some(Decimal::TEN),
        fees_usd: None,
        lp_fees_usd: None,
        protocol_fees_usd: None,
        referral_fees_usd: None,
        pool_hours: 3,
        pool_hours_valued: 1,
        protocol_part: None,
    }
}

fn measured<T>(items: Vec<T>) -> Measured<Vec<T>> {
    Measured {
        period: Some(period()),
        items,
    }
}

fn reading(at: DateTime<Utc>, tvl: i64) -> TvlReading {
    TvlReading {
        at,
        tvl_usd: Some(Decimal::from(tvl)),
    }
}

/// Mutation: the block in the flattened fields, which every `total` row shares — or dropped from
/// the DAMM v2 row.
#[test]
fn the_damm_v2_split_is_in_its_row_never_in_total() {
    let split = || SwapActivity {
        protocol_part: Some(SwapActivityPart::MeteoraDammV2(MeteoraDammV2LpFeeSplit {
            claiming_fees_usd: Some(Decimal::ONE),
            compounding_fees_usd: None,
        })),
        ..activity()
    };
    let totals = SwapTotals {
        measured: Measured {
            period: None,
            items: vec![ProtocolSwapActivity {
                protocol: Protocol::MeteoraDammV2,
                activity: split(),
                pools: None,
            }],
        },
        previous: None,
    };
    let body = to_value(
        ProtocolSwapTotalsResponse::<ProtocolSwapActivityResponse>::new(Window::Day, None, totals),
    )
    .unwrap();
    let block = json!({ "claimingFeesUsd": "1", "compoundingFeesUsd": null });
    assert_eq!(body["items"][0]["meteoraDammV2"], block);
    assert_eq!(body["total"].get("meteoraDammV2"), None);

    let series = vec![ProtocolBucket {
        protocol: Protocol::MeteoraDammV2,
        from: at_october(20, 13),
        value: split(),
    }];
    let body = to_value(ProtocolSwapSeriesResponse::<
        ProtocolSwapActivityBucketResponse,
    >::new(
        Window::Day, SeriesInterval::Hour, measured(series)
    ))
    .unwrap();
    assert_eq!(body["items"][0]["meteoraDammV2"], block);
    assert_eq!(body["bucketTotals"][0].get("meteoraDammV2"), None);
}

/// Mutation: a `total` dropped from its envelope, or read off one row: under one protocol the two
/// would look alike — or kept beside `bucketTotals` on a series; or the births' locks put in it.
#[test]
fn each_envelope_sums_its_protocols_in_total() {
    let swaps = BOTH.map(|protocol| ProtocolSwapActivity {
        protocol,
        activity: activity(),
        pools: Some(4),
    });
    let totals = SwapTotals {
        measured: Measured {
            period: None,
            items: swaps.to_vec(),
        },
        previous: None,
    };
    let body = to_value(
        ProtocolSwapTotalsResponse::<ProtocolSwapActivityResponse>::new(Window::Day, None, totals),
    )
    .unwrap();
    assert_eq!(body["total"]["volumeUsd"], json!("20"));
    assert_eq!(body["total"]["pools"], json!(8));
    assert_eq!(body["items"].as_array().map(Vec::len), Some(2));
    assert_eq!(body["previous"], Value::Null);

    let at = at_october(20, 13);
    let series = BOTH.map(|protocol| ProtocolBucket {
        protocol,
        from: at,
        value: activity(),
    });
    let body = to_value(ProtocolSwapSeriesResponse::<
        ProtocolSwapActivityBucketResponse,
    >::new(
        Window::Day,
        SeriesInterval::Hour,
        measured(series.to_vec()),
    ))
    .unwrap();
    assert_eq!(body["bucketTotals"].as_array().map(Vec::len), Some(1));
    assert_eq!(body["bucketTotals"][0]["volumeUsd"], json!("20"));
    assert_eq!(body.get("total"), None);

    let changes = BOTH.map(|protocol| ProtocolTvlChange {
        protocol,
        end: reading(at, 100),
        start: Some(reading(at, 90)),
        discovered_tvl_usd: Some(Decimal::ONE),
        protocol_part: None,
    });
    let body = to_value(TvlTotalsResponse::<ProtocolTvlChangeResponse>::new(
        Window::Day,
        measured(changes.to_vec()),
    ))
    .unwrap();
    assert_eq!(body["total"]["endTvlUsd"], json!("200"));
    assert_eq!(body["total"]["changeUsd"], json!("18"));

    let none = MeteoraDammV2BirthLock {
        pools: 5,
        median_locked_share: None,
        median_vesting_seconds: None,
    };
    let unlocked = MeteoraDammV2BirthLock { pools: 0, ..none };
    let locks = PoolCreationsPart::MeteoraDammV2(MeteoraDammV2PoolBirthLocks {
        none,
        vesting: unlocked,
        permanent: unlocked,
        both: unlocked,
    });
    let creations = BOTH.map(|protocol| ProtocolPoolCreations {
        protocol,
        pools: 5,
        protocol_part: (protocol == Protocol::MeteoraDammV2).then_some(locks),
    });
    let body = to_value(
        PoolCreationTotalsResponse::<ProtocolPoolCreationsResponse>::new(
            Window::Day,
            measured(creations.to_vec()),
        ),
    )
    .unwrap();
    assert_eq!(body["total"]["pools"], json!(10));
    assert_eq!(
        body["items"][0]["meteoraDammV2"]["locks"]["none"]["pools"],
        json!(5)
    );
    assert_eq!(body["items"][1].get("meteoraDammV2"), None);
    assert_eq!(body["total"].get("meteoraDammV2"), None);

    let turnover = LiquidityTurnover {
        turnover: Some(Decimal::TWO),
        pool_hours: 6,
        pool_hours_valued: 2,
    };
    let rows = BOTH.map(|protocol| ProtocolLiquidityTurnover {
        protocol,
        turnover,
        tvl_at: Some(at),
    });
    let body = to_value(LiquidityTurnoverTotalsResponse::new(
        Window::Day,
        measured(rows.to_vec()),
        Some(turnover),
    ))
    .unwrap();
    assert_eq!(body["total"]["turnover"], json!("2"));
    assert_eq!(body["items"][0]["tvlAt"], json!("2026-10-20T13:00:00Z"));
    assert_eq!(body["coverageUnit"], json!("poolHours"));
}
