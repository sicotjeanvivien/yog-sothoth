SELECT p.pool_address
FROM pools p
WHERE p.protocol = $2
  -- ⚠️ The predicate of pools_unresolved_by_protocol_first_seen (061): a drift loses the index.
  AND (p.needs_refresh OR p.token_a_mint IS NULL OR p.token_b_mint IS NULL OR p.fee_bps IS NULL)
ORDER BY p.first_seen_at
LIMIT $1
