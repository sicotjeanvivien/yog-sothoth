-- ⚠️ After the tranche's moves: a deposit takes the value its move was just written with.
INSERT INTO analytic_position_first_deposits (
    position, signature, event_index, timestamp, bucket, pool_address, protocol, amount_usd
)
SELECT l.position, l.signature, l.event_index, l.timestamp, $1, l.pool_address, $2, m.amount_usd
  FROM meteora_damm_v2_liquidity_events l
  -- ⚠️ Opened within the liquidity's 30 days: only then is an earlier deposit still there to see.
  JOIN meteora_damm_v2_create_position_events c
    ON c.position = l.position
   AND c.timestamp <= l.timestamp AND c.timestamp >= l.timestamp - INTERVAL '30 days'
  JOIN analytic_liquidity_moves m
    ON m.signature = l.signature AND m.event_index = l.event_index AND m.timestamp = l.timestamp
   AND m.timestamp >= $1 AND m.timestamp < $1::TIMESTAMPTZ + $3::INTERVAL
 WHERE l.liquidity_event_kind = 'add'
   AND l.timestamp >= $1 AND l.timestamp < $1::TIMESTAMPTZ + $3::INTERVAL
   -- A position born with its pool received the pool's creation, not a deposit.
   AND NOT EXISTS (SELECT 1 FROM meteora_damm_v2_initialize_pool_events i
                    WHERE i.signature = c.signature AND i.timestamp = c.timestamp)
   AND NOT EXISTS (SELECT 1 FROM meteora_damm_v2_liquidity_events e
                    WHERE e.position = l.position AND e.liquidity_event_kind = 'add'
                      AND e.timestamp >= c.timestamp AND e.timestamp <= l.timestamp
                      AND (e.timestamp, e.slot, e.event_index) < (l.timestamp, l.slot, l.event_index))
   -- A position a split filled before any deposit holds moved liquidity, not a deposit.
   AND NOT EXISTS (SELECT 1 FROM meteora_damm_v2_split_position_events s
                    WHERE s.second_position = l.position
                      AND s.timestamp >= c.timestamp AND s.timestamp <= l.timestamp
                      AND (s.timestamp, s.slot, s.event_index) < (l.timestamp, l.slot, l.event_index))
