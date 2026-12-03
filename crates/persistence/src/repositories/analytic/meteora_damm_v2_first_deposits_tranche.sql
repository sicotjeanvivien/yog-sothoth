-- ⚠️ After the tranche's moves: a deposit takes the value its move was just written with.
INSERT INTO analytic_position_first_deposits (
    position, signature, event_index, timestamp, bucket, pool_address, protocol, amount_usd
)
-- ⚠️ One row per position: two adds of one slot can tie on the whole chain order.
SELECT DISTINCT ON (l.position)
       l.position, l.signature, l.event_index, l.timestamp, $1, l.pool_address, $2, m.amount_usd
  FROM meteora_damm_v2_liquidity_events l
  -- ⚠️ Opened within the last 30 days, which the liquidity keeps: only then is an earlier add still
  -- stored, even for a tranche written late. The `$1` bounds let the planner skip older chunks.
  JOIN meteora_damm_v2_create_position_events c
    ON c.position = l.position AND c.pool_address = l.pool_address
   AND c.timestamp <= l.timestamp AND c.timestamp >= now() - INTERVAL '30 days'
   AND c.timestamp >= $1::TIMESTAMPTZ - INTERVAL '30 days'
   AND c.timestamp < $1::TIMESTAMPTZ + $3::INTERVAL
  JOIN analytic_liquidity_moves m
    ON m.signature = l.signature AND m.event_index = l.event_index AND m.timestamp = l.timestamp
   AND m.timestamp >= $1 AND m.timestamp < $1::TIMESTAMPTZ + $3::INTERVAL
 WHERE l.liquidity_event_kind = 'add'
   AND l.timestamp >= $1 AND l.timestamp < $1::TIMESTAMPTZ + $3::INTERVAL
   -- A position born with its pool received the pool's creation, not a deposit.
   AND NOT EXISTS (SELECT 1 FROM meteora_damm_v2_initialize_pool_events i
                    WHERE i.signature = c.signature AND i.timestamp = c.timestamp
                      AND i.pool_address = c.pool_address
                      AND i.timestamp >= $1::TIMESTAMPTZ - INTERVAL '30 days')
   -- ⚠️ Two transactions of one slot whose order is unknown each count the other as earlier: the
   -- position is left out rather than given a first deposit that may not be.
   AND NOT EXISTS (SELECT 1 FROM meteora_damm_v2_liquidity_events e
                    WHERE e.position = l.position AND e.pool_address = l.pool_address
                      AND e.liquidity_event_kind = 'add'
                      AND e.timestamp >= $1::TIMESTAMPTZ - INTERVAL '30 days'
                      AND e.timestamp >= c.timestamp AND e.timestamp <= l.timestamp
                      AND (((e.timestamp, e.slot) < (l.timestamp, l.slot))
                           OR ((e.timestamp, e.slot) = (l.timestamp, l.slot)
                               AND CASE WHEN e.signature = l.signature
                                        THEN e.event_index < l.event_index
                                        ELSE e.transaction_index IS NULL OR l.transaction_index IS NULL
                                             OR e.transaction_index < l.transaction_index
                                   END)))
   -- A position a split filled before any deposit holds moved liquidity, not a deposit.
   AND NOT EXISTS (SELECT 1 FROM meteora_damm_v2_split_position_events s
                    WHERE s.second_position = l.position AND s.pool_address = l.pool_address
                      AND s.timestamp >= $1::TIMESTAMPTZ - INTERVAL '30 days'
                      AND s.timestamp >= c.timestamp AND s.timestamp <= l.timestamp
                      AND (((s.timestamp, s.slot) < (l.timestamp, l.slot))
                           OR ((s.timestamp, s.slot) = (l.timestamp, l.slot)
                               AND CASE WHEN s.signature = l.signature
                                        THEN s.event_index < l.event_index
                                        ELSE s.transaction_index IS NULL OR l.transaction_index IS NULL
                                             OR s.transaction_index < l.transaction_index
                                   END)))
 ORDER BY l.position, l.timestamp, l.slot, COALESCE(l.transaction_index, 0), l.event_index,
          l.signature
