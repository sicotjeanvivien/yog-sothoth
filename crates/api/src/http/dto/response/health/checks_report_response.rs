use serde::Serialize;

use super::ReadinessComponentStatusResponse;

/// Per-component status. Each field is the verdict for one check.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct ReadinessChecksReportResponse {
    pub(crate) db: ReadinessComponentStatusResponse,
}
