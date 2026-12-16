-- 061_unresolved_pools_indexed.sql — the pools yog-context still has to resolve, per protocol,
-- oldest first: the queues of both pool-account resolvers read `pools` alone through it.
-- ⚠️ Its predicate is the filter of their `unresolved_pools.sql`, word for word: a drift loses it.

-- ⚠️ The queues no longer see the satellite: a pool only it kept queued is flagged, or it leaves for good.
UPDATE pools p SET needs_refresh = true
WHERE NOT p.needs_refresh
  AND p.token_a_mint IS NOT NULL AND p.token_b_mint IS NOT NULL AND p.fee_bps IS NOT NULL
  AND (   (p.protocol = 'meteora_damm_v2' AND NOT EXISTS (
              SELECT 1 FROM meteora_damm_v2_pool_properties props
              WHERE props.pool_address = p.pool_address
                AND props.protocol_fee_percent IS NOT NULL
                AND props.referral_fee_percent IS NOT NULL
                AND props.has_dynamic_fee IS NOT NULL))
       OR (p.protocol = 'meteora_dlmm' AND NOT EXISTS (
              SELECT 1 FROM meteora_dlmm_pool_properties props
              WHERE props.pool_address = p.pool_address
                AND props.bin_step IS NOT NULL)));

CREATE INDEX pools_unresolved_by_protocol_first_seen
    ON pools (protocol, first_seen_at)
    WHERE needs_refresh OR token_a_mint IS NULL OR token_b_mint IS NULL OR fee_bps IS NULL;
