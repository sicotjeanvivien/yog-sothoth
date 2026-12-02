use super::ts::ts;
use solana_pubkey::Pubkey;
use yog_core::domain::{Pool, Protocol};

pub(crate) fn make_pool(addr: Pubkey, token_a: Pubkey, token_b: Pubkey) -> Pool {
    Pool {
        pool_address: addr,
        protocol: Protocol::MeteoraDammV2,
        token_a_mint: Some(token_a),
        token_b_mint: Some(token_b),
        fee_bps: None,
        first_seen_at: ts(1_000),
        last_seen_at: ts(2_000),
    }
}
