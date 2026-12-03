use super::key_ring::key_ring;
use super::mock_announcement_repo::MockAnnouncementRepo;
use super::mock_claim_totals_repo::MockClaimTotalsRepo;
use super::mock_damm_v2_properties_repo::MockDammV2PropertiesRepo;
use super::mock_discovered_tvl_repo::MockDiscoveredTvlRepo;
use super::mock_event_freshness_repo::MockEventFreshnessRepo;
use super::mock_liquidity_change_event_repo::MockLiquidityChangeEventRepo;
use super::mock_liquidity_move_repo::MockLiquidityMoveRepo;
use super::mock_metadata_repo::MockMetadataRepo;
use super::mock_network_status_repo::MockNetworkStatusRepo;
use super::mock_pool_change_event_repo::MockPoolChangeEventRepo;
use super::mock_pool_creation_event_repo::MockPoolCreationEventRepo;
use super::mock_pool_creations_repo::MockPoolCreationsRepo;
use super::mock_position_change_counts_repo::MockPositionChangeCountsRepo;
use super::mock_position_change_event_repo::MockPositionChangeEventRepo;
use super::mock_position_fee_claim_event_repo::MockPositionFeeClaimEventRepo;
use super::mock_position_first_deposits_repo::MockPositionFirstDepositsRepo;
use super::mock_price_repo::MockPriceRepo;
use super::mock_protocol_activity_repo::frozen_hours_repo;
use super::mock_protocol_fee_claim_event_repo::MockProtocolFeeClaimEventRepo;
use super::mock_protocol_tvl_repo::MockProtocolTvlRepo;
use super::mock_reward_change_event_repo::MockRewardChangeEventRepo;
use super::mock_reward_claim_event_repo::MockRewardClaimEventRepo;
use super::mock_rotation_run_repo::MockRotationRunRepo;
use super::mock_signal_repo::MockSignalRepo;
use super::mock_swap_activity_repo::MockSwapActivityRepo;
use super::mock_swap_event_repo::MockSwapEventRepo;
use super::mock_token_activity_repo::MockTokenActivityRepo;
use super::no_reading::NoReading;
use super::pool_counts_repo::PoolCountsRepo;
use super::pool_pairs::no_pairs;
use super::pool_repo_once::PoolRepoOnce;
use crate::application::{
    AnnouncementService, ClaimTotalsService, DiscoveredTvlService, IngestionService,
    LiquidityChangeEventService, LiquidityMoveService, LiquidityTurnoverService, LiveChannels,
    NetworkService, PoolChangeEventService, PoolCreationEventService, PoolCreationsService,
    PoolService, PositionChangeCountsService, PositionChangeEventService,
    PositionFeeClaimEventService, PositionFirstDepositsService, ProtocolCatalogService,
    ProtocolFeeClaimEventService, ProtocolTvlService, RewardChangeEventService,
    RewardClaimEventService, RotationRunService, SignalService, SwapActivityService,
    SwapEventService, TicketRegistry, TokenService, TokenTvlService, VestingUnlockService,
    WindowsService, WorkSlots,
};
use crate::http::{AppState, build_router};
use axum::body::Body;
use axum::http::{HeaderMap, Method, Request, StatusCode, header};
use std::sync::Arc;
use std::time::Duration;
use tokio::sync::Semaphore;
use tokio_util::sync::CancellationToken;
use tower::ServiceExt;
use yog_core::domain::{ActiveKey, ApiClient, ApiKey};
use yog_persistence::{PgHealthChecker, PgPool};

/// A state for one request through the router: an empty signal feed, no known token, every
/// other read failing. ⚠️ Its mocks answer once; its database never answers, so `/readyz`
/// waits out its probe.
pub(crate) fn app_state() -> AppState {
    let work_slots = WorkSlots::new(1, Duration::from_secs(1));
    AppState {
        network_service: Arc::new(NetworkService::new(Arc::new(
            MockNetworkStatusRepo::failing(),
        ))),
        windows_service: Arc::new(WindowsService::new(frozen_hours_repo(None))),
        liquidity_turnover_service: Arc::new(LiquidityTurnoverService::new(
            frozen_hours_repo(None),
            Arc::new(MockSwapActivityRepo::default()),
            Arc::new(MockProtocolTvlRepo::default()),
        )),
        ingestion_service: Arc::new(IngestionService::new(Arc::new(
            MockEventFreshnessRepo::failing(),
        ))),
        signal_service: Arc::new(SignalService::new(
            Arc::new(MockSignalRepo::empty()),
            no_pairs(),
        )),
        live: LiveChannels::idle(),
        stream_slots: Arc::new(Semaphore::new(1)),
        protocol_catalog_service: Arc::new(ProtocolCatalogService::new(
            Arc::new(PoolCountsRepo::failing()),
            vec![],
            work_slots.clone(),
        )),
        swap_activity_service: Arc::new(SwapActivityService::new(
            frozen_hours_repo(None),
            Arc::new(MockSwapActivityRepo::default()),
            Arc::new(MockTokenActivityRepo::default()),
        )),
        pool_creations_service: Arc::new(PoolCreationsService::new(
            frozen_hours_repo(None),
            Arc::new(MockPoolCreationsRepo::default()),
        )),
        liquidity_move_service: Arc::new(LiquidityMoveService::new(
            frozen_hours_repo(None),
            Arc::new(MockLiquidityMoveRepo::default()),
        )),
        claim_totals_service: Arc::new(ClaimTotalsService::new(
            frozen_hours_repo(None),
            Arc::new(MockClaimTotalsRepo::default()),
        )),
        position_first_deposits_service: Arc::new(PositionFirstDepositsService::new(
            frozen_hours_repo(None),
            Arc::new(MockPositionFirstDepositsRepo::default()),
        )),
        position_change_counts_service: Arc::new(PositionChangeCountsService::new(
            frozen_hours_repo(None),
            Arc::new(MockPositionChangeCountsRepo::default()),
        )),
        rotation_run_service: Arc::new(RotationRunService::new(
            frozen_hours_repo(None),
            Arc::new(MockRotationRunRepo::default()),
        )),
        protocol_tvl_service: Arc::new(ProtocolTvlService::new(
            frozen_hours_repo(None),
            Arc::new(MockProtocolTvlRepo::default()),
        )),
        token_tvl_service: Arc::new(TokenTvlService::new(Arc::new(NoReading))),
        vesting_unlock_service: Arc::new(VestingUnlockService::new(Arc::new(NoReading))),
        discovered_tvl_service: Arc::new(DiscoveredTvlService::new(
            frozen_hours_repo(None),
            Arc::new(MockDiscoveredTvlRepo::default()),
        )),
        swap_event_service: Arc::new(SwapEventService::new(
            Arc::new(MockSwapEventRepo::default()),
        )),
        liquidity_change_event_service: Arc::new(LiquidityChangeEventService::new(
            Arc::new(MockLiquidityChangeEventRepo::default()),
            no_pairs(),
        )),
        pool_creation_event_service: Arc::new(PoolCreationEventService::new(
            Arc::new(MockPoolCreationEventRepo::default()),
            no_pairs(),
        )),
        position_change_event_service: Arc::new(PositionChangeEventService::new(
            Arc::new(MockPositionChangeEventRepo::default()),
            no_pairs(),
        )),
        reward_change_event_service: Arc::new(RewardChangeEventService::new(
            Arc::new(MockRewardChangeEventRepo::default()),
            no_pairs(),
        )),
        pool_change_event_service: Arc::new(PoolChangeEventService::new(
            Arc::new(MockPoolChangeEventRepo::default()),
            no_pairs(),
        )),
        position_fee_claim_event_service: Arc::new(PositionFeeClaimEventService::new(
            Arc::new(MockPositionFeeClaimEventRepo::default()),
            no_pairs(),
        )),
        protocol_fee_claim_event_service: Arc::new(ProtocolFeeClaimEventService::new(
            Arc::new(MockProtocolFeeClaimEventRepo::default()),
            no_pairs(),
        )),
        reward_claim_event_service: Arc::new(RewardClaimEventService::new(
            Arc::new(MockRewardClaimEventRepo::default()),
            no_pairs(),
        )),
        pool_service: Arc::new(PoolService::new(
            Arc::new(PoolRepoOnce::with_pools(vec![])),
            Arc::new(MockDammV2PropertiesRepo::default()),
        )),
        work_slots,
        token_service: Arc::new(TokenService::new(
            Arc::new(MockMetadataRepo::empty()),
            Arc::new(MockPriceRepo::empty()),
        )),
        announcement_service: Arc::new(AnnouncementService::new(Arc::new(MockAnnouncementRepo))),
        key_ring: key_ring(vec![ActiveKey {
            hash: test_key().hash(),
            client: ApiClient {
                id: 1,
                name: TEST_CLIENT.to_string(),
            },
        }]),
        ticket_registry: TicketRegistry::default(),
        health_checker: Arc::new(PgHealthChecker::new(
            PgPool::connect_lazy("postgres://unused@127.0.0.1:1/unused")
                .expect("a well-formed URL"),
        )),
        shutdown: CancellationToken::new(),
    }
}

/// The client of [`test_key`].
pub(crate) const TEST_CLIENT: &str = "test";

/// The key [`app_state`]'s ring holds, and [`call`] sends.
pub(crate) fn test_key() -> ApiKey {
    ApiKey::from_random([0xee; 4], [0xee; 32])
}

/// `method uri` through the whole router on [`app_state`], with [`test_key`]: the status, the
/// headers, and the `detail` of a Problem Details body (else the body as text).
pub(crate) async fn call(method: Method, uri: &str) -> (StatusCode, HeaderMap, String) {
    call_on(app_state(), method, uri).await
}

/// [`call`] on `state`; ⚠️ its ring must hold [`test_key`], as [`app_state`]'s does.
pub(crate) async fn call_on(
    state: AppState,
    method: Method,
    uri: &str,
) -> (StatusCode, HeaderMap, String) {
    let request = Request::builder()
        .method(method)
        .uri(uri)
        .header(
            header::AUTHORIZATION,
            format!("Bearer {}", test_key().expose()),
        )
        .body(Body::empty())
        .unwrap();
    send(state, request).await
}

/// [`call`] without any `Authorization`.
pub(crate) async fn call_anonymous(method: Method, uri: &str) -> (StatusCode, HeaderMap, String) {
    let request = Request::builder()
        .method(method)
        .uri(uri)
        .body(Body::empty())
        .unwrap();
    send(app_state(), request).await
}

async fn send(state: AppState, request: Request<Body>) -> (StatusCode, HeaderMap, String) {
    let response = build_router(state, vec![]).oneshot(request).await.unwrap();
    let (parts, body) = response.into_parts();
    let body = axum::body::to_bytes(body, usize::MAX).await.unwrap();
    let detail = serde_json::from_slice::<serde_json::Value>(&body)
        .ok()
        .and_then(|json| json["detail"].as_str().map(str::to_string))
        .unwrap_or_else(|| String::from_utf8_lossy(&body).into_owned());
    (parts.status, parts.headers, detail)
}

/// [`call`] with `GET`, its `Content-Type` read out — empty when there is none.
pub(crate) async fn get(uri: &str) -> (StatusCode, String, String) {
    let (status, headers, detail) = call(Method::GET, uri).await;
    let content_type = headers
        .get(header::CONTENT_TYPE)
        .and_then(|value| value.to_str().ok())
        .unwrap_or_default()
        .to_string();
    (status, content_type, detail)
}
