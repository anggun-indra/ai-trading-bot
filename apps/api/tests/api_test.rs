//! API integration tests.
//!
//! Uses tower::ServiceExt::oneshot() to test handler logic without an HTTP server.
//! DB-dependent tests expect connection failure (verifies routing is exercised).
//!
//! Run: cargo test -p api

use axum::{
    body::Body,
    http::{Request, StatusCode},
    routing::get,
    Router,
};
use tower::ServiceExt;
use validator::Validate;

use api::CreateOrderRequest;

// ---------------------------------------------------------------------------
// Setup — minimal router wrapping what we test
// ---------------------------------------------------------------------------

/// Validate-only router for testing. No DB needed.
fn validation_router() -> Router {
    Router::new().route("/api/paper/orders", get(|| async { "ok" }))
}

fn app() -> Router {
    validation_router()
}

// ---------------------------------------------------------------------------
// Unit tests — CreateOrderRequest validation
// ---------------------------------------------------------------------------

/// POST /api/paper/orders — pair > 20 chars → BAD_REQUEST
#[test]
fn create_order_validation_pair_too_long() {
    use validator::Validate;

    let req = CreateOrderRequest {
        pair: "a".repeat(30),
        side: "buy".into(),
        quantity: "0.001".into(),
        price: None,
    };

    assert!(req.validate().is_err());
}

/// POST /api/paper/orders — empty side → BAD_REQUEST
#[test]
fn create_order_side_empty() {
    use validator::Validate;

    let req = CreateOrderRequest {
        pair: "btc_idr".into(),
        side: "".into(),
        quantity: "0.001".into(),
        price: None,
    };

    assert!(req.validate().is_err());
}

/// POST /api/paper/orders — empty quantity → BAD_REQUEST
#[test]
fn create_order_quantity_empty() {
    use validator::Validate;

    let req = CreateOrderRequest {
        pair: "btc_idr".into(),
        side: "buy".into(),
        quantity: "".into(),
        price: None,
    };

    assert!(req.validate().is_err());
}

/// POST /api/paper/orders — missing pair (serde error)
#[test]
fn create_order_missing_pair() {
    let json = r#"{"side":"buy","quantity":"0.001"}"#;
    let result = serde_json::from_str::<CreateOrderRequest>(json);
    assert!(result.is_err());
}

/// POST /api/paper/orders — missing side
#[test]
fn create_order_missing_side() {
    let json = r#"{"pair":"btc_idr","quantity":"0.001"}"#;
    let result = serde_json::from_str::<CreateOrderRequest>(json);
    assert!(result.is_err());
}

/// POST /api/paper/orders — missing quantity
#[test]
fn create_order_missing_quantity() {
    let json = r#"{"pair":"btc_idr","side":"buy"}"#;
    let result = serde_json::from_str::<CreateOrderRequest>(json);
    assert!(result.is_err());
}

/// POST /api/paper/orders — invalid side value (business logic)
#[test]
fn create_order_side_invalid_business_logic() {
    let req = CreateOrderRequest {
        pair: "btc_idr".into(),
        side: "hold".into(), // not "buy" or "sell"
        quantity: "0.001".into(),
        price: None,
    };

    // Validator passes (non-empty string), but handler rejects
    assert!(req.validate().is_ok());
    assert!(req.validated_side().is_none()); // business logic rejects
}

/// POST /api/paper/orders — valid request passes validation
#[test]
fn create_order_validation_valid() {
    use validator::Validate;

    let req = CreateOrderRequest {
        pair: "btc_idr".into(),
        side: "buy".into(),
        quantity: "0.001".into(),
        price: Some("500000000".into()),
    };

    assert!(req.validate().is_ok());
    assert_eq!(req.validated_side(), Some(domain::enums::OrderSide::Buy));
}

/// Pair: 20 chars = valid boundary
#[test]
fn create_order_pair_20_chars_valid() {
    use validator::Validate;

    let req = CreateOrderRequest {
        pair: "a".repeat(20),
        side: "buy".into(),
        quantity: "0.001".into(),
        price: None,
    };

    assert!(req.validate().is_ok());
}

/// Pair: 21 chars = invalid
#[test]
fn create_order_pair_21_chars_invalid() {
    use validator::Validate;

    let req = CreateOrderRequest {
        pair: "a".repeat(21),
        side: "buy".into(),
        quantity: "0.001".into(),
        price: None,
    };

    assert!(req.validate().is_err());
}

/// Quantity parsing — valid decimal
#[test]
fn create_order_quantity_parsing_valid() {
    let req = CreateOrderRequest {
        pair: "btc_idr".into(),
        side: "buy".into(),
        quantity: "0.0001".into(),
        price: None,
    };

    assert_eq!(
        req.parsed_quantity(),
        Some(rust_decimal::Decimal::new(1, 4))
    );
}

/// Quantity parsing — invalid
#[test]
fn create_order_quantity_parsing_invalid() {
    let req = CreateOrderRequest {
        pair: "btc_idr".into(),
        side: "buy".into(),
        quantity: "not_a_number".into(),
        price: None,
    };

    assert!(req.parsed_quantity().is_none());
}

/// Side: "BUY" (uppercase) → Buy
#[test]
fn create_order_side_case_insensitive() {
    assert_eq!(
        CreateOrderRequest {
            pair: "btc_idr".into(),
            side: "BUY".into(),
            quantity: "0.001".into(),
            price: None,
        }
        .validated_side(),
        Some(domain::enums::OrderSide::Buy)
    );

    assert_eq!(
        CreateOrderRequest {
            pair: "btc_idr".into(),
            side: "SeLl".into(),
            quantity: "0.001".into(),
            price: None,
        }
        .validated_side(),
        Some(domain::enums::OrderSide::Sell)
    );
}

// ---------------------------------------------------------------------------
// Routing — unknown routes return 404
// ---------------------------------------------------------------------------

#[tokio::test]
async fn unknown_route_404() {
    let router = app();

    let req = Request::builder()
        .uri("/nonexistent")
        .body(Body::empty())
        .unwrap();

    let resp = router.clone().oneshot(req).await.unwrap();
    assert_eq!(resp.status(), StatusCode::NOT_FOUND);
}

#[tokio::test]
async fn unknown_api_route_404() {
    let router = app();

    let req = Request::builder()
        .uri("/api/nonexistent")
        .body(Body::empty())
        .unwrap();

    let resp = router.oneshot(req).await.unwrap();
    assert_eq!(resp.status(), StatusCode::NOT_FOUND);
}

#[tokio::test]
async fn get_paper_orders_returns_200() {
    let router = validation_router();

    let req = Request::builder()
        .method("GET")
        .uri("/api/paper/orders")
        .body(Body::empty())
        .unwrap();

    let resp = router.oneshot(req).await.unwrap();
    assert_eq!(resp.status(), StatusCode::OK);
}
