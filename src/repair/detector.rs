//! 崩溃检测: 退出码 + 宽限期判断。

use crate::config::RepairConfig;
use crate::repair::RepairState;

/// 判断 CC 进程退出是否为异常崩溃。
///
/// 规则:
/// - 退出码非 0 → 崩溃
/// - 退出码为 0 但运行时间 < 宽限期 → 视为崩溃 (启动即退)
/// - 退出码为 0 且运行时间 >= 宽限期 → 正常退出
pub fn is_crash(exit_code: i32, elapsed_secs: f64, grace_period_secs: u32) -> bool {
    if exit_code != 0 {
        return true;
    }
    elapsed_secs < grace_period_secs as f64
}

/// 记录一次崩溃到修复状态, 并更新熔断器。
pub fn record_crash(state: &mut RepairState, now_unix: u64) {
    state.consecutive_failures += 1;
    state.last_failure_time = Some(now_unix);
}

/// 是否应该尝试自动修复。
///
/// 熔断器打开且未过重置期 → 不应修复 (需人工干预)。
/// 连续失败超过最大重试 → 不应修复。
pub fn should_repair(state: &RepairState, config: &RepairConfig, now_unix: u64) -> bool {
    if state.circuit_open {
        if let Some(opened) = state.circuit_opened_at
            && now_unix.saturating_sub(opened) >= config.circuit_breaker_reset_secs
        {
            return true;
        }
        return false;
    }
    if state.consecutive_failures > config.max_retries {
        return false;
    }
    true
}

/// 计算指数退避延迟 (秒): base * multiplier^failures。
pub fn backoff_delay(config: &RepairConfig, failures: u32) -> u64 {
    let base = 1.0;
    let multiplier = config.backoff_multiplier.max(1.0);
    (base * multiplier.powi(failures as i32)).round() as u64
}

/// 打开熔断器。
pub fn open_circuit(state: &mut RepairState, now_unix: u64) {
    state.circuit_open = true;
    state.circuit_opened_at = Some(now_unix);
}

/// 成功修复后重置状态。
pub fn reset_after_success(state: &mut RepairState) {
    state.consecutive_failures = 0;
    state.last_failure_time = None;
    state.circuit_open = false;
    state.circuit_opened_at = None;
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::repair::circuit::RepairState;

    #[test]
    fn nonzero_exit_is_crash() {
        assert!(is_crash(1, 60.0, 5));
        assert!(is_crash(255, 60.0, 5));
    }

    #[test]
    fn fast_zero_exit_is_crash() {
        assert!(is_crash(0, 1.0, 5));
        assert!(!is_crash(0, 10.0, 5));
    }

    #[test]
    fn normal_exit_not_crash() {
        assert!(!is_crash(0, 30.0, 5));
    }

    #[test]
    fn should_repair_respects_circuit() {
        let cfg = RepairConfig::default();
        let mut state = RepairState::default();
        assert!(should_repair(&state, &cfg, 1000));
        state.circuit_open = true;
        state.circuit_opened_at = Some(1000);
        assert!(!should_repair(&state, &cfg, 1100));
        assert!(should_repair(&state, &cfg, 1500));
    }

    #[test]
    fn should_repair_respects_max_retries() {
        let cfg = RepairConfig::default();
        let state = RepairState { consecutive_failures: 4, ..RepairState::default() };
        assert!(!should_repair(&state, &cfg, 0));
    }

    #[test]
    fn backoff_grows() {
        let cfg = RepairConfig::default();
        let d0 = backoff_delay(&cfg, 0);
        let d2 = backoff_delay(&cfg, 2);
        assert!(d2 > d0);
    }

    #[test]
    fn reset_clears_state() {
        let mut state =
            RepairState { consecutive_failures: 5, circuit_open: true, ..RepairState::default() };
        reset_after_success(&mut state);
        assert_eq!(state.consecutive_failures, 0);
        assert!(!state.circuit_open);
    }
}
