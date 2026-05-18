//! Real Indodax API adapter.
//!
//! Implements the full `ExchangeClient` trait for Indodax.
//! Public endpoints: ticker, pairs
//! Private endpoints: balance, place_order, cancel_order, get_order_status
//!
//! WARNING: requires INDODAX_API_KEY and INDODAX_API_SECRET.
//! Use `sandbox = true` for all testing.
//!
//! # HMAC Signing
//! Indodax Trade API requires HMAC-SHA512 signed requests.
//! Each request includes: key, signature (HMAC-SHA512), and POST params signed.

use std::collections::BTreeMap;

use async_trait::async_trait;
use chrono::Utc;
use hmac::{Hmac, Mac};
use rust_decimal::Decimal;
use sha2::Sha512;
use uuid::Uuid;

use super::PlaceOrderRequest;
use crate::trait_::ExchangeClient;
use domain::error::{Error, Result};
use domain::types::*;

type HmacSha512 = Hmac<Sha512>;

/// HMAC-SHA512 signed request result.
struct SignedRequest {
    signature: String,
    post_body: String,
}

/// Indodax client — real exchange adapter.
///
/// # Safety
/// - Never call with real credentials without testing in sandbox mode first.
/// - API keys must NEVER be logged.
pub struct IndodaxClient {
    api_key: String,
    api_secret: String,
    public_base: String,
    trade_base: String,
    sandbox: bool,
    http_client: reqwest::Client,
}

impl IndodaxClient {
    pub fn new(api_key: String, api_secret: String, sandbox: bool) -> Self {
        Self {
            api_key: api_key.clone(),
            api_secret,
            public_base: if sandbox {
                "https://test.indodax.com/api".to_string()
            } else {
                "https://indodax.com/api".to_string()
            },
            trade_base: if sandbox {
                "https://test.indodax.com/t-api".to_string()
            } else {
                "https://indodax.com/t-api".to_string()
            },
            sandbox,
            http_client: reqwest::Client::builder()
                .timeout(std::time::Duration::from_secs(10))
                .build()
                .expect("failed to create HTTP client"),
        }
    }

    pub fn is_sandbox(&self) -> bool {
        self.sandbox
    }

    /// Sign a POST request body with HMAC-SHA512.
    ///
    /// Indodax signature = HMAC-SHA512(api_secret, "key=val&key2=val2...")
    fn sign(&self, post_body: &str) -> String {
        let mut mac = HmacSha512::new_from_slice(self.api_secret.as_bytes())
            .expect("HMAC can take key of any size");
        mac.update(post_body.as_bytes());
        let result = mac.finalize();
        hex::encode(result.into_bytes())
    }

    /// Build signed POST body and signature for Indodax trade API.
    fn build_signed_request(&self, params: BTreeMap<&str, String>) -> SignedRequest {
        // Build POST string: "key=value&key2=value2"
        let post_body: String = params
            .iter()
            .map(|(k, v)| format!("{}={}", k, urlencoding(v)))
            .collect::<Vec<_>>()
            .join("&");

        let signature = self.sign(&post_body);

        SignedRequest {
            signature,
            post_body,
        }
    }

    /// Execute a signed POST request to Indodax trade API.
    async fn signed_post(
        &self,
        endpoint: &str,
        params: BTreeMap<&str, String>,
    ) -> Result<serde_json::Value> {
        let SignedRequest {
            signature,
            post_body,
        } = self.build_signed_request(params);

        tracing::debug!(endpoint = %endpoint, "sending signed request to Indodax");

        let resp = self
            .http_client
            .post(format!("{}{}", self.trade_base, endpoint))
            .header("Key", &self.api_key)
            .header("Sign", &signature)
            .header("Content-Type", "application/x-www-form-urlencoded")
            .body(post_body)
            .send()
            .await
            .map_err(|e| Error::Exchange(format!("Indodax request failed: {}", e)))?;

        let status = resp.status();
        let body: serde_json::Value = resp
            .json()
            .await
            .map_err(|e| Error::Exchange(format!("invalid Indodax response JSON: {}", e)))?;

        // Check for API error codes
        if let Some(code) = body.get("error").and_then(|e| e.as_str()) {
            return Err(Error::Exchange(format!("Indodax API error: {}", code)));
        }

        tracing::debug!(status = %status, "Indodax response received");
        Ok(body)
    }
}

/// URL-encode a string for POST body (replacing spaces with +).
fn urlencoding(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for c in s.chars() {
        match c {
            'a'..='z' | 'A'..='Z' | '0'..='9' | '-' | '_' | '.' | '~' => out.push(c),
            ' ' => out.push('+'),
            _ => {
                for byte in c.to_string().as_bytes() {
                    use std::fmt::Write;
                    write!(out, "%{:02X}", byte).unwrap();
                }
            }
        }
    }
    out
}

#[async_trait]
impl ExchangeClient for IndodaxClient {
    async fn get_ticker(&self, pair: &str) -> Result<Ticker> {
        let url = format!("{}/{}/ticker", self.public_base, pair);
        let resp = self
            .http_client
            .get(&url)
            .send()
            .await
            .map_err(|e| Error::Exchange(format!("failed to fetch ticker: {}", e)))?;

        let body: serde_json::Value = resp
            .json()
            .await
            .map_err(|e| Error::Exchange(format!("invalid ticker JSON: {}", e)))?;

        // Indodax returns { "ticker": { "last": "12345", "buy": "12344", ... } }
        if body.get("error").is_some() {
            return Err(Error::Exchange(format!("Indodax ticker error: {}", body)));
        }

        let ticker = &body["ticker"];
        let last: Decimal = ticker["last"]
            .as_str()
            .ok_or_else(|| Error::Exchange("missing last price".into()))?
            .parse::<Decimal>()
            .map_err(|e| Error::Exchange(e.to_string()))?;

        Ok(Ticker {
            pair: pair.to_string(),
            last,
            bid: ticker["buy"]
                .as_str()
                .unwrap_or("0")
                .parse()
                .unwrap_or(last),
            ask: ticker["sell"]
                .as_str()
                .unwrap_or("0")
                .parse()
                .unwrap_or(last),
            high: ticker["high"]
                .as_str()
                .unwrap_or("0")
                .parse()
                .unwrap_or(last),
            low: ticker["low"]
                .as_str()
                .unwrap_or("0")
                .parse()
                .unwrap_or(last),
            volume: ticker["vol_idr"]
                .as_str()
                .unwrap_or("0")
                .parse()
                .unwrap_or(Decimal::ZERO),
            timestamp: Utc::now(),
        })
    }

    async fn get_order_book(&self, _pair: &str) -> Result<OrderBook> {
        Err(Error::Exchange(
            "Indodax order book not yet implemented — use mock client".into(),
        ))
    }

    async fn get_trades(&self, _pair: &str) -> Result<Vec<MarketTrade>> {
        Err(Error::Exchange(
            "Indodax trades not yet implemented — use mock client".into(),
        ))
    }

    /// Get account balances via `getInfo` endpoint.
    async fn get_balance(&self) -> Result<BalanceSnapshot> {
        let mut params = BTreeMap::new();
        params.insert("timestamp", Utc::now().timestamp().to_string());
        params.insert("recv_window", "10000".to_string());

        let resp = self.signed_post("/getInfo", params).await?;

        // Response: { "success": 1, "return": { "balances": { "idr": "...", "btc": "..." } } }
        let returns = &resp["return"];
        let balances_raw = &returns["balance"];

        let mut balances = Vec::new();
        for (asset, amount) in balances_raw.as_object().unwrap_or(&serde_json::Map::new()) {
            let free: Decimal = amount
                .as_str()
                .unwrap_or("0")
                .parse()
                .unwrap_or(Decimal::ZERO);
            if free > Decimal::ZERO {
                balances.push(AssetBalance {
                    asset: asset.to_uppercase(),
                    free,
                    locked: Decimal::ZERO,
                    total: free,
                });
            }
        }

        Ok(BalanceSnapshot {
            balances,
            timestamp: Utc::now(),
        })
    }

    /// Place a limit or market order via `trade` endpoint.
    async fn place_order(&self, request: PlaceOrderRequest) -> Result<Order> {
        let side_str = match request.side {
            domain::enums::OrderSide::Buy => "buy",
            domain::enums::OrderSide::Sell => "sell",
        };

        let pair_str = request.pair.replace("_", "/"); // Indodax uses BTC/IDR format

        let mut params = BTreeMap::new();
        params.insert("pair", pair_str);
        params.insert("type", side_str.to_string());
        params.insert(
            "price",
            request.price.map(|p| p.to_string()).unwrap_or_default(),
        );
        params.insert("quantity", request.quantity.to_string());
        params.insert("timestamp", Utc::now().timestamp().to_string());
        params.insert("recv_window", "10000".to_string());

        let resp = self.signed_post("/trade", params).await?;

        // Response: { "success": 1, "return": { "order_id": "123", "pair": "..." } }
        let returns = &resp["return"];
        let exchange_order_id = returns["order_id"]
            .as_str()
            .ok_or_else(|| Error::Exchange("missing order_id from Indodax".into()))?
            .to_string();

        let pair_out = request.pair.clone();
        let order = Order {
            id: Uuid::new_v4(),
            pair: pair_out,
            side: request.side,
            order_type: request.order_type,
            price: request.price,
            quantity: request.quantity,
            filled_quantity: Decimal::ZERO,
            status: domain::enums::OrderStatus::Submitted,
            signal_id: request.signal_id,
            execution_mode: request.execution_mode,
            exchange_order_id: Some(exchange_order_id),
            reject_reason: None,
            created_at: Utc::now(),
            updated_at: Utc::now(),
            filled_at: None,
        };

        tracing::info!(exchange_order_id = %order.exchange_order_id.as_ref().unwrap(), pair = %order.pair, "Indodax order submitted");
        Ok(order)
    }

    /// Cancel an open order via `cancelOrder` endpoint.
    async fn cancel_order(&self, order_id: &str) -> Result<Order> {
        let mut params = BTreeMap::new();
        params.insert("order_id", order_id.to_string());
        params.insert("timestamp", Utc::now().timestamp().to_string());
        params.insert("recv_window", "10000".to_string());

        let _resp = self.signed_post("/cancelOrder", params).await?;

        Ok(Order {
            id: Uuid::new_v4(),
            pair: "unknown".to_string(),
            side: domain::enums::OrderSide::Buy,
            order_type: domain::enums::OrderType::Limit,
            price: None,
            quantity: Decimal::ZERO,
            filled_quantity: Decimal::ZERO,
            status: domain::enums::OrderStatus::Cancelled,
            signal_id: None,
            execution_mode: domain::enums::ExecutionMode::Live,
            exchange_order_id: Some(order_id.to_string()),
            reject_reason: None,
            created_at: Utc::now(),
            updated_at: Utc::now(),
            filled_at: None,
        })
    }

    /// Get order status via `orderHistory` endpoint.
    async fn get_order_status(&self, order_id: &str) -> Result<Order> {
        let mut params = BTreeMap::new();
        params.insert("order_id", order_id.to_string());
        params.insert("timestamp", Utc::now().timestamp().to_string());
        params.insert("recv_window", "10000".to_string());

        let resp = self.signed_post("/getOrderHistory", params).await?;

        // Parse order from history
        let returns = &resp["return"];
        let order_data = returns
            .get(order_id)
            .or_else(|| returns.get("orders").and_then(|a| a.as_array()?.first()));

        let pair = order_data
            .and_then(|o| o.get("pair"))
            .and_then(|p| p.as_str())
            .unwrap_or("btc_idr")
            .replace("/", "_");

        let status = order_data
            .and_then(|o| o.get("status"))
            .and_then(|s| s.as_str())
            .unwrap_or("open");

        let order_status = match status {
            "filled" => domain::enums::OrderStatus::Filled,
            "cancelled" | "cancel" => domain::enums::OrderStatus::Cancelled,
            "rejected" => domain::enums::OrderStatus::Rejected,
            _ => domain::enums::OrderStatus::Submitted,
        };

        Ok(Order {
            id: Uuid::new_v4(),
            pair,
            side: domain::enums::OrderSide::Buy,
            order_type: domain::enums::OrderType::Limit,
            price: order_data
                .and_then(|o: &serde_json::Value| o.as_object()?.get("price"))
                .and_then(|p: &serde_json::Value| p.as_str())
                .and_then(|s| s.parse::<Decimal>().ok()),
            quantity: order_data
                .and_then(|o: &serde_json::Value| o.as_object()?.get("quantity"))
                .and_then(|q: &serde_json::Value| q.as_str())
                .and_then(|s| s.parse::<Decimal>().ok())
                .unwrap_or(Decimal::ZERO),
            filled_quantity: order_data
                .and_then(|o: &serde_json::Value| o.as_object()?.get("filled_qty"))
                .and_then(|q: &serde_json::Value| q.as_str())
                .and_then(|s| s.parse::<Decimal>().ok())
                .unwrap_or(Decimal::ZERO),
            status: order_status,
            signal_id: None,
            execution_mode: domain::enums::ExecutionMode::Live,
            exchange_order_id: Some(order_id.to_string()),
            reject_reason: None,
            created_at: Utc::now(),
            updated_at: Utc::now(),
            filled_at: None,
        })
    }

    async fn get_pairs(&self) -> Result<Vec<TradingPair>> {
        let url = format!("{}/pairs", self.public_base);
        let resp = self
            .http_client
            .get(&url)
            .send()
            .await
            .map_err(|e| Error::Exchange(format!("failed to fetch pairs: {}", e)))?;

        let pairs: Vec<String> = resp
            .json()
            .await
            .map_err(|e| Error::Exchange(format!("invalid pairs JSON: {}", e)))?;

        Ok(pairs
            .into_iter()
            .filter_map(|s| {
                let parts: Vec<&str> = s.split('_').collect();
                if parts.len() == 2 {
                    Some(TradingPair::new(&s, parts[0], parts[1]))
                } else {
                    None
                }
            })
            .collect())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_urlencoding() {
        assert_eq!(urlencoding("hello world"), "hello+world");
        assert_eq!(urlencoding("100.50"), "100.50");
        assert_eq!(urlencoding("BTC/IDR"), "BTC%2FIDR");
    }

    #[test]
    fn test_sign_produces_hex() {
        let client = IndodaxClient::new("test_key".to_string(), "test_secret".to_string(), true);
        let sig = client.sign("pair=btc_idr&type=buy");
        assert_eq!(sig.len(), 128); // SHA512 = 64 bytes = 128 hex chars
        assert!(sig.chars().all(|c| c.is_ascii_hexdigit()));
    }
}
