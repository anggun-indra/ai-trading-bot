//! System notifier — sends alerts and status updates.
//!
//! Stub implementation. Real implementation would use:
//! - Telegram bot for real-time alerts
//! - Email for critical failures
//! - Slack webhook for status dashboards

use domain::types::*;

/// Notification severity levels.
#[derive(Debug, Clone)]
pub enum Severity {
    Info,
    Warning,
    Error,
    Critical,
}

/// System notifier — handles all outbound alerts.
pub struct Notifier {
    // Stub — extend with telegram/email/slack
}

impl Notifier {
    pub fn new() -> Self {
        Self {}
    }

    /// Send a notification.
    pub async fn notify(&self, severity: Severity, title: &str, body: &str) {
        match severity {
            Severity::Info => tracing::info!(title, body, "system notification"),
            Severity::Warning => tracing::warn!(title, body, "system notification"),
            Severity::Error => tracing::error!(title, body, "system notification"),
            Severity::Critical => {
                tracing::error!(title, body, "CRITICAL system notification");
            }
        }
    }

    /// Notify on emergency stop triggered.
    pub async fn notify_emergency_stop(&self) {
        self.notify(
            Severity::Critical,
            "EMERGENCY STOP TRIGGERED",
            "All trading halted. Review dashboard immediately.",
        )
        .await;
    }

    /// Notify on risk limit breach.
    pub async fn notify_risk_limit_breach(&self, reason: &str) {
        self.notify(Severity::Error, "Risk Limit Breach", reason)
            .await;
    }

    /// Notify on signal rejection.
    pub async fn notify_signal_rejected(&self, signal: &TradingSignal, reason: &str) {
        self.notify(
            Severity::Warning,
            "Signal Rejected",
            &format!(
                "Signal {} for {} rejected: {}",
                signal.id, signal.pair, reason
            ),
        )
        .await;
    }
}

impl Default for Notifier {
    fn default() -> Self {
        Self::new()
    }
}
