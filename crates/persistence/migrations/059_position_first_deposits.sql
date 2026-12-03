-- 059_position_first_deposits.sql — the first deposit of each position opened in a pool that already
-- existed, written once by yog-analytic with the value its liquidity move took; the tranche ledger
-- says from when. No backfill: measured from the first tranche after this migration.

-- `amount_usd` is NULL exactly when the deposit's move could not be valued.
CREATE TABLE analytic_position_first_deposits (
    position     TEXT        NOT NULL,
    signature    TEXT        NOT NULL,
    event_index  INTEGER     NOT NULL,
    timestamp    TIMESTAMPTZ NOT NULL,
    bucket       TIMESTAMPTZ NOT NULL,
    pool_address TEXT        NOT NULL,
    protocol     TEXT        NOT NULL,
    amount_usd   NUMERIC,
    PRIMARY KEY (position, timestamp)
);

SELECT create_hypertable('analytic_position_first_deposits', 'timestamp',
                         chunk_time_interval => INTERVAL '7 days',
                         create_default_indexes => FALSE);
CREATE INDEX analytic_position_first_deposits_by_protocol
    ON analytic_position_first_deposits (protocol, timestamp DESC);
-- ⚠️ A day past the longest window: a chunk is dropped whole, by its end.
SELECT add_retention_policy('analytic_position_first_deposits', INTERVAL '31 days');

ALTER TABLE analytic_tranches ADD COLUMN first_deposits BOOLEAN NOT NULL DEFAULT false;

-- Written once: no UPDATE.
GRANT SELECT, INSERT ON analytic_position_first_deposits TO yog_analytic;
GRANT SELECT ON analytic_position_first_deposits TO yog_api;
