//! The births of `PgAnalyticRepository` (060): each DAMM v2 pool born, ranked by the locks of its
//! creation transaction, written when its hour is frozen.

use chrono::{DateTime, Duration, Utc};
use sqlx::PgPool;
use sqlx::types::BigDecimal;
use yog_core::domain::{AnalyticRepository, CycleWrite};
use yog_persistence::PgAnalyticRepository;

use super::helpers::{as_of, pk, setup_roles_and_connect_as};

/// An event's transaction and instant.
#[derive(Clone, Copy)]
pub(super) struct Place<'a> {
    pub(super) signature: &'a str,
    pub(super) at: DateTime<Utc>,
}

pub(super) fn place(signature: &str, at: DateTime<Utc>) -> Place<'_> {
    Place { signature, at }
}

/// A vesting lock: `cliff_unlock` at `cliff_point`, then `per_period` every `frequency`.
#[derive(Clone, Copy)]
pub(super) struct Vesting {
    pub(super) cliff_point: i64,
    pub(super) frequency: i64,
    pub(super) cliff_unlock: i64,
    pub(super) per_period: i64,
    pub(super) periods: i32,
}

/// A pool of 1 000 starting liquidity, activated by timestamp (`1`) or by slot (`0`).
pub(super) async fn birth(
    pool: &PgPool,
    address: &str,
    creator: &str,
    p: Place<'_>,
    activation_type: i16,
) {
    sqlx::query(
        "INSERT INTO meteora_damm_v2_initialize_pool_events
           (pool_address, signature, token_a_mint, token_b_mint, creator, payer, alpha_vault,
            sqrt_min_price, sqrt_max_price, sqrt_price, liquidity,
            activation_type, activation_point, collect_fee_mode, pool_type,
            token_a_flag, token_b_flag, token_a_amount, token_b_amount,
            total_amount_a, total_amount_b, pool_fees_raw, timestamp, slot, event_index)
         VALUES ($1, $2, 'a', 'b', $3, 'p', 'v', 0, 0, 0, 1000, $4, 0, 0, 0, 0, 0, 0, 0, 0, 0,
                 '\\x00', $5, 0, 0)",
    )
    .bind(address)
    .bind(p.signature)
    .bind(creator)
    .bind(activation_type)
    .bind(p.at)
    .execute(pool)
    .await
    .unwrap();
}

pub(super) async fn vest(pool: &PgPool, address: &str, p: Place<'_>, index: i32, v: Vesting) {
    sqlx::query(
        "INSERT INTO meteora_damm_v2_lock_position_events
           (pool_address, signature, position, owner, vesting, cliff_point, period_frequency,
            cliff_unlock_liquidity, liquidity_per_period, number_of_period, timestamp, slot,
            event_index)
         VALUES ($1, $2, 'position', 'owner', 'vesting', $3, $4, $5, $6, $7, $8, 0, $9)",
    )
    .bind(address)
    .bind(p.signature)
    .bind(v.cliff_point)
    .bind(v.frequency)
    .bind(BigDecimal::from(v.cliff_unlock))
    .bind(BigDecimal::from(v.per_period))
    .bind(v.periods)
    .bind(p.at)
    .bind(index)
    .execute(pool)
    .await
    .unwrap();
}

pub(super) async fn lock_for_good(
    pool: &PgPool,
    address: &str,
    p: Place<'_>,
    index: i32,
    amount: i64,
) {
    sqlx::query(
        "INSERT INTO meteora_damm_v2_permanent_lock_position_events
           (pool_address, signature, position, lock_liquidity_amount,
            total_permanent_locked_liquidity, timestamp, slot, event_index)
         VALUES ($1, $2, 'position', $3, $3, $4, 0, $5)",
    )
    .bind(address)
    .bind(p.signature)
    .bind(BigDecimal::from(amount))
    .bind(p.at)
    .bind(index)
    .execute(pool)
    .await
    .unwrap();
}

/// A move of `delta` liquidity, `add` or `remove`.
async fn move_liquidity(pool: &PgPool, address: &str, p: Place<'_>, kind: &str, delta: i64) {
    sqlx::query(
        "INSERT INTO meteora_damm_v2_liquidity_events
           (pool_address, signature, liquidity_event_kind, amount_a, amount_b, liquidity_delta,
            reserve_a_after, reserve_b_after, position, owner, timestamp, slot, event_index)
         VALUES ($1, $2, $3, 0, 0, $4, 0, 0, 'position', 'owner', $5, 0, $6)",
    )
    .bind(address)
    .bind(p.signature)
    .bind(kind)
    .bind(BigDecimal::from(delta))
    .bind(p.at)
    .bind(delta as i32)
    .execute(pool)
    .await
    .unwrap();
}

/// A vesting of `liquidity` released whole at `cliff_point`.
pub(super) fn cliff(cliff_point: i64, liquidity: i64) -> Vesting {
    Vesting {
        cliff_point,
        frequency: 0,
        cliff_unlock: liquidity,
        per_period: 0,
        periods: 0,
    }
}

/// The cycle that writes the hours from 3 h before [`as_of`] through the last one, and freezes
/// the first two.
async fn freeze(pool: &PgPool) -> Result<(), yog_core::RepositoryError> {
    let cycle = CycleWrite {
        tranches_from: as_of() - Duration::hours(3),
        tranches_through: as_of() - Duration::minutes(5),
        from: as_of() - Duration::hours(3),
        through: as_of() - Duration::hours(1),
        freeze_through: Some(as_of() - Duration::hours(2)),
        at: as_of() + Duration::minutes(10),
    };
    PgAnalyticRepository::new(setup_roles_and_connect_as(pool, "yog_analytic").await)
        .write_cycle(&cycle)
        .await
        .map(|_| ())
}

type Written = (String, Option<BigDecimal>, Option<BigDecimal>);

async fn written(pool: &PgPool, address: &str) -> Option<Written> {
    sqlx::query_as(
        "SELECT lock_kind, locked_share, vesting_seconds FROM analytic_pool_births
          WHERE pool_address = $1",
    )
    .bind(address)
    .fetch_optional(pool)
    .await
    .unwrap()
}

async fn kind(pool: &PgPool, address: &str) -> String {
    written(pool, address).await.expect("written").0
}

fn dec(value: &str) -> BigDecimal {
    value.parse().unwrap()
}

/// Mutation: a vesting and a permanent lock ranked as one of them; or the locks matched on the
/// pool alone — a lock of a later transaction taken for one at birth.
#[sqlx::test]
async fn a_birth_takes_the_kind_of_the_locks_its_creation_transaction_put(pool: PgPool) {
    let at = as_of() - Duration::hours(3) + Duration::minutes(10);
    let [none, vesting, permanent, both, later] = [1, 2, 3, 4, 5].map(|s| pk(s).to_string());
    for address in [&none, &vesting, &permanent, &both, &later] {
        let creation = place(address, at);
        birth(&pool, address, "creator", creation, 1).await;
    }
    vest(&pool, &vesting, place(&vesting, at), 1, cliff(0, 100)).await;
    lock_for_good(&pool, &permanent, place(&permanent, at), 1, 100).await;
    vest(&pool, &both, place(&both, at), 1, cliff(0, 100)).await;
    lock_for_good(&pool, &both, place(&both, at), 2, 100).await;
    let after = place("after", at);
    vest(&pool, &later, after, 1, cliff(0, 100)).await;
    lock_for_good(&pool, &later, after, 2, 100).await;

    freeze(&pool).await.unwrap();

    assert_eq!(kind(&pool, &none).await, "none");
    assert_eq!(kind(&pool, &vesting).await, "vesting");
    assert_eq!(kind(&pool, &permanent).await, "permanent");
    assert_eq!(kind(&pool, &both).await, "both");
    assert_eq!(kind(&pool, &later).await, "none");
}

/// Mutation: the share of one lock taken, not their sum; the vesting's first release taken, not
/// its last; or a duration given to a pool activated by slot, whose schedule counts slots.
#[sqlx::test]
async fn a_share_sums_the_locks_and_a_vesting_ends_at_its_last_release(pool: PgPool) {
    let at = as_of() - Duration::hours(3) + Duration::minutes(10);
    let epoch = at.timestamp();
    let [twice, by_slot, both, none] = [1, 2, 3, 4].map(|s| pk(s).to_string());
    for (address, activation) in [(&twice, 1), (&by_slot, 0), (&both, 1), (&none, 1)] {
        let creation = place(address, at);
        birth(&pool, address, "creator", creation, activation).await;
    }
    let schedule = Vesting {
        cliff_point: epoch + 3600,
        frequency: 60,
        cliff_unlock: 100,
        per_period: 10,
        periods: 5,
    };
    let creation = place(&twice, at);
    vest(&pool, &twice, creation, 1, schedule).await;
    vest(&pool, &twice, creation, 2, cliff(epoch + 100, 50)).await;
    vest(&pool, &by_slot, place(&by_slot, at), 1, cliff(5000, 250)).await;
    vest(&pool, &both, place(&both, at), 1, cliff(epoch + 60, 100)).await;
    lock_for_good(&pool, &both, place(&both, at), 2, 300).await;

    freeze(&pool).await.unwrap();

    let twice = written(&pool, &twice).await.unwrap();
    assert_eq!((twice.1, twice.2), (Some(dec("0.2")), Some(dec("3900"))));
    let by_slot = written(&pool, &by_slot).await.unwrap();
    assert_eq!((by_slot.1, by_slot.2), (Some(dec("0.25")), None));
    let both = written(&pool, &both).await.unwrap();
    assert_eq!((both.1, both.2), (Some(dec("0.4")), Some(dec("60"))));
    let none = written(&pool, &none).await.unwrap();
    assert_eq!((none.1, none.2), (None, None));
}

/// Mutation: the share taken of the starting liquidity alone, net of a removal, or of a deposit of
/// a later transaction too.
#[sqlx::test]
async fn a_share_is_of_the_liquidity_the_creation_put_in(pool: PgPool) {
    let at = as_of() - Duration::hours(3) + Duration::minutes(10);
    let address = pk(1).to_string();
    let creation = place(&address, at);
    birth(&pool, &address, "creator", creation, 1).await;
    move_liquidity(&pool, &address, creation, "add", 1000).await;
    move_liquidity(&pool, &address, creation, "remove", 500).await;
    move_liquidity(&pool, &address, place("after", at), "add", 3000).await;
    lock_for_good(&pool, &address, creation, 1, 1000).await;

    freeze(&pool).await.unwrap();

    let written = written(&pool, &address).await.unwrap();
    assert_eq!(written.1, Some(dec("0.5")));
}

/// Mutation: the births written over the hours the cycle writes, not those it freezes — a birth of
/// the open hour written before its locks are all in; or from the start of time.
#[sqlx::test]
async fn a_birth_is_written_when_its_hour_is_frozen(pool: PgPool) {
    let [before, frozen, open] = [1, 2, 3].map(|s| pk(s).to_string());
    for (address, hours) in [(&before, 4), (&frozen, 2), (&open, 1)] {
        let at = as_of() - Duration::hours(hours) + Duration::minutes(10);
        birth(&pool, address, "creator", place(address, at), 1).await;
    }

    freeze(&pool).await.unwrap();

    assert!(written(&pool, &before).await.is_none());
    assert!(written(&pool, &frozen).await.is_some());
    assert!(written(&pool, &open).await.is_none());
}

/// Mutation: a row per creation event, not per pool — a creation ingested twice fails every cycle.
#[sqlx::test]
async fn a_pool_created_twice_is_born_once(pool: PgPool) {
    let address = pk(1).to_string();
    let at = as_of() - Duration::hours(2) + Duration::minutes(10);
    birth(&pool, &address, "creator", place(&address, at), 1).await;
    birth(&pool, &address, "creator", place("again", at), 1).await;

    freeze(&pool).await.unwrap();

    let born: i64 = sqlx::query_scalar("SELECT count(*) FROM analytic_pool_births")
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(born, 1);
}

/// Mutation: the insert made to skip a birth already written — an hour frozen twice would pass
/// unseen.
#[sqlx::test]
async fn a_birth_written_twice_fails_the_cycle(pool: PgPool) {
    let address = pk(1).to_string();
    let at = as_of() - Duration::hours(2) + Duration::minutes(10);
    birth(&pool, &address, "creator", place(&address, at), 1).await;
    sqlx::query(
        "INSERT INTO analytic_pool_births (pool_address, protocol, timestamp, creator, lock_kind)
         VALUES ($1, 'meteora_damm_v2', $2, 'creator', 'none')",
    )
    .bind(&address)
    .bind(at)
    .execute(&pool)
    .await
    .unwrap();

    assert!(freeze(&pool).await.is_err());
    let frozen: i64 =
        sqlx::query_scalar("SELECT count(*) FROM analytic_hours WHERE frozen_at IS NOT NULL")
            .fetch_one(&pool)
            .await
            .unwrap();
    assert_eq!(frozen, 0, "the failed cycle must freeze nothing");
}
