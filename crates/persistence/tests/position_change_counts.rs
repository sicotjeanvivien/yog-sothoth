//! `PgPositionChangeCountsRepository` under `yog_api`: the position changes of a protocol over a
//! frozen period, from the hours yog-analytic wrote, seeded here.

use chrono::{DateTime, Duration, Utc};
use sqlx::PgPool;
use yog_core::domain::{
    FrozenPeriod, PositionChangeCounts, PositionChangeCountsLookup, Protocol, ProtocolBucket,
    TranchePeriod,
};
use yog_persistence::PgPositionChangeCountsRepository;

use super::helpers::{DAMM, DLMM, as_of, period, setup_roles_and_connect_as};

async fn insert_hour(pool: &PgPool, protocol: &str, bucket: DateTime<Utc>, n: i64) {
    sqlx::query(
        "INSERT INTO analytic_protocol_position_changes_hourly
           (protocol, bucket, opened, vesting_locks, permanent_locks, splits, closed)
         VALUES ($1, $2, $3, $3 * 2, $3 * 3, $3 * 4, $3 * 5)",
    )
    .bind(protocol)
    .bind(bucket)
    .bind(n)
    .execute(pool)
    .await
    .unwrap();
}

/// Mutation: a bound of the period dropped, or the protocol filter — the hour before the window,
/// the open hour or DLMM's hour summed in.
#[sqlx::test(migrations = "./migrations")]
async fn the_totals_sum_the_protocols_hours_of_the_period(pool: PgPool) {
    insert_hour(&pool, DAMM, as_of() - Duration::hours(11), 100).await;
    insert_hour(&pool, DAMM, as_of() - Duration::hours(10), 1).await;
    insert_hour(&pool, DAMM, as_of() - Duration::hours(1), 2).await;
    insert_hour(&pool, DAMM, as_of(), 100).await;
    insert_hour(&pool, DLMM, as_of() - Duration::hours(1), 100).await;
    let repository =
        PgPositionChangeCountsRepository::new(setup_roles_and_connect_as(&pool, "yog_api").await);

    let totals = repository
        .find_totals(&period(10), Protocol::MeteoraDammV2)
        .await
        .unwrap();

    assert_eq!(
        totals,
        Some(PositionChangeCounts {
            opened: 3,
            vesting_locks: 6,
            permanent_locks: 9,
            splits: 12,
            closed: 15,
        })
    );
}

/// `n` of each change, as `insert_hour` writes them.
fn counts(n: i64) -> PositionChangeCounts {
    PositionChangeCounts {
        opened: n,
        vesting_locks: n * 2,
        permanent_locks: n * 3,
        splits: n * 4,
        closed: n * 5,
    }
}

fn damm_bucket(
    from: DateTime<Utc>,
    value: PositionChangeCounts,
) -> ProtocolBucket<PositionChangeCounts> {
    ProtocolBucket {
        protocol: Protocol::MeteoraDammV2,
        from,
        value,
    }
}

/// Mutation: a bucket before the coverage or the open hour summed in, a bucket without an hour
/// written listed as 0, DLMM's hour joined, or a bucket's protocol not the one read.
#[sqlx::test(migrations = "./migrations")]
async fn the_series_sums_the_hours_written_by_bucket_from_the_coverage(pool: PgPool) {
    let hours = |n| as_of() - Duration::hours(n);
    insert_hour(&pool, DAMM, hours(7), 100).await;
    insert_hour(&pool, DAMM, hours(6), 1).await;
    insert_hour(&pool, DAMM, hours(5), 2).await;
    insert_hour(&pool, DLMM, hours(4), 100).await;
    insert_hour(&pool, DAMM, hours(2), 0).await;
    insert_hour(&pool, DAMM, as_of(), 100).await;
    let repository =
        PgPositionChangeCountsRepository::new(setup_roles_and_connect_as(&pool, "yog_api").await);
    let period = FrozenPeriod {
        from: hours(8),
        as_of: as_of(),
        covered_since: hours(6),
    };

    let series = repository
        .list_buckets(&period, Duration::hours(2), Protocol::MeteoraDammV2)
        .await
        .unwrap();

    assert_eq!(
        series,
        vec![
            damm_bucket(hours(6), counts(3)),
            damm_bucket(hours(2), counts(0))
        ]
    );
}

/// Mutation: a tranche before the coverage listed, a tranche without a change left out, or a
/// tranche's protocol not the one read.
#[sqlx::test(migrations = "./migrations")]
async fn the_tranches_count_the_events_from_the_coverage_at_0_without_one(pool: PgPool) {
    let minutes = |n| as_of() - Duration::minutes(n);
    for (signature, at) in [("early", minutes(12)), ("opened", minutes(8))] {
        sqlx::query(
            "INSERT INTO meteora_damm_v2_create_position_events
               (pool_address, signature, owner, position, position_nft_mint, timestamp, slot,
                event_index)
             VALUES ('pool', $1, 'owner', $1, 'nft', $2, 0, 0)",
        )
        .bind(signature)
        .bind(at)
        .execute(&pool)
        .await
        .unwrap();
    }
    let repository =
        PgPositionChangeCountsRepository::new(setup_roles_and_connect_as(&pool, "yog_api").await);
    let period = TranchePeriod {
        from: minutes(20),
        as_of: as_of(),
        covered_since: minutes(10),
    };
    let opened = PositionChangeCounts {
        opened: 1,
        ..counts(0)
    };

    let damm = repository
        .list_tranches(&period, Protocol::MeteoraDammV2)
        .await
        .unwrap();
    let dlmm = repository
        .list_tranches(&period, Protocol::MeteoraDlmm)
        .await
        .unwrap();

    assert_eq!(
        damm,
        vec![
            damm_bucket(minutes(10), opened),
            damm_bucket(minutes(5), counts(0))
        ]
    );
    assert_eq!(dlmm, vec![]);
}
