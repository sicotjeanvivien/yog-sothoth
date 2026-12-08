-- 060_pool_births.sql — each DAMM v2 pool born, written once by yog-analytic when its hour is
-- frozen: its creator and the locks its creation transaction put on its starting liquidity.
-- Filled here through the last hour frozen, from the later of the first one and 31 days ago.

-- `locked_share` is NULL exactly for `none`; `vesting_seconds` without a vesting, or for a pool
-- activated by slot, whose schedule has no instant.
CREATE TABLE analytic_pool_births (
    pool_address    TEXT        NOT NULL,
    protocol        TEXT        NOT NULL,
    timestamp       TIMESTAMPTZ NOT NULL,
    creator         TEXT        NOT NULL,
    lock_kind       TEXT        NOT NULL
        CHECK (lock_kind IN ('none', 'vesting', 'permanent', 'both')),
    locked_share    NUMERIC,
    vesting_seconds NUMERIC,
    PRIMARY KEY (pool_address, timestamp)
);

SELECT create_hypertable('analytic_pool_births', 'timestamp',
                         chunk_time_interval => INTERVAL '7 days',
                         create_default_indexes => FALSE);
CREATE INDEX analytic_pool_births_by_protocol ON analytic_pool_births (protocol, timestamp DESC);
-- ⚠️ A day past the longest window: a chunk is dropped whole, by its end.
SELECT add_retention_policy('analytic_pool_births', INTERVAL '31 days');

-- The pools born in the hours `first` through `last`, with the locks of their creation transaction:
-- their share of the liquidity it put in, removals aside; the vesting ending at its last release.
CREATE FUNCTION meteora_damm_v2_pool_births(first TIMESTAMPTZ, last TIMESTAMPTZ)
RETURNS TABLE (
    pool_address    TEXT,
    "timestamp"     TIMESTAMPTZ,
    creator         TEXT,
    lock_kind       TEXT,
    locked_share    NUMERIC,
    vesting_seconds NUMERIC
)
LANGUAGE sql STABLE
BEGIN ATOMIC
-- ⚠️ One row per pool: a creation ingested twice would fail every cycle on the key.
SELECT DISTINCT ON (i.pool_address) i.pool_address, i.timestamp, i.creator,
       CASE WHEN v.liquidity IS NOT NULL AND p.liquidity IS NOT NULL THEN 'both'
            WHEN v.liquidity IS NOT NULL THEN 'vesting'
            WHEN p.liquidity IS NOT NULL THEN 'permanent'
            ELSE 'none' END,
       CASE WHEN v.liquidity IS NOT NULL OR p.liquidity IS NOT NULL
            THEN (COALESCE(v.liquidity, 0) + COALESCE(p.liquidity, 0))
                 / NULLIF(i.liquidity + COALESCE(a.liquidity, 0), 0) END,
       CASE WHEN i.activation_type = 1 THEN v.last_release - extract(epoch FROM i.timestamp) END
  FROM meteora_damm_v2_initialize_pool_events i
  -- ⚠️ `l.timestamp = i.timestamp`: one transaction, one block time; it also reaches the index.
  LEFT JOIN LATERAL (
      SELECT SUM(l.cliff_unlock_liquidity + l.liquidity_per_period * l.number_of_period) AS liquidity,
             -- ⚠️ In NUMERIC: the chain's u64 frequency times its u16 count can overflow a BIGINT.
             MAX(l.cliff_point::NUMERIC + l.period_frequency::NUMERIC * l.number_of_period)
                 AS last_release
        FROM meteora_damm_v2_lock_position_events l
       WHERE l.pool_address = i.pool_address AND l.signature = i.signature
         AND l.timestamp = i.timestamp
  ) v ON true
  LEFT JOIN LATERAL (
      SELECT SUM(l.lock_liquidity_amount) AS liquidity
        FROM meteora_damm_v2_permanent_lock_position_events l
       WHERE l.pool_address = i.pool_address AND l.signature = i.signature
         AND l.timestamp = i.timestamp
  ) p ON true
  LEFT JOIN LATERAL (
      SELECT SUM(l.liquidity_delta) AS liquidity
        FROM meteora_damm_v2_liquidity_events l
       WHERE l.pool_address = i.pool_address AND l.signature = i.signature
         AND l.timestamp = i.timestamp AND l.liquidity_event_kind = 'add'
  ) a ON true
 WHERE i.timestamp >= first AND i.timestamp < last + INTERVAL '1 hour'
 ORDER BY i.pool_address, i.timestamp, i.event_index;
END;

INSERT INTO analytic_pool_births
    (pool_address, protocol, timestamp, creator, lock_kind, locked_share, vesting_seconds)
SELECT b.pool_address, 'meteora_damm_v2', b.timestamp, b.creator, b.lock_kind, b.locked_share,
       b.vesting_seconds
  FROM meteora_damm_v2_pool_births(
           GREATEST((SELECT MIN(bucket) FROM analytic_hours),
                    time_bucket('1 hour', now()) - INTERVAL '31 days'),
           (SELECT MAX(bucket) FROM analytic_hours WHERE frozen_at IS NOT NULL)) AS b;

-- Written once: no UPDATE.
GRANT SELECT, INSERT ON analytic_pool_births TO yog_analytic;
GRANT SELECT ON analytic_pool_births TO yog_api;
