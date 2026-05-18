//! API unit tests.
//!
//! These tests cover validation logic and handler types.
//! No DB/Redis required — pure unit tests.

use api::CreateOrderRequest;

/// POST /api/paper/orders — invalid pair length (validator)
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

/// POST /api/paper/orders — valid request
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
}

/// POST /api/paper/orders — invalid side (business logic rejects)
#[test]
fn create_order_side_invalid() {
    let req = CreateOrderRequest {
        pair: "btc_idr".into(),
        side: "hold".into(),
        quantity: "0.001".into(),
        price: None,
    };

    // Validator only checks length, business logic handles enum values
    assert!(req.validated_side().is_none());
}

/// Quantity parsing
#[test]
fn create_order_quantity_parsing() {
    let req = CreateOrderRequest {
        pair: "btc_idr".into(),
        side: "buy".into(),
        quantity: "0.0001".into(),
        price: None,
    };

    let q = req.parsed_quantity();
    assert!(q.is_some());
    assert_eq!(q.unwrap(), rust_decimal::Decimal::new(1, 4));
}

/// Quantity parsing — invalid
#[test]
fn create_order_quantity_invalid() {
    let req = CreateOrderRequest {
        pair: "btc_idr".into(),
        side: "buy".into(),
        quantity: "not_a_number".into(),
        price: None,
    };

    assert!(req.parsed_quantity().is_none());
}

/// Price parsing — some
#[test]
fn create_order_price_parsing() {
    let req = CreateOrderRequest {
        pair: "btc_idr".into(),
        side: "buy".into(),
        quantity: "0.001".into(),
        price: Some("500000000".into()),
    };

    let p = req.parsed_price();
    assert!(p.is_some());
}

/// Price parsing — none
#[test]
fn create_order_price_none() {
    let req = CreateOrderRequest {
        pair: "btc_idr".into(),
        side: "buy".into(),
        quantity: "0.001".into(),
        price: None,
    };

    assert!(req.parsed_price().is_none());
}

/// Side: buy → Buy
#[test]
fn create_order_side_buy() {
    let req = CreateOrderRequest {
        pair: "btc_idr".into(),
        side: "BUY".into(),
        quantity: "0.001".into(),
        price: None,
    };

    assert_eq!(req.validated_side(), Some(domain::enums::OrderSide::Buy));
}

/// Side: sell → Sell
#[test]
fn create_order_side_sell() {
    let req = CreateOrderRequest {
        pair: "btc_idr".into(),
        side: "SeLl".into(),
        quantity: "0.001".into(),
        price: None,
    };

    assert_eq!(req.validated_side(), Some(domain::enums::OrderSide::Sell));
}

/// Pair boundary: 20 chars = valid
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

/// Pair boundary: 21 chars = invalid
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

/// Side empty = invalid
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