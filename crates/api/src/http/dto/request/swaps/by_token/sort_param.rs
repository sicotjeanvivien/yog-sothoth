use serde::Deserialize;
use utoipa::ToSchema;

/// The only order: the tokens most traded first.
#[derive(Debug, Default, Deserialize, Clone, Copy, ToSchema)]
#[serde(rename_all = "lowercase")]
pub(super) enum SortParam {
    #[default]
    Volume,
}
