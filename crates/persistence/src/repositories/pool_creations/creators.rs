//! A protocol's creators ranked by the pools they created, one page at a time.

use chrono::{DateTime, Utc};
use yog_core::{
    Cursor, Page, RepositoryResult,
    domain::{CreatorBirths, CreatorBirthsCursor, Protocol, Window},
};

use super::PgPoolCreationsRepository;
use super::rows::CreatorBirthsRow;
use crate::repositories::helper::{PageBuilder, QueryMode, map_sqlx_error};

impl PgPoolCreationsRepository {
    /// The protocol's creators in `from..as_of`, the most pools first, ties by address, after
    /// `cursor`; read from the creations themselves when `from_events`.
    pub(super) async fn creators(
        &self,
        protocol: Protocol,
        from: DateTime<Utc>,
        as_of: DateTime<Utc>,
        cursor: Option<CreatorBirthsCursor>,
        limit: i64,
        from_events: bool,
    ) -> RepositoryResult<Vec<CreatorBirths>> {
        let rows = sqlx::query_as!(
            CreatorBirthsRow,
            r#"
            SELECT b.creator AS "creator!", COUNT(*) AS "pools!",
                   COUNT(*) FILTER (WHERE b.lock_kind = 'none') AS "none!",
                   COUNT(*) FILTER (WHERE b.lock_kind = 'vesting') AS "vesting!",
                   COUNT(*) FILTER (WHERE b.lock_kind = 'permanent') AS "permanent!",
                   COUNT(*) FILTER (WHERE b.lock_kind = 'both') AS "both!"
              FROM (
                  SELECT w.creator, w.lock_kind
                    FROM analytic_pool_births w
                   WHERE NOT $3 AND w.protocol = $4 AND w.timestamp >= $1 AND w.timestamp < $2
                  UNION ALL
                  -- ⚠️ The function reads the hours from `$1` through `$2`'s: `$2` bounds it.
                  SELECT e.creator, e.lock_kind
                    FROM meteora_damm_v2_pool_births($1, $2) e
                   WHERE $3 AND $4 = $8 AND e.timestamp < $2
              ) b
             GROUP BY b.creator
            HAVING $5::BIGINT IS NULL
                OR COUNT(*) < $5 OR (COUNT(*) = $5 AND b.creator > $6)
             ORDER BY COUNT(*) DESC, b.creator
             LIMIT $7
            "#,
            from,
            as_of,
            from_events,
            protocol.as_str(),
            cursor.map(|c| c.pools),
            cursor.map(|c| c.creator.to_string()),
            limit + 1,
            Protocol::MeteoraDammV2.as_str(),
        )
        .fetch_all(&self.pool)
        .await
        .map_err(map_sqlx_error)?;

        rows.into_iter().map(CreatorBirths::try_from).collect()
    }
}

/// The page of `creators` read over `window` ending at `as_of`, forward only.
pub(super) fn page_of(
    creators: Vec<CreatorBirths>,
    protocol: Protocol,
    window: Window,
    as_of: DateTime<Utc>,
    had_cursor: bool,
    limit: i64,
) -> Page<CreatorBirths> {
    let page = PageBuilder::new(creators, limit, QueryMode::Forward, had_cursor).finalize(
        |c: &CreatorBirths| {
            Cursor::CreatorBirths(Box::new(CreatorBirthsCursor {
                protocol,
                window,
                as_of,
                pools: c.pools,
                creator: c.creator,
            }))
        },
    );
    // ⚠️ Forward only: a previous cursor would be read forward from the first item.
    Page {
        prev_cursor: None,
        ..page
    }
}
