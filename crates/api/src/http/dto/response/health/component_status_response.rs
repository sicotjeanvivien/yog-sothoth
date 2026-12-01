use serde::Serialize;

#[derive(Debug, Serialize)]
#[serde(rename_all = "lowercase")]
pub(crate) enum ReadinessComponentStatusResponse {
    Up,
    Down,
}
