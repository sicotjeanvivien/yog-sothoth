-- 062_locked_liquidity_read_in_bulk.sql — yog_damm_v2_pool_locked_liquidity reads its tables whole and
-- joins them by hash: no nested loop, no merge join. The planner expects far fewer locked pools than it
-- finds, and would otherwise fetch each one by one from every table.

ALTER FUNCTION yog_damm_v2_pool_locked_liquidity(TIMESTAMPTZ)
    SET enable_nestloop = off
    SET enable_mergejoin = off;
