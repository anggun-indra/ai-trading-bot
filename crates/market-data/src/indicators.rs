//! Technical indicator calculations — all use Decimal, no floats.

use rust_decimal::Decimal;
use rust_decimal::MathematicalOps;

/// RSI (Relative Strength Index) — 14 period.
pub fn compute_rsi(prices: &[Decimal], period: u32) -> Result<Decimal, IndicatorError> {
    if prices.len() < period as usize + 1 {
        return Err(IndicatorError::InsufficientData);
    }
    let period = period as usize;

    let mut gains = Vec::with_capacity(prices.len() - 1);
    let mut losses = Vec::with_capacity(prices.len() - 1);

    for i in 1..prices.len() {
        let change = prices[i] - prices[i - 1];
        if change > Decimal::ZERO {
            gains.push(change);
            losses.push(Decimal::ZERO);
        } else {
            gains.push(Decimal::ZERO);
            losses.push(-change);
        }
    }

    let avg_gain =
        gains[gains.len() - period..].iter().sum::<Decimal>() / Decimal::new(period as i64, 0);
    let avg_loss =
        losses[losses.len() - period..].iter().sum::<Decimal>() / Decimal::new(period as i64, 0);

    if avg_loss.is_zero() {
        return Ok(Decimal::new(100, 0));
    }

    let rs = avg_gain / avg_loss;
    let rsi = Decimal::new(100, 0) - (Decimal::new(100, 0) / (Decimal::ONE + rs));

    Ok(rsi.round_dp(4))
}

/// EMA (Exponential Moving Average).
pub fn compute_ema(prices: &[Decimal], period: usize) -> Result<Decimal, IndicatorError> {
    if prices.len() < period {
        return Err(IndicatorError::InsufficientData);
    }
    let multiplier = Decimal::new(2, 0) / Decimal::new((period + 1) as i64, 0);

    // Start with SMA for first EMA value
    let first_sma: Decimal =
        prices[..period].iter().sum::<Decimal>() / Decimal::new(period as i64, 0);

    let mut ema = first_sma;
    for price in &prices[period..] {
        ema = (*price - ema) * multiplier + ema;
    }

    Ok(ema.round_dp(8))
}

/// SMA (Simple Moving Average).
pub fn compute_sma(prices: &[Decimal], period: usize) -> Result<Decimal, IndicatorError> {
    if prices.len() < period {
        return Err(IndicatorError::InsufficientData);
    }
    let sum: Decimal = prices[prices.len() - period..].iter().sum();
    Ok((sum / Decimal::new(period as i64, 0)).round_dp(8))
}

/// MACD — returns (macd_line, signal_line, histogram).
pub fn compute_macd(
    prices: &[Decimal],
    fast_period: usize,
    slow_period: usize,
    signal_period: usize,
) -> Result<(Decimal, Decimal, Decimal), IndicatorError> {
    if prices.len() < slow_period + signal_period {
        return Err(IndicatorError::InsufficientData);
    }

    // Compute fast and slow EMAs
    let fast_ema = compute_ema(prices, fast_period)?;
    let slow_ema = compute_ema(prices, slow_period)?;
    let macd_line = fast_ema - slow_ema;

    // MACD signal line requires a series of MACD values
    // Simplified: use single MACD for now, full impl needs price history
    let signal_line = macd_line; // placeholder — full impl needs hist
    let histogram = macd_line - signal_line;

    Ok((macd_line, signal_line, histogram))
}

/// Bollinger Bands — returns (upper, middle, lower).
pub fn compute_bollinger(
    prices: &[Decimal],
    period: usize,
    std_dev_mult: Decimal,
) -> Result<(Decimal, Decimal, Decimal), IndicatorError> {
    if prices.len() < period {
        return Err(IndicatorError::InsufficientData);
    }

    let sma = compute_sma(prices, period)?;

    // Compute variance
    let slice = &prices[prices.len() - period..];
    let mut squared_diffs = Vec::with_capacity(period);
    for price in slice {
        let diff = *price - sma;
        squared_diffs.push(diff * diff);
    }

    let variance: Decimal = squared_diffs.iter().sum::<Decimal>() / Decimal::new(period as i64, 0);
    let std_dev = variance.round_dp(8).sqrt().unwrap_or(Decimal::ZERO);

    let upper = sma + std_dev * std_dev_mult;
    let lower = sma - std_dev * std_dev_mult;

    Ok((upper, sma, lower))
}

#[derive(Debug)]
pub enum IndicatorError {
    InsufficientData,
    CalculationError,
}

impl std::fmt::Display for IndicatorError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            IndicatorError::InsufficientData => write!(f, "insufficient data for indicator"),
            IndicatorError::CalculationError => write!(f, "calculation error"),
        }
    }
}

impl std::error::Error for IndicatorError {}

/// Helper to compute a complete feature vector from price history.
pub fn compute_features(
    prices: &[Decimal],
    pair: &str,
) -> Result<crate::FeatureVector, IndicatorError> {
    let rsi = compute_rsi(prices, 14).ok();
    let sma_20 = compute_sma(prices, 20).ok();
    let sma_50 = if prices.len() >= 50 {
        compute_sma(prices, 50).ok()
    } else {
        None
    };
    let ema_12 = compute_ema(prices, 12).ok();
    let ema_26 = compute_ema(prices, 26).ok();

    let (macd, macd_signal, macd_hist) =
        compute_macd(prices, 12, 26, 9).unwrap_or((Decimal::ZERO, Decimal::ZERO, Decimal::ZERO));
    let (bb_upper, bb_middle, bb_lower) = compute_bollinger(prices, 20, Decimal::new(2, 0))
        .unwrap_or((Decimal::ZERO, Decimal::ZERO, Decimal::ZERO));

    let volume_ratio = if prices.len() >= 20 {
        let avg: Decimal = prices[..20].iter().sum::<Decimal>() / Decimal::new(20, 0);
        if !avg.is_zero() {
            Some(prices.last().unwrap() / avg)
        } else {
            None
        }
    } else {
        None
    };

    Ok(crate::FeatureVector {
        pair: pair.to_string(),
        rsi_14: rsi,
        macd: Some(macd),
        macd_signal: Some(macd_signal),
        macd_hist: Some(macd_hist),
        sma_20,
        sma_50,
        ema_12,
        ema_26,
        bb_upper: Some(bb_upper),
        bb_middle: Some(bb_middle),
        bb_lower: Some(bb_lower),
        volume_ratio,
        timestamp: chrono::Utc::now(),
    })
}
