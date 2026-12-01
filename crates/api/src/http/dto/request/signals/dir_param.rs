use serde::Deserialize;
use utoipa::ToSchema;
use yog_core::PageDirection;

#[derive(Debug, Default, Deserialize, Clone, Copy, ToSchema)]
#[serde(rename_all = "lowercase")]
pub(super) enum DirParam {
    #[default]
    Next,
    Prev,
}

impl From<DirParam> for PageDirection {
    fn from(value: DirParam) -> Self {
        match value {
            DirParam::Next => PageDirection::Next,
            DirParam::Prev => PageDirection::Prev,
        }
    }
}
