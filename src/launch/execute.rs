//! 启动编排核心: 环境注入 + spawn + 等待 + 崩溃检测。

use super::preflight::{PreflightStatus, resolve_exe};
use super::subprocess::{SpawnConfig, spawn_cc};
use crate::auth::{EnvInjector, compute_daemon_bypass, resolve_api_key};
use crate::cli::{Cli, LaunchArgs};
use crate::config::AppConfig;
use crate::env::EnvManager;
use std::collections::HashMap;
use std::time::Instant;

/// 启动结果。
#[derive(Debug, Clone)]
pub struct LaunchOutcome {
    pub exit_code: i32,
    pub crashed: bool,
    pub elapsed_secs: f64,
    pub api_key_missing: bool,
}

/// 计算需要注入 CC 的变量集 (模型 + config.env + daemon 绕过)。
///
/// 这些变量既要进子进程环境变量, 也要写入 settings.json (CC daemon 读取),
/// 因为 daemon 不继承启动器进程的环境变量。
pub fn compute_inject_vars(config: &AppConfig, cli: &LaunchArgs) -> HashMap<String, String> {
    let env_manager = EnvManager::from_config(config, cli);
    let mut vars = env_manager.vars().clone();
    // CC daemon 需要 CLAUDE_CONFIG_DIR 指向用户配置目录, 否则用默认 ~/.claude (全新模式)
    let config_dir = crate::config::resolve_config_dir(config);
    vars.insert("CLAUDE_CONFIG_DIR".to_string(), config_dir.to_string_lossy().to_string());
    if let Some(key) = resolve_api_key(config, cli.api_key.as_deref(), None) {
        for (k, v) in compute_daemon_bypass(&key, config) {
            vars.insert(k, v);
        }
    }
    vars
}

/// 计算完整子进程环境 (继承当前进程 + 注入集)。
pub fn build_env(config: &AppConfig, cli: &LaunchArgs) -> HashMap<String, String> {
    let mut env: HashMap<String, String> = std::env::vars().collect();
    for (k, v) in compute_inject_vars(config, cli) {
        env.insert(k, v);
    }
    env
}

/// 执行一次 CC 启动 (spawn + wait), 并检测是否崩溃。
pub fn execute_once(
    config: &AppConfig,
    cli: &Cli,
    env: &HashMap<String, String>,
) -> anyhow::Result<LaunchOutcome> {
    let exe = resolve_exe(config);
    let spawn = SpawnConfig {
        exe,
        args: vec![],
        env: env.clone(),
        work_dir: cli.launch.dir.clone(),
        separate_window: cli.launch.separate_window || config.launch.separate_window,
        passthru: cli.passthru.clone(),
    };

    tracing::debug!(
        "启动子进程 | spawn CC: exe={}, separate={}",
        spawn.exe.display(),
        spawn.separate_window
    );
    let start = Instant::now();
    let mut child = spawn_cc(config, &spawn)?;
    let status = child.wait().map_err(|e| anyhow::anyhow!("等待 CC 退出失败: {e}"))?;
    let elapsed = start.elapsed().as_secs_f64();

    let exit_code = status.code().unwrap_or(-1);
    let grace = config.repair.grace_period_secs;
    let crashed = crate::repair::detector::is_crash(exit_code, elapsed, grace);
    let api_key_missing = resolve_api_key(config, cli.launch.api_key.as_deref(), None).is_none();

    Ok(LaunchOutcome { exit_code, crashed, elapsed_secs: elapsed, api_key_missing })
}

/// 完整启动流程 (含 API Key 注入-清理)。
///
/// 由 commands 层调用。返回 CC 退出码。
pub fn launch_cc(
    config: &AppConfig,
    cli: &Cli,
    on_preflight: impl FnOnce(&PreflightStatus),
) -> anyhow::Result<i32> {
    // 1. 启动前检查
    let status = crate::launch::preflight::check_binary_health(&resolve_exe(config));
    on_preflight(&status);
    if status == PreflightStatus::Missing || status == PreflightStatus::Unhealthy {
        anyhow::bail!("CC 二进制不可用 (status: {status:?})");
    }

    // 2. 计算环境
    let env = build_env(config, &cli.launch);

    // 3. 注入关键 env 到 settings.json (模型 + API Key + base_url; daemon 读取)。
    //    运行时注入, CC 退出后清理 (与 Token 行为一致)。
    let config_dir = crate::config::resolve_config_dir(config);
    let mut injector = EnvInjector::new(&config_dir);
    injector.start(&compute_inject_vars(config, &cli.launch))?;

    // 4. 启动 + 等待
    let outcome = execute_once(config, cli, &env);

    // 5. 清理注入
    injector.stop();

    let outcome = outcome?;
    Ok(outcome.exit_code)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn build_env_includes_model_and_bypass() {
        let cfg = AppConfig::default();
        let cli = LaunchArgs::default();
        let env = build_env(&cfg, &cli);
        assert!(env.contains_key("ANTHROPIC_MODEL"));
        assert!(env.contains_key("CLAUDE_CONFIG_DIR"));
    }
}
