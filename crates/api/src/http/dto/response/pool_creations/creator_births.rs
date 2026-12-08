//! An item of `pool-creations/by-creator`: one creator's pools born over the window.

use serde::Serialize;
use utoipa::ToSchema;
use yog_core::domain::CreatorBirths;

use crate::http::dto::schema::Count;

#[derive(Debug, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct CreatorBirthsResponse {
    creator: String,
    #[schema(value_type = Count)]
    pools: i64,
    locks: CreatorBirthLocksResponse,
}

/// The creator's pools by the lock put on them at birth; the four sum to `pools`.
#[derive(Debug, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
struct CreatorBirthLocksResponse {
    #[schema(value_type = Count)]
    none: i64,
    #[schema(value_type = Count)]
    vesting: i64,
    #[schema(value_type = Count)]
    permanent: i64,
    #[schema(value_type = Count)]
    both: i64,
}

impl From<CreatorBirths> for CreatorBirthsResponse {
    fn from(c: CreatorBirths) -> Self {
        Self {
            creator: c.creator.to_string(),
            pools: c.pools,
            locks: CreatorBirthLocksResponse {
                none: c.none,
                vesting: c.vesting,
                permanent: c.permanent,
                both: c.both,
            },
        }
    }
}
