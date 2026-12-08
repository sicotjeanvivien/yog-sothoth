use chrono::{DateTime, Utc};
use solana_pubkey::Pubkey;

use crate::domain::{Protocol, Window};

/// One creator's pools born over a period, by the lock put on them at birth; the four counts
/// sum to `pools`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CreatorBirths {
    pub creator: Pubkey,
    pub pools: i64,
    pub none: i64,
    pub vesting: i64,
    pub permanent: i64,
    pub both: i64,
}

/// The key of the last creator of a page, and the ranking it was read from: its protocol,
/// window and end, fixed at the first page.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CreatorBirthsCursor {
    pub protocol: Protocol,
    pub window: Window,
    pub as_of: DateTime<Utc>,
    pub pools: i64,
    pub creator: Pubkey,
}
