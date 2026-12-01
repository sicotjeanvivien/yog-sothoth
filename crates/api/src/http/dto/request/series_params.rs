mod interval_param;

use serde::Deserialize;
use utoipa::IntoParams;
use yog_core::domain::Window;

use super::measure_window_param::MeasureWindowParam;
use crate::application::SeriesInterval;
use crate::http::error::ApiError;

use interval_param::IntervalParam;

/// A series over `window` at `interval`, by default the window's own step: `5m` over `1h` only,
/// `6h` over `7d` only, `1h` or `1d` over the others.
#[derive(Debug, Deserialize, IntoParams)]
#[serde(deny_unknown_fields)]
pub(crate) struct SeriesParams {
    #[serde(default)]
    #[param(inline)]
    pub(crate) window: MeasureWindowParam,
    #[param(inline, nullable = false)]
    pub(crate) interval: Option<IntervalParam>,
}

impl SeriesParams {
    /// The window and its step, or 400 for a step that does not cut it.
    pub(crate) fn parse(self) -> Result<(Window, SeriesInterval), ApiError> {
        let window: Window = self.window.into();
        let interval = self
            .interval
            .map_or_else(|| SeriesInterval::of(window), SeriesInterval::from);
        if interval.fits(window) {
            Ok((window, interval))
        } else {
            Err(ApiError::BadRequest(
                "`interval=5m` cuts `window=1h` only, `interval=6h` cuts `window=7d` only, and \
                 `window=1h` is cut at `5m` only"
                    .to_string(),
            ))
        }
    }
}
