//! HTTP layer powered by axum: `build_router` mounts the routes. ⚠️ The probes (`/healthz`,
//! `/readyz`) bypass the tracing and request-id layers: load-balancer polling would flood the logs.

#[cfg(test)]
#[path = "http/tests/contract.rs"]
mod contract;
mod cursor;
mod dto;
mod error;
#[cfg(test)]
#[path = "http/tests/event_lists_tests.rs"]
mod event_lists_tests;
mod handlers;
#[cfg(test)]
#[path = "http/tests/measures_tests.rs"]
mod measures_tests;
mod middleware;
#[cfg(test)]
#[path = "http/tests/mounted_routes_tests.rs"]
mod mounted_routes_tests;
#[cfg(test)]
#[path = "http/tests/path_entities_tests.rs"]
mod path_entities_tests;
mod state;

pub(crate) use state::AppState;

/// The SSE response and a topic's stream, mounted by the shutdown tests without the state they
/// are normally read from.
#[cfg(test)]
pub(crate) use handlers::live::{live_sse, signals_topic};

/// The bounds the bootstrap applies outside the router: the statement limit
/// on the database connection, the cap on open live connections, and the cap on
/// connections.
pub(crate) use middleware::capacity::{
    CappedListener, IDLE_TIMEOUT, MAX_CONNECTIONS, SSE_MAX_STREAMS, STATEMENT_TIMEOUT,
    WORK_SLOT_WAIT, WORK_SLOTS,
};

use std::net::SocketAddr;

use axum::{
    Router,
    http::HeaderValue,
    middleware::{from_fn, from_fn_with_state, map_response},
    routing::get,
};
use tower_http::{
    request_id::{PropagateRequestIdLayer, SetRequestIdLayer},
    trace::TraceLayer,
};
use tracing::info;
use utoipa_axum::{router::OpenApiRouter, routes};

use crate::application::{KeyRing, TicketRegistry, WorkSlots};
use crate::http::error::ApiError;

use crate::http::middleware::capacity::{REQUEST_TIMEOUT, request_deadline, work_slot_limit};
use crate::http::middleware::tracing::{
    GenerateRequestId, REQUEST_ID_HEADER, make_request_span, on_failure, on_request, on_response,
};

/// The probes (`/healthz`, `/readyz`, untraced, their own JSON) merged with [`api_routes`],
/// traced, request-id'd, bounded by [`REQUEST_TIMEOUT`] and answering every error as Problem
/// Details; both get the security and CORS headers. The bounds are in [`middleware::capacity`].
pub(crate) fn build_router(state: AppState, cors_allowed_origins: Vec<HeaderValue>) -> Router {
    let probes = Router::new()
        .route("/healthz", get(handlers::health::healthz))
        .route("/readyz", get(handlers::health::readyz));

    let (api, _contract) = api_routes(
        state.work_slots.clone(),
        state.key_ring.clone(),
        state.ticket_registry.clone(),
    )
    .split_for_parts();

    let app = api
        // Under the layers below: an unknown route is traced and request-id'd like any other.
        .fallback(no_such_route)
        // ⚠️ Innermost: `request_deadline` bounds its read of an error body.
        .layer(map_response(
            middleware::problem_details::answer_in_problem_details,
        ))
        // Inside TraceLayer, so the tracing span records its 503.
        .layer(from_fn_with_state(REQUEST_TIMEOUT, request_deadline))
        .layer(PropagateRequestIdLayer::new(
            axum::http::HeaderName::from_static(REQUEST_ID_HEADER),
        ))
        .layer(
            TraceLayer::new_for_http()
                .make_span_with(make_request_span)
                .on_request(on_request)
                .on_response(on_response)
                .on_failure(on_failure),
        )
        // ⚠️ Outermost: the id must be on the request before TraceLayer reads it.
        .layer(SetRequestIdLayer::new(
            axum::http::HeaderName::from_static(REQUEST_ID_HEADER),
            GenerateRequestId,
        ));

    Router::new()
        .merge(probes)
        .merge(app)
        .with_state(state)
        // Security headers and CORS apply to everything, probes included.
        .layer(middleware::security_headers_layer())
        .layer(middleware::frame_options_layer())
        .layer(middleware::cors_layer(cors_allowed_origins))
}

async fn no_such_route() -> ApiError {
    ApiError::NotFound("no such route".to_string())
}

/// Every `/api` route, each mounted with its contract (`#[utoipa::path]`) and the credential it
/// takes: a key, none on the open routes, or a ticket for the live stream. The committed OpenAPI
/// document is read from this same list, so a route cannot be served without being declared.
fn api_routes(
    work_slots: WorkSlots,
    key_ring: KeyRing,
    ticket_registry: TicketRegistry,
) -> OpenApiRouter<AppState> {
    // ⚠️ `/api/protocols` is slow too, but stays out: its computation takes a slot
    // inside the cache, so its waiters hold none.
    let slotted = OpenApiRouter::new()
        .routes(routes!(handlers::signals::list_signals))
        .routes(routes!(handlers::signals::list_protocol_signals))
        .routes(routes!(handlers::signals::list_pool_signals))
        .route_layer(from_fn_with_state(work_slots, work_slot_limit));

    // ⚠️ Route layers run after routing: the probes and an unknown path never reach them.
    let live = OpenApiRouter::new()
        // The live stream is capped by its own slots, in the handler.
        .routes(routes!(handlers::live::live))
        .routes(routes!(handlers::live::protocol_live))
        .route_layer(from_fn_with_state(
            ticket_registry,
            middleware::ticket_authentication::authenticate_ticket,
        ));

    let tickets = OpenApiRouter::new().routes(routes!(handlers::auth::create_ticket));

    let open = OpenApiRouter::new()
        .routes(routes!(handlers::announcements::list_announcements))
        .routes(routes!(handlers::network::get_network))
        .routes(routes!(handlers::ingestion::get_ingestion))
        .routes(routes!(handlers::windows::get_windows));

    let closed = OpenApiRouter::new()
        .routes(routes!(
            handlers::rotation_runs::list::list_protocol_rotation_runs
        ))
        .routes(routes!(
            handlers::rotation_runs::list::list_pool_rotation_runs
        ))
        .routes(routes!(
            handlers::rotation_runs::totals::get_protocol_rotation_run_totals
        ))
        .routes(routes!(
            handlers::rotation_runs::series::get_protocol_rotation_runs_series
        ))
        .routes(routes!(handlers::tokens::get::get_token))
        .routes(routes!(handlers::tokens::list::list_tokens))
        .routes(routes!(handlers::tokens::prices::list_token_prices))
        .routes(routes!(handlers::protocols::list::list_protocols))
        .routes(routes!(handlers::protocols::get::get_protocol))
        .routes(routes!(handlers::pools::list::list_pools))
        .routes(routes!(handlers::pools::list::list_protocol_pools))
        .routes(routes!(handlers::pools::list::list_token_pools))
        .routes(routes!(handlers::pools::get::get_pool))
        .routes(routes!(
            handlers::liquidity_moves::list::list_protocol_liquidity_moves
        ))
        .routes(routes!(
            handlers::liquidity_turnover::get_liquidity_turnover_totals
        ))
        .routes(routes!(
            handlers::liquidity_turnover::get_protocol_liquidity_turnover_totals
        ))
        .routes(routes!(handlers::swaps::totals::get_swap_totals))
        .routes(routes!(handlers::swaps::totals::get_protocol_swap_totals))
        .routes(routes!(handlers::swaps::series::get_swaps_series))
        .routes(routes!(handlers::swaps::series::get_protocol_swaps_series))
        .routes(routes!(handlers::swaps::totals::get_pool_swap_totals))
        .routes(routes!(handlers::swaps::series::get_pool_swaps_series))
        .routes(routes!(handlers::swaps::by_token::list_swaps_by_token))
        .routes(routes!(handlers::swaps::list::list_swaps))
        .routes(routes!(handlers::swaps::list::list_protocol_swaps))
        .routes(routes!(handlers::swaps::list::list_pool_swaps))
        .routes(routes!(handlers::liquidity_changes::list_liquidity_changes))
        .routes(routes!(
            handlers::liquidity_changes::list_protocol_liquidity_changes
        ))
        .routes(routes!(
            handlers::liquidity_changes::list_pool_liquidity_changes
        ))
        .routes(routes!(handlers::reward_changes::list_reward_changes))
        .routes(routes!(
            handlers::reward_changes::list_protocol_reward_changes
        ))
        .routes(routes!(handlers::reward_changes::list_pool_reward_changes))
        .routes(routes!(handlers::pool_changes::list_pool_changes))
        .routes(routes!(handlers::pool_changes::list_protocol_pool_changes))
        .routes(routes!(handlers::pool_changes::list_pool_pool_changes))
        .routes(routes!(
            handlers::position_changes::list::list_position_changes
        ))
        .routes(routes!(
            handlers::position_changes::list::list_protocol_position_changes
        ))
        .routes(routes!(
            handlers::position_changes::list::list_pool_position_changes
        ))
        .routes(routes!(
            handlers::position_fee_claims::list::list_position_fee_claims
        ))
        .routes(routes!(
            handlers::position_fee_claims::list::list_protocol_position_fee_claims
        ))
        .routes(routes!(
            handlers::position_fee_claims::list::list_pool_position_fee_claims
        ))
        .routes(routes!(
            handlers::protocol_fee_claims::list_protocol_fee_claims
        ))
        .routes(routes!(
            handlers::protocol_fee_claims::list_protocol_protocol_fee_claims
        ))
        .routes(routes!(
            handlers::protocol_fee_claims::list_pool_protocol_fee_claims
        ))
        .routes(routes!(handlers::reward_claims::list::list_reward_claims))
        .routes(routes!(
            handlers::reward_claims::list::list_protocol_reward_claims
        ))
        .routes(routes!(
            handlers::reward_claims::list::list_pool_reward_claims
        ))
        .routes(routes!(handlers::pool_creations::list::list_pool_creations))
        .routes(routes!(
            handlers::pool_creations::list::list_protocol_pool_creations
        ))
        .routes(routes!(
            handlers::pool_creations::totals::get_pool_creation_totals
        ))
        .routes(routes!(
            handlers::pool_creations::totals::get_protocol_pool_creation_totals
        ))
        .routes(routes!(
            handlers::pool_creations::series::get_pool_creations_series
        ))
        .routes(routes!(
            handlers::pool_creations::series::get_protocol_pool_creations_series
        ))
        .routes(routes!(
            handlers::pool_creations::by_creator::list_protocol_pool_creations_by_creator
        ))
        .routes(routes!(
            handlers::liquidity_moves::totals::get_protocol_liquidity_move_totals
        ))
        .routes(routes!(
            handlers::position_fee_claims::totals::get_protocol_position_fee_claim_totals
        ))
        .routes(routes!(
            handlers::reward_claims::totals::get_protocol_reward_claim_totals
        ))
        .routes(routes!(
            handlers::position_fee_claims::series::get_protocol_position_fee_claim_series
        ))
        .routes(routes!(
            handlers::reward_claims::series::get_protocol_reward_claim_series
        ))
        .routes(routes!(
            handlers::position_changes::totals::get_protocol_position_change_totals
        ))
        .routes(routes!(
            handlers::position_changes::series::get_protocol_position_change_series
        ))
        .routes(routes!(
            handlers::position_first_deposits::totals::get_protocol_position_first_deposit_totals
        ))
        .routes(routes!(
            handlers::position_first_deposits::series::get_protocol_position_first_deposit_series
        ))
        .routes(routes!(
            handlers::liquidity_moves::series::get_protocol_liquidity_moves_series
        ))
        .routes(routes!(
            handlers::liquidity_moves::list::list_pool_liquidity_moves
        ))
        .routes(routes!(handlers::tvl::reading::get_tvl))
        .routes(routes!(handlers::tvl::reading::get_protocol_tvl_reading))
        .routes(routes!(handlers::tvl::series::get_tvl_series))
        .routes(routes!(handlers::tvl::series::get_protocol_tvl_series))
        .routes(routes!(handlers::tvl::totals::get_tvl_totals))
        .routes(routes!(handlers::tvl::totals::get_protocol_tvl_totals))
        .routes(routes!(handlers::tvl::by_token::list_protocol_tvl_by_token))
        .routes(routes!(
            handlers::vesting_unlocks::list_protocol_vesting_unlocks
        ))
        .routes(routes!(
            handlers::pool_discoveries::get_pool_discovery_totals
        ))
        .routes(routes!(
            handlers::pool_discoveries::get_protocol_pool_discovery_totals
        ))
        .merge(slotted)
        .merge(tickets)
        // Under `authenticate`, added below, which attaches the client this layer requires.
        .route_layer(from_fn(middleware::require_api_key::require_api_key));

    open.merge(closed)
        // ⚠️ A key is identified on every route merged above; the live stream, merged after, takes a ticket.
        .route_layer(from_fn_with_state(
            key_ring,
            middleware::authentication::authenticate,
        ))
        .merge(live)
}

/// Binds the listener before anything is spawned: a port in use is a startup error, not a
/// task that dies later.
pub(crate) async fn bind(bind_addr: SocketAddr) -> anyhow::Result<tokio::net::TcpListener> {
    let listener = tokio::net::TcpListener::bind(bind_addr)
        .await
        .map_err(|e| anyhow::anyhow!("failed to bind on {bind_addr}: {e}"))?;

    info!(addr = %bind_addr, "API server listening");
    Ok(listener)
}
