use serde::Serialize;
use utoipa::ToSchema;
use yog_core::domain::{SwapActivity, Window};

use super::bucket_total::SwapBucketTotalResponse;
#[cfg(doc)]
use super::series::SwapSeriesResponse;
use crate::application::{Measured, PeriodBounds, SeriesInterval};
use crate::http::dto::response::coverage_unit::CoverageUnitResponse;
use crate::http::dto::response::interval::IntervalResponse;
use crate::http::dto::response::windows::{WindowPeriodResponse, WindowResponse};

/// [`SwapSeriesResponse`] of the protocols: `bucketTotals` sums each bucket's, a USD field over the
/// protocols that know it, the earliest first.
#[derive(Debug, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct ProtocolSwapSeriesResponse<T> {
    window: WindowResponse,
    interval: IntervalResponse,
    coverage_unit: CoverageUnitResponse,
    #[serde(flatten)]
    period: WindowPeriodResponse,
    bucket_totals: Vec<SwapBucketTotalResponse>,
    items: Vec<T>,
}

impl<T> ProtocolSwapSeriesResponse<T> {
    pub(crate) fn new<P: PeriodBounds>(
        window: Window,
        interval: SeriesInterval,
        measured: Measured<Vec<yog_core::domain::ProtocolBucket<SwapActivity>>, P>,
    ) -> Self
    where
        T: From<yog_core::domain::ProtocolBucket<SwapActivity>>,
    {
        Self {
            window: window.into(),
            interval: interval.into(),
            coverage_unit: window.into(),
            period: WindowPeriodResponse::of(window, measured.period),
            bucket_totals: SwapActivity::bucket_totals(&measured.items)
                .into_iter()
                .map(Into::into)
                .collect(),
            items: measured.items.into_iter().map(T::from).collect(),
        }
    }
}
