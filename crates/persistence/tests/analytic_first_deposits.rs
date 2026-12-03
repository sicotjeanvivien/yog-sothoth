//! The first deposits of `PgAnalyticRepository` (059): the first `add` of each position opened in
//! a pool that already existed, with the value its move took; and their totals by protocol, read
//! by `PgPositionFirstDepositsRepository`.

use chrono::{DateTime, Duration, Utc};
use rust_decimal::Decimal;
use sqlx::PgPool;
use sqlx::types::BigDecimal;
use yog_core::domain::{
    FrozenPeriod, PositionFirstDeposits, PositionFirstDepositsLookup, Protocol,
};
use yog_persistence::PgPositionFirstDepositsRepository;

use super::analytic_liquidity::{dec, settled_hour, setup_inflated_token, setup_pool, value};
use super::helpers::{pk, setup_roles_and_connect_as};

/// An event's place in the chain: its transaction, its instant, its index in the transaction.
#[derive(Clone, Copy)]
struct Place<'a> {
    signature: &'a str,
    at: DateTime<Utc>,
    index: i32,
}

fn place(signature: &str, at: DateTime<Utc>, index: i32) -> Place<'_> {
    Place {
        signature,
        at,
        index,
    }
}

async fn open(pool: &PgPool, address: &str, position: &str, p: Place<'_>) {
    sqlx::query(
        "INSERT INTO meteora_damm_v2_create_position_events
           (pool_address, signature, owner, position, position_nft_mint, timestamp, slot,
            event_index)
         VALUES ($1, $2, 'owner', $3, 'nft', $4, 0, $5)",
    )
    .bind(address)
    .bind(p.signature)
    .bind(position)
    .bind(p.at)
    .bind(p.index)
    .execute(pool)
    .await
    .unwrap();
}

async fn deposit(pool: &PgPool, address: &str, position: &str, p: Place<'_>) {
    deposit_in_transaction(pool, address, position, p, None).await;
}

/// An add whose transaction has `transaction` as its index in the block, all in slot 0.
async fn deposit_in_transaction(
    pool: &PgPool,
    address: &str,
    position: &str,
    p: Place<'_>,
    transaction: Option<i64>,
) {
    sqlx::query(
        "INSERT INTO meteora_damm_v2_liquidity_events
           (pool_address, signature, liquidity_event_kind, amount_a, amount_b, liquidity_delta,
            reserve_a_after, reserve_b_after, position, owner, timestamp, slot, event_index,
            transaction_index)
         VALUES ($1, $2, 'add', 10000000, 100000000, 0, 0, 0, $3, 'owner', $4, 0, $5, $6)",
    )
    .bind(address)
    .bind(p.signature)
    .bind(position)
    .bind(p.at)
    .bind(p.index)
    .bind(transaction)
    .execute(pool)
    .await
    .unwrap();
}

async fn birth(pool: &PgPool, address: &str, p: Place<'_>) {
    sqlx::query(
        "INSERT INTO meteora_damm_v2_initialize_pool_events
           (pool_address, signature, token_a_mint, token_b_mint, creator, payer, alpha_vault,
            sqrt_min_price, sqrt_max_price, sqrt_price, liquidity,
            activation_type, activation_point, collect_fee_mode, pool_type,
            token_a_flag, token_b_flag, token_a_amount, token_b_amount,
            total_amount_a, total_amount_b, pool_fees_raw, timestamp, slot, event_index)
         VALUES ($1, $2, 'a', 'b', 'c', 'p', 'v', 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
                 '\\x00', $3, 0, $4)",
    )
    .bind(address)
    .bind(p.signature)
    .bind(p.at)
    .bind(p.index)
    .execute(pool)
    .await
    .unwrap();
}

async fn split_into(pool: &PgPool, address: &str, position: &str, p: Place<'_>) {
    sqlx::query(
        "INSERT INTO meteora_damm_v2_split_position_events (pool_address, signature, first_owner,
           second_owner, first_position, second_position, current_sqrt_price,
           split_permanent_locked_liquidity, split_unlocked_liquidity, split_vested_liquidity,
           split_fee_a, split_fee_b, split_reward_0, split_reward_1, first_unlocked_liquidity,
           first_permanent_locked_liquidity, first_vested_liquidity, first_fee_a, first_fee_b,
           first_reward_0, first_reward_1, second_unlocked_liquidity,
           second_permanent_locked_liquidity, second_vested_liquidity, second_fee_a,
           second_fee_b, second_reward_0, second_reward_1, num_unlocked_liquidity,
           num_permanent_locked_liquidity, num_fee_a, num_fee_b, num_reward_0, num_reward_1,
           num_inner_vesting_liquidity, timestamp, slot, event_index)
         VALUES ($1, $2, 'owner', 'owner', 'source', $3, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
                 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, $4, 0, $5)",
    )
    .bind(address)
    .bind(p.signature)
    .bind(position)
    .bind(p.at)
    .bind(p.index)
    .execute(pool)
    .await
    .unwrap();
}

/// The first deposits written for `position`: their transaction, instant and value.
async fn first_deposits(
    pool: &PgPool,
    position: &str,
) -> Vec<(String, DateTime<Utc>, Option<BigDecimal>)> {
    sqlx::query_as(
        "SELECT signature, timestamp, amount_usd FROM analytic_position_first_deposits
          WHERE position = $1",
    )
    .bind(position)
    .fetch_all(pool)
    .await
    .unwrap()
}

/// Mutation: the deposit dated at the opening, or its value taken elsewhere than its move; or the
/// ledger left without its first deposits — their coverage never starting.
#[sqlx::test]
async fn a_first_add_is_the_deposit_in_its_opening_transaction_or_a_later_one(pool: PgPool) {
    let tranche = settled_hour() + Duration::minutes(10);
    let pool_x = setup_inflated_token(&pool, tranche).await;
    let earlier = tranche - Duration::hours(2);
    open(&pool, &pool_x, "same", place("same-tx", tranche, 0)).await;
    deposit(&pool, &pool_x, "same", place("same-tx", tranche, 1)).await;
    open(&pool, &pool_x, "later", place("opening", earlier, 0)).await;
    deposit(&pool, &pool_x, "later", place("deposit", tranche, 0)).await;

    value(&pool, tranche, tranche).await;

    assert_eq!(
        first_deposits(&pool, "same").await,
        vec![("same-tx".to_owned(), tranche, Some(dec("10.1")))]
    );
    assert_eq!(
        first_deposits(&pool, "later").await,
        vec![("deposit".to_owned(), tranche, Some(dec("10.1")))]
    );
    let measured: bool =
        sqlx::query_scalar("SELECT first_deposits FROM analytic_tranches WHERE bucket = $1")
            .bind(tranche)
            .fetch_one(&pool)
            .await
            .unwrap();
    assert!(
        measured,
        "the tranche must say its first deposits were written"
    );
}

/// Mutation: the opening's transaction not checked for a pool's creation, or checked for any
/// pool's — a position opened beside another pool's birth left out.
#[sqlx::test]
async fn a_position_born_with_its_pool_has_no_first_deposit(pool: PgPool) {
    let tranche = settled_hour() + Duration::minutes(10);
    let pool_x = setup_inflated_token(&pool, tranche).await;
    let earlier = tranche - Duration::hours(2);
    birth(&pool, &pool_x, place("creation", earlier, 0)).await;
    open(&pool, &pool_x, "born", place("creation", earlier, 1)).await;
    deposit(&pool, &pool_x, "born", place("deposit", tranche, 0)).await;
    birth(
        &pool,
        &pk(40).to_string(),
        place("other-creation", earlier, 0),
    )
    .await;
    open(
        &pool,
        &pool_x,
        "beside",
        place("other-creation", earlier, 1),
    )
    .await;
    deposit(&pool, &pool_x, "beside", place("deposit-2", tranche, 0)).await;

    value(&pool, tranche, tranche).await;

    assert_eq!(first_deposits(&pool, "born").await, vec![]);
    assert_eq!(first_deposits(&pool, "beside").await.len(), 1);
}

/// Mutation: an earlier add looked for in the tranche only, or among the deposits written —
/// the add made before the measure started is in neither; or two adds of one transaction taken
/// against the order of their events.
#[sqlx::test]
async fn only_the_first_add_of_a_position_is_its_first_deposit(pool: PgPool) {
    let tranche = settled_hour() + Duration::minutes(10);
    let pool_x = setup_inflated_token(&pool, tranche).await;
    let earlier = tranche - Duration::hours(2);
    open(&pool, &pool_x, "twice", place("opening", earlier, 0)).await;
    deposit(&pool, &pool_x, "twice", place("one-tx", tranche, 0)).await;
    deposit(&pool, &pool_x, "twice", place("one-tx", tranche, 1)).await;
    open(&pool, &pool_x, "before", place("opening-2", earlier, 0)).await;
    deposit(&pool, &pool_x, "before", place("unmeasured", earlier, 1)).await;
    deposit(&pool, &pool_x, "before", place("again", tranche, 0)).await;

    value(&pool, tranche, tranche).await;

    let twice: Vec<i32> = sqlx::query_scalar(
        "SELECT event_index FROM analytic_position_first_deposits WHERE position = 'twice'",
    )
    .fetch_all(&pool)
    .await
    .unwrap();
    assert_eq!(twice, [0]);
    assert_eq!(first_deposits(&pool, "before").await, vec![]);
}

/// Mutation: the transaction's index in the block dropped from the chain order — the later
/// transaction of the slot taken; or two transactions of one slot without their order resolved on
/// the events' indexes inside them — a first deposit written that may not be one.
#[sqlx::test]
async fn two_adds_of_one_slot_take_the_earlier_transactions_or_none_when_unknown(pool: PgPool) {
    let tranche = settled_hour() + Duration::minutes(10);
    let pool_x = setup_inflated_token(&pool, tranche).await;
    let earlier = tranche - Duration::hours(2);
    open(&pool, &pool_x, "ordered", place("opening", earlier, 0)).await;
    let (first, second) = (place("z-first", tranche, 0), place("a-second", tranche, 0));
    deposit_in_transaction(&pool, &pool_x, "ordered", first, Some(3)).await;
    deposit_in_transaction(&pool, &pool_x, "ordered", second, Some(7)).await;
    open(&pool, &pool_x, "tied", place("opening-2", earlier, 0)).await;
    deposit(&pool, &pool_x, "tied", place("tie-b", tranche, 0)).await;
    deposit(&pool, &pool_x, "tied", place("tie-a", tranche, 0)).await;
    open(&pool, &pool_x, "unknown", place("opening-3", earlier, 0)).await;
    deposit(&pool, &pool_x, "unknown", place("ran-first", tranche, 4)).await;
    deposit(&pool, &pool_x, "unknown", place("ran-second", tranche, 1)).await;

    value(&pool, tranche, tranche).await;

    let ordered = first_deposits(&pool, "ordered").await;
    assert_eq!(ordered.len(), 1);
    assert_eq!(ordered[0].0, "z-first");
    assert_eq!(first_deposits(&pool, "tied").await, vec![]);
    assert_eq!(first_deposits(&pool, "unknown").await, vec![]);
}

/// Mutation: the splits into the position not checked.
#[sqlx::test]
async fn a_position_a_split_filled_before_its_first_add_has_no_first_deposit(pool: PgPool) {
    let tranche = settled_hour() + Duration::minutes(10);
    let pool_x = setup_inflated_token(&pool, tranche).await;
    let earlier = tranche - Duration::hours(2);
    open(&pool, &pool_x, "split", place("opening", earlier, 0)).await;
    split_into(&pool, &pool_x, "split", place("opening", earlier, 1)).await;
    deposit(&pool, &pool_x, "split", place("deposit", tranche, 0)).await;

    value(&pool, tranche, tranche).await;

    assert_eq!(first_deposits(&pool, "split").await, vec![]);
}

/// Mutation: the 30-day bound counted from the add — a tranche written late would take an add
/// whose earlier ones the liquidity's retention already dropped (`settled_hour` is 3 h back).
#[sqlx::test]
async fn a_position_opened_more_than_30_days_ago_or_never_seen_has_no_first_deposit(pool: PgPool) {
    let tranche = settled_hour() + Duration::minutes(10);
    let pool_x = setup_inflated_token(&pool, tranche).await;
    let old = tranche - Duration::days(30) + Duration::hours(1);
    open(&pool, &pool_x, "old", place("opening", old, 0)).await;
    deposit(&pool, &pool_x, "old", place("deposit", tranche, 0)).await;
    deposit(&pool, &pool_x, "unseen", place("deposit-2", tranche, 0)).await;

    value(&pool, tranche, tranche).await;

    assert_eq!(first_deposits(&pool, "old").await, vec![]);
    assert_eq!(first_deposits(&pool, "unseen").await, vec![]);
}

/// Mutation: a deposit whose move was not valued left out, or written at 0.
#[sqlx::test]
async fn a_first_deposit_not_valued_is_written_without_a_value(pool: PgPool) {
    let tranche = settled_hour() + Duration::minutes(10);
    let unpriced = setup_pool(&pool, 3, &pk(20).to_string(), &pk(21).to_string()).await;
    open(&pool, &unpriced, "unpriced", place("same-tx", tranche, 0)).await;
    deposit(&pool, &unpriced, "unpriced", place("same-tx", tranche, 1)).await;

    value(&pool, tranche, tranche).await;

    assert_eq!(
        first_deposits(&pool, "unpriced").await,
        vec![("same-tx".to_owned(), tranche, None)]
    );
}

fn at(hours: i64) -> DateTime<Utc> {
    settled_hour() - Duration::hours(hours)
}

async fn insert_written(
    pool: &PgPool,
    (position, protocol): (&str, &str),
    amount: Option<&str>,
    at: DateTime<Utc>,
) {
    sqlx::query(
        "INSERT INTO analytic_position_first_deposits (position, signature, event_index,
           timestamp, bucket, pool_address, protocol, amount_usd)
         VALUES ($1, $1, 0, $2, $2, 'pool', $3, $4::NUMERIC)",
    )
    .bind(position)
    .bind(at)
    .bind(protocol)
    .bind(amount)
    .execute(pool)
    .await
    .unwrap();
}

fn day() -> FrozenPeriod {
    FrozenPeriod {
        from: at(24),
        as_of: at(0),
        covered_since: at(24),
    }
}

/// Mutation: either bound of the period dropped, the protocol not filtered, an unvalued deposit
/// counted as valued or as 0 in the mean or the median — each read off the totals below; the
/// mean served at its average's scale, `5.0000000000000000` on the wire; or a bucket's protocol
/// not the one read.
#[sqlx::test]
async fn the_totals_count_the_deposits_and_average_the_valued_ones(pool: PgPool) {
    let damm = "meteora_damm_v2";
    insert_written(&pool, ("a", damm), Some("1"), at(3)).await;
    insert_written(&pool, ("b", damm), Some("2"), at(3)).await;
    insert_written(&pool, ("c", damm), Some("12"), at(2)).await;
    insert_written(&pool, ("d", damm), None, at(2)).await;
    insert_written(&pool, ("before", damm), Some("100"), at(30)).await;
    insert_written(&pool, ("at-end", damm), Some("100"), at(0)).await;
    insert_written(&pool, ("dlmm", "meteora_dlmm"), Some("100"), at(2)).await;
    let repository =
        PgPositionFirstDepositsRepository::new(setup_roles_and_connect_as(&pool, "yog_api").await);

    let totals = repository
        .find_totals(&day(), Protocol::MeteoraDammV2)
        .await
        .unwrap();
    let hours = repository
        .list_hourly(&day(), Protocol::MeteoraDammV2)
        .await
        .unwrap();

    let wire = |mean: Option<Decimal>| mean.map(|m| m.to_string());
    assert_eq!(wire(totals.mean_usd), Some("5".to_owned()));
    assert_eq!(hours[21].from, at(3));
    assert!(hours.iter().all(|h| h.protocol == Protocol::MeteoraDammV2));
    assert_eq!(wire(hours[21].value.mean_usd), Some("1.5".to_owned()));
    assert_eq!(
        totals,
        PositionFirstDeposits {
            deposits: 4,
            deposits_valued: 3,
            mean_usd: Some(Decimal::from(5)),
            median_usd: Some(Decimal::from(2)),
        }
    );
}

/// Mutation: the mean or the median of no valued deposit read as 0 — a value we do not have.
#[sqlx::test]
async fn without_a_valued_deposit_the_mean_and_median_are_unknown(pool: PgPool) {
    insert_written(&pool, ("a", "meteora_damm_v2"), None, at(2)).await;
    let repository =
        PgPositionFirstDepositsRepository::new(setup_roles_and_connect_as(&pool, "yog_api").await);

    let totals = repository
        .find_totals(&day(), Protocol::MeteoraDammV2)
        .await
        .unwrap();
    let hours = repository
        .list_hourly(&day(), Protocol::MeteoraDammV2)
        .await
        .unwrap();

    let unknown = |deposits| PositionFirstDeposits {
        deposits,
        deposits_valued: 0,
        mean_usd: None,
        median_usd: None,
    };
    assert_eq!(totals, unknown(1));
    assert_eq!(hours.len(), 24);
    assert_eq!(hours[22].value, unknown(1));
    assert_eq!(hours[0].value, unknown(0));
}

/// Mutation: the coverage read from the deposits themselves, or from every tranche — a tranche
/// without a deposit not observed, or one before they were written counted as measured.
#[sqlx::test]
async fn the_first_deposits_are_measured_from_the_first_tranche_that_wrote_them(pool: PgPool) {
    for (bucket, written) in [(at(5), false), (at(4), true), (at(3), true)] {
        sqlx::query(
            "INSERT INTO analytic_tranches (bucket, written_at, first_deposits) VALUES ($1, $1, $2)",
        )
        .bind(bucket)
        .bind(written)
        .execute(&pool)
        .await
        .unwrap();
    }
    let repository =
        PgPositionFirstDepositsRepository::new(setup_roles_and_connect_as(&pool, "yog_api").await);

    let damm = repository
        .find_measured_since(Protocol::MeteoraDammV2)
        .await
        .unwrap();
    let dlmm = repository
        .find_measured_since(Protocol::MeteoraDlmm)
        .await
        .unwrap();

    assert_eq!(damm, Some(at(4)));
    assert_eq!(dlmm, None);
}
