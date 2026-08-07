//! 熔断器: 连续失败计数、开关状态、持久化到磁盘。

use crate::config::RepairConfig;
use anyhow::Result;
use serde::{Deserialize, Serialize};

/// 修复状态 (可持久化)。
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct RepairState {
    /// 连续失败次数。
    pub consecutive_failures: u32,
    /// 最近一次失败时间 (unix 秒)。
    pub last_failure_time: Option<u64>,
    /// 熔断器是否打开。
    pub circuit_open: bool,
    /// 熔断器打开时间 (unix 秒)。
    pub circuit_opened_at: Option<u64>,
}

/// 熔断器: 基于 RepairConfig 决策是否允许继续尝试。
#[derive(Debug, Clone)]
pub struct CircuitBreaker {
    state: RepairState,
    config: RepairConfig,
}

impl CircuitBreaker {
    pub fn new(config: RepairConfig) -> Self {
        Self { state: RepairState::default(), config }
    }

    pub fn state(&self) -> &RepairState {
        &self.state
    }

    /// 记录一次失败。达到阈值时打开熔断器。
    pub fn record_failure(&mut self, now_unix: u64) {
        self.state.consecutive_failures += 1;
        self.state.last_failure_time = Some(now_unix);
        if self.state.consecutive_failures >= self.config.circuit_breaker_threshold {
            self.state.circuit_open = true;
            self.state.circuit_opened_at = Some(now_unix);
        }
    }

    /// 记录一次成功, 重置状态。
    pub fn record_success(&mut self) {
        self.state = RepairState::default();
    }

    /// 熔断器是否打开。
    pub fn is_open(&self) -> bool {
        self.state.circuit_open
    }

    /// 是否已过熔断器的自动重置期。
    pub fn can_reset(&self, now_unix: u64) -> bool {
        match self.state.circuit_opened_at {
            Some(opened) => {
                now_unix.saturating_sub(opened) >= self.config.circuit_breaker_reset_secs
            }
            None => false,
        }
    }

    /// 从磁盘加载状态。
    pub fn load(path: &std::path::Path) -> Result<Self> {
        let config = RepairConfig::default();
        let content = std::fs::read_to_string(path)?;
        let state = toml::from_str(&content)?;
        Ok(Self { state, config })
    }

    /// 保存状态到磁盘。
    pub fn save(&self, path: &std::path::Path) -> Result<()> {
        let content = toml::to_string(&self.state)?;
        crate::util::fs::atomic_write_str(path, &content)?;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn threshold_opens_circuit() {
        let cfg = RepairConfig::default();
        let mut cb = CircuitBreaker::new(cfg);
        for _ in 0..4 {
            cb.record_failure(1000);
        }
        assert!(!cb.is_open());
        cb.record_failure(1000);
        assert!(cb.is_open());
        assert_eq!(cb.state().consecutive_failures, 5);
    }

    #[test]
    fn success_resets() {
        let cfg = RepairConfig::default();
        let mut cb = CircuitBreaker::new(cfg);
        cb.record_failure(1000);
        cb.record_success();
        assert_eq!(cb.state().consecutive_failures, 0);
        assert!(!cb.is_open());
    }

    #[test]
    fn reset_period() {
        let cfg = RepairConfig::default();
        let mut cb = CircuitBreaker::new(cfg);
        for _ in 0..5 {
            cb.record_failure(1000);
        }
        assert!(cb.is_open());
        assert!(!cb.can_reset(1200));
        assert!(cb.can_reset(1301));
    }
}
