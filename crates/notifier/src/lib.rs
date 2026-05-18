//! Notifier — system status notifications.
//!
//! Currently a no-op stub. Ready for:
//! - Email alerts (lettre)
//! - Telegram bot (teloxide)
//! - Slack webhooks
//! - PagerDuty

pub mod notifier;

pub use notifier::*;
