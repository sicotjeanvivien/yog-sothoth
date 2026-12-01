use serde::Deserialize;
use utoipa::ToSchema;
use yog_core::domain::RotationRunOrder;

/// `volume`, the runs with the most volume first, or `at`, the latest start first.
#[derive(Debug, Default, Deserialize, Clone, Copy, ToSchema)]
#[serde(rename_all = "lowercase")]
pub(super) enum SortParam {
    #[default]
    Volume,
    At,
}

impl From<SortParam> for RotationRunOrder {
    fn from(value: SortParam) -> Self {
        match value {
            SortParam::Volume => RotationRunOrder::Volume,
            SortParam::At => RotationRunOrder::At,
        }
    }
}
