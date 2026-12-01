use serde::Deserialize;
use utoipa::ToSchema;
use yog_core::PagePosition;

#[derive(Debug, Deserialize, Clone, Copy, ToSchema)]
#[serde(rename_all = "lowercase")]
pub(super) enum PositionParam {
    First,
    Last,
}

impl From<PositionParam> for PagePosition {
    fn from(value: PositionParam) -> Self {
        match value {
            PositionParam::First => PagePosition::First,
            PositionParam::Last => PagePosition::Last,
        }
    }
}
