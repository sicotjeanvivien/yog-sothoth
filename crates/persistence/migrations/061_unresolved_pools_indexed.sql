-- 061_unresolved_pools_indexed.sql — the pools yog-context still has to resolve, per protocol,
-- oldest first: the queues of both pool-account resolvers read `pools` alone through it.
-- ⚠️ Its predicate is the filter of their `unresolved_pools.sql`, word for word: a drift loses it.

CREATE INDEX pools_unresolved_by_protocol_first_seen
    ON pools (protocol, first_seen_at)
    WHERE needs_refresh OR token_a_mint IS NULL OR token_b_mint IS NULL OR fee_bps IS NULL;
