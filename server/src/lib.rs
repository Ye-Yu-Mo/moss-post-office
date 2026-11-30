pub mod api;
pub mod auth;
pub mod config;
pub mod db;
pub mod error;
pub mod rate_limit;

use std::sync::Arc;

use axum::{
    extract::DefaultBodyLimit,
    http::{header, Method},
    Router,
};
use tower_http::{
    cors::{Any, CorsLayer},
    trace::TraceLayer,
};

use crate::{db::Db, rate_limit::RateLimiter};

pub struct AppState {
    pub db: Db,
    pub limiter: RateLimiter,
    pub register_per_hour: u32,
    pub register_per_day: u32,
}

impl AppState {
    pub fn new(db: Db) -> Self {
        Self::with_limits(db, 30, 100)
    }

    /// Account-creation limits are tunable so a legitimate launch spike can
    /// raise them without rebuilding the service.
    pub fn with_limits(db: Db, register_per_hour: u32, register_per_day: u32) -> Self {
        Self {
            db,
            limiter: RateLimiter::new(),
            register_per_hour,
            register_per_day,
        }
    }
}

pub fn build_router(state: Arc<AppState>) -> Router {
    let cors = CorsLayer::new()
        .allow_origin(Any)
        .allow_methods([Method::GET, Method::POST, Method::PUT, Method::OPTIONS])
        .allow_headers([header::AUTHORIZATION, header::CONTENT_TYPE]);

    api::router()
        .layer(DefaultBodyLimit::max(1024 * 1024))
        .layer(cors)
        .layer(TraceLayer::new_for_http())
        .with_state(state)
}
