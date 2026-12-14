//! `PgPoolCreationsRepository` under `yog_api`: the births of one protocol, seeded here, their
//! locks and their creators.

use chrono::{DateTime, Duration, Utc};
use rust_decimal::Decimal;
use sqlx::PgPool;
use yog_core::Cursor;
use yog_core::domain::{
    CreatorBirths, CreatorBirthsCursor, MeteoraDammV2BirthLock, MeteoraDammV2PoolBirthLocks,
    PoolCreationsLookup, PoolCreationsPart, Protocol, TranchePeriod, Window,
};
use yog_persistence::PgPoolCreationsRepository;

use super::analytic_pool_births::{birth, cliff, lock_for_good, place, vest};
use super::helpers::{
    DAMM, DLMM, as_of, period, pk, setup_roles_and_connect_as, write_frozen_hours,
};

async fn repository(pool: &PgPool) -> PgPoolCreationsRepository {
    PgPoolCreationsRepository::new(setup_roles_and_connect_as(pool, "yog_api").await)
}

/// Mutation: the protocol filter of the creations dropped — DLMM's counted.
#[sqlx::test(migrations = "./migrations")]
async fn a_protocols_creations_count_only_it(pool: PgPool) {
    for (protocol, births) in [(DAMM, 2), (DLMM, 50)] {
        sqlx::query(
            "INSERT INTO analytic_protocol_births_hourly (protocol, bucket, births)
             VALUES ($1, $2 - INTERVAL '1 hour', $3), ($1, $2 - INTERVAL '2 hours', $3)",
        )
        .bind(protocol)
        .bind(as_of())
        .bind(births)
        .execute(&pool)
        .await
        .unwrap();
    }
    let repository = repository(&pool).await;
    let day = period(24);

    let totals = PoolCreationsLookup::list_totals(&repository, &day, Some(Protocol::MeteoraDammV2))
        .await
        .unwrap();
    let hourly = PoolCreationsLookup::list_hourly(&repository, &day, Some(Protocol::MeteoraDammV2))
        .await
        .unwrap();
    let all = PoolCreationsLookup::list_totals(&repository, &day, None)
        .await
        .unwrap();

    assert_eq!(totals.len(), 1);
    assert_eq!(totals[0].pools, 4);
    assert_eq!(hourly.len(), 2);
    assert_eq!(all.len(), 2);
}

/// Mutation: yog-analytic's births written from the creations alone — an hour without one
/// unwritten, its window without totals.
#[sqlx::test(migrations = "./migrations")]
async fn a_protocols_hour_without_a_creation_reads_zero(pool: PgPool) {
    write_frozen_hours(&pool, 24).await;
    let repository = repository(&pool).await;
    let day = period(24);

    let totals = PoolCreationsLookup::list_totals(&repository, &day, None)
        .await
        .unwrap();
    let hourly = PoolCreationsLookup::list_hourly(&repository, &day, None)
        .await
        .unwrap();
    let daily =
        PoolCreationsLookup::list_buckets(&repository, &day, chrono::Duration::days(1), None)
            .await
            .unwrap();

    assert_eq!(
        totals.len(),
        1,
        "DAMM v2 alone, DLMM unmeasured: {totals:?}"
    );
    assert_eq!(totals[0].pools, 0);
    assert_eq!(hourly.len(), 24);
    assert!(hourly.iter().all(|b| b.value.pools == 0));
    assert_eq!(daily.len(), 1);
    let slices =
        PoolCreationsLookup::list_buckets(&repository, &day, chrono::Duration::hours(6), None)
            .await
            .unwrap();
    assert_eq!(slices.len(), 4);
}

/// A birth written by yog-analytic: `kind`, its share and its vesting's duration.
async fn written(
    pool: &PgPool,
    (address, creator): (&str, &str),
    at: DateTime<Utc>,
    (kind, share, seconds): (&str, Option<&str>, Option<&str>),
) {
    written_for(pool, DAMM, (address, creator), at, kind).await;
    sqlx::query(
        "UPDATE analytic_pool_births SET locked_share = $2::NUMERIC, vesting_seconds = $3::NUMERIC
          WHERE pool_address = $1",
    )
    .bind(address)
    .bind(share)
    .bind(seconds)
    .execute(pool)
    .await
    .unwrap();
}

async fn written_for(
    pool: &PgPool,
    protocol: &str,
    (address, creator): (&str, &str),
    at: DateTime<Utc>,
    kind: &str,
) {
    sqlx::query(
        "INSERT INTO analytic_pool_births (pool_address, protocol, timestamp, creator, lock_kind)
         VALUES ($1, $2, $3, $4, $5)",
    )
    .bind(address)
    .bind(protocol)
    .bind(at)
    .bind(creator)
    .bind(kind)
    .execute(pool)
    .await
    .unwrap();
}

async fn births_hourly(pool: &PgPool, protocol: &str, hours_back: i32, births: i64) {
    sqlx::query(
        "INSERT INTO analytic_protocol_births_hourly (protocol, bucket, births)
         VALUES ($1, $2 - make_interval(hours => $3), $4)",
    )
    .bind(protocol)
    .bind(as_of())
    .bind(hours_back)
    .bind(births)
    .execute(pool)
    .await
    .unwrap();
}

fn locks_of(part: Option<PoolCreationsPart>) -> MeteoraDammV2PoolBirthLocks {
    let PoolCreationsPart::MeteoraDammV2(locks) = part.expect("a DAMM v2 row carries its locks");
    locks
}

fn sum(locks: &MeteoraDammV2PoolBirthLocks) -> i64 {
    locks.none.pools + locks.vesting.pools + locks.permanent.pools + locks.both.pools
}

fn d(value: &str) -> Decimal {
    value.parse().unwrap()
}

fn lock(pools: i64, share: Option<&str>, seconds: Option<&str>) -> MeteoraDammV2BirthLock {
    MeteoraDammV2BirthLock {
        pools,
        median_locked_share: share.map(d),
        median_vesting_seconds: seconds.map(d),
    }
}

/// Mutation: a kind counted under another, its median taken over every kind's or as the lower
/// middle, or its births keyed to another bucket — the kinds no longer summing to the pools; or
/// the block put on DLMM's row; or a median served with the trailing zeros of its NUMERIC.
#[sqlx::test(migrations = "./migrations")]
async fn the_locks_of_a_protocols_births_sum_to_its_pools(pool: PgPool) {
    births_hourly(&pool, DAMM, 1, 4).await;
    births_hourly(&pool, DAMM, 2, 3).await;
    births_hourly(&pool, DLMM, 1, 5).await;
    let last = as_of() - Duration::minutes(50);
    let before = as_of() - Duration::minutes(110);
    for (seed, at, kind) in [
        (1, last, ("vesting", Some("0.1"), Some("100"))),
        (2, last, ("vesting", Some("0.30000"), Some("200.000"))),
        (3, last, ("vesting", Some("0.5"), Some("300"))),
        (4, last, ("none", None, None)),
        (5, before, ("permanent", Some("0.3"), None)),
        (6, before, ("both", Some("0.4"), Some("50"))),
        (7, before, ("permanent", Some("0.6"), None)),
    ] {
        written(&pool, (&pk(seed).to_string(), "creator"), at, kind).await;
    }
    let repository = repository(&pool).await;
    let day = period(24);

    let totals = PoolCreationsLookup::list_totals(&repository, &day, None)
        .await
        .unwrap();
    let damm = totals
        .iter()
        .find(|row| row.protocol == Protocol::MeteoraDammV2)
        .unwrap();
    let dlmm = totals
        .iter()
        .find(|row| row.protocol == Protocol::MeteoraDlmm)
        .unwrap();
    assert_eq!(
        locks_of(damm.protocol_part),
        MeteoraDammV2PoolBirthLocks {
            none: lock(1, None, None),
            vesting: lock(3, Some("0.3"), Some("200")),
            permanent: lock(2, Some("0.45"), None),
            both: lock(1, Some("0.4"), Some("50")),
        }
    );
    assert_eq!(sum(&locks_of(damm.protocol_part)), damm.pools);
    let vesting = locks_of(damm.protocol_part).vesting;
    let served = (vesting.median_locked_share, vesting.median_vesting_seconds);
    let served = served
        .0
        .zip(served.1)
        .map(|(s, v)| (s.to_string(), v.to_string()));
    assert_eq!(served, Some(("0.3".into(), "200".into())));
    assert_eq!(dlmm.protocol_part, None);

    let hourly = PoolCreationsLookup::list_hourly(&repository, &day, None)
        .await
        .unwrap();
    let six_hours = PoolCreationsLookup::list_buckets(&repository, &day, Duration::hours(6), None)
        .await
        .unwrap();
    let mut damm_buckets = 0;
    for bucket in hourly.iter().chain(&six_hours) {
        if bucket.protocol == Protocol::MeteoraDammV2 {
            let locks = locks_of(bucket.value.protocol_part);
            assert_eq!(sum(&locks), bucket.value.pools, "{bucket:?}");
            damm_buckets += 1;
        } else {
            assert_eq!(bucket.value.protocol_part, None);
        }
    }
    assert!(damm_buckets >= 3, "two hours and a 6-hour bucket read");
}

/// The last hour, through the tranche ending at [`as_of`].
fn last_hour() -> TranchePeriod {
    TranchePeriod {
        from: as_of() - Duration::hours(1),
        as_of: as_of(),
        covered_since: as_of() - Duration::hours(1),
    }
}

/// Mutation: the last hour's locks read from the table yog-analytic writes at the freeze, which
/// holds none of them yet; or from both, a frozen birth counted twice.
#[sqlx::test(migrations = "./migrations")]
async fn the_last_hours_locks_are_read_from_the_creations(pool: PgPool) {
    let [vesting, none, earlier] = [1, 2, 3].map(|s| pk(s).to_string());
    let at = as_of() - Duration::minutes(30);
    birth(&pool, &vesting, "creator", place(&vesting, at), 1).await;
    vest(&pool, &vesting, place(&vesting, at), 1, cliff(0, 100)).await;
    let late = as_of() - Duration::minutes(10);
    birth(&pool, &none, "creator", place(&none, late), 1).await;
    written_for(&pool, DAMM, (&none, "creator"), late, "none").await;
    let early = as_of() - Duration::hours(2);
    birth(&pool, &earlier, "creator", place(&earlier, early), 1).await;
    lock_for_good(&pool, &earlier, place(&earlier, early), 1, 100).await;
    let repository = repository(&pool).await;

    let totals = PoolCreationsLookup::list_totals_in_tranches(&repository, &last_hour(), None)
        .await
        .unwrap();
    let tranches = PoolCreationsLookup::list_tranches(&repository, &last_hour(), None)
        .await
        .unwrap();

    let locks = locks_of(totals[0].protocol_part);
    assert_eq!((locks.none.pools, locks.vesting.pools), (1, 1));
    assert_eq!(locks.permanent.pools, 0);
    assert_eq!(sum(&locks), totals[0].pools);
    assert_eq!(tranches.len(), 12);
    for tranche in &tranches {
        assert_eq!(
            sum(&locks_of(tranche.value.protocol_part)),
            tranche.value.pools
        );
    }
    let vested = tranches.iter().find(|t| t.from == at).unwrap();
    assert_eq!(locks_of(vested.value.protocol_part).vesting.pools, 1);
}

fn creator_cursor(cursor: Option<Cursor>) -> Option<CreatorBirthsCursor> {
    cursor.map(|cursor| match cursor {
        Cursor::CreatorBirths(c) => *c,
        other => panic!("not a creator's cursor: {other:?}"),
    })
}

/// Mutation: the keyset breaking a tie the wrong way, or comparing `<=` — a creator skipped or
/// read twice; another protocol's births, or ones out of the window, counted; the cursor
/// carrying another end; a later page read as the first.
#[sqlx::test(migrations = "./migrations")]
async fn the_creators_are_read_in_pages_without_a_gap_or_a_repeat(pool: PgPool) {
    let [a, b, c, e] = [101, 102, 103, 104].map(|s| pk(s).to_string());
    let at = as_of() - Duration::hours(2);
    let mut seed = 0;
    let mut born = async |creator: &str, protocol: &str, at: DateTime<Utc>, kind: &str| {
        seed += 1;
        written_for(&pool, protocol, (&pk(seed).to_string(), creator), at, kind).await;
    };
    for kind in ["vesting", "none", "none"] {
        born(&a, DAMM, at, kind).await;
    }
    for creator in [&b, &b, &c, &c, &e] {
        born(creator, DAMM, at, "permanent").await;
    }
    born(&e, DLMM, at, "none").await;
    born(&e, DAMM, as_of() - Duration::hours(30), "none").await;
    let repository = repository(&pool).await;
    let day = period(24);

    let mut read: Vec<CreatorBirths> = Vec::new();
    let mut firsts = Vec::new();
    let mut cursor = None;
    loop {
        let page = PoolCreationsLookup::list_by_creator(
            &repository,
            Protocol::MeteoraDammV2,
            &day,
            Window::Day,
            cursor,
            2,
        )
        .await
        .unwrap();
        firsts.push(page.is_first);
        read.extend(page.items);
        cursor = creator_cursor(page.next_cursor);
        if let Some(c) = &cursor {
            assert_eq!(c.as_of, day.as_of);
        }
        if page.is_last {
            assert!(cursor.is_none());
            break;
        }
    }

    assert_eq!(firsts, [true, false]);
    let (first_tie, second_tie) = if b < c { (&b, &c) } else { (&c, &b) };
    let order: Vec<String> = read.iter().map(|c| c.creator.to_string()).collect();
    assert_eq!(order, [a.as_str(), first_tie, second_tie, e.as_str()]);
    assert_eq!(read.iter().map(|c| c.pools).sum::<i64>(), 8);
    assert_eq!(
        (
            read[0].none,
            read[0].vesting,
            read[0].permanent,
            read[0].both
        ),
        (2, 1, 0, 0)
    );
}

/// Mutation: the last hour's creators read from the table, which holds none of its births yet.
#[sqlx::test(migrations = "./migrations")]
async fn the_last_hours_creators_are_read_from_the_creations(pool: PgPool) {
    let creator = pk(100).to_string();
    for seed in [1, 2] {
        let address = pk(seed).to_string();
        let at = as_of() - Duration::minutes(20);
        birth(&pool, &address, &creator, place(&address, at), 1).await;
    }
    let repository = repository(&pool).await;

    let page = PoolCreationsLookup::list_by_creator_in_tranches(
        &repository,
        Protocol::MeteoraDammV2,
        &last_hour(),
        Window::Hour,
        None,
        50,
    )
    .await
    .unwrap();

    assert_eq!(page.items.len(), 1);
    assert_eq!((page.items[0].pools, page.items[0].none), (2, 2));
}
