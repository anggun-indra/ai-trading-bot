//! Execution modes — paper/semi-auto/live gate.

use domain::enums::ExecutionMode;
use domain::config::can_trade_live;
use domain::config::AppConfig;

/// Check if a specific execution mode is allowed given the app config.
pub fn is_mode_allowed(mode: ExecutionMode, config: &AppConfig) -> bool {
    match mode {
        ExecutionMode::Paper => true,
        ExecutionMode::SemiAuto => !config.app.paper_only,
        ExecutionMode::Live => can_trade_live(config),
    }
}

/// Execution gate — enforces the execution mode hierarchy.
pub struct ExecutionGate {
    allowed_modes: Vec<ExecutionMode>,
}

impl ExecutionGate {
    pub fn new(allowed_modes: Vec<ExecutionMode>) -> Self {
        Self { allowed_modes }
    }

    /// Default gate — paper only.
    pub fn paper_only() -> Self {
        Self {
            allowed_modes: vec![ExecutionMode::Paper],
        }
    }

    /// Check if execution mode is allowed.
    pub fn is_allowed(&self, mode: ExecutionMode) -> bool {
        self.allowed_modes.contains(&mode)
    }

    /// Get the highest allowed execution mode.
    pub fn highest_allowed(&self) -> Option<ExecutionMode> {
        // Order: Live > SemiAuto > Paper
        self.allowed_modes
            .iter()
            .copied()
            .max_by_key(|m| match m {
                ExecutionMode::Paper => 0,
                ExecutionMode::SemiAuto => 1,
                ExecutionMode::Live => 2,
            })
    }
}