use serde::Deserialize;
use utoipa::ToSchema;
use yog_core::domain::AnnouncementStatus;

/// Where an announcement's window stands now: not begun, open, or ended.
#[derive(Debug, Deserialize, Clone, Copy, ToSchema)]
#[serde(rename_all = "snake_case")]
pub(super) enum StatusParam {
    Upcoming,
    Open,
    Closed,
}

impl From<StatusParam> for AnnouncementStatus {
    fn from(value: StatusParam) -> Self {
        match value {
            StatusParam::Upcoming => AnnouncementStatus::Upcoming,
            StatusParam::Open => AnnouncementStatus::Open,
            StatusParam::Closed => AnnouncementStatus::Closed,
        }
    }
}
