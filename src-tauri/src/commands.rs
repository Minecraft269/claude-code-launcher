//! Tauri 命令: 前端通过 `invoke()` 调用的后端函数。

use serde::Serialize;

/// 应用版本。
#[tauri::command]
pub fn get_version() -> String {
    cc_launcher::VERSION.to_string()
}

/// 状态摘要。
#[derive(Serialize)]
pub struct StatusInfo {
    pub version: String,
    pub backend: String,
    pub binary_ok: bool,
    pub config_valid: bool,
}

/// 获取运行状态。
#[tauri::command]
pub fn get_status() -> StatusInfo {
    let config = cc_launcher::config::load_config(&Default::default()).unwrap_or_default();
    let exe = cc_launcher::launch::resolve_exe(&config);
    let binary_ok =
        cc_launcher::launch::check_binary_health(&exe) == cc_launcher::launch::PreflightStatus::Ok;
    let config_valid = cc_launcher::config::loader::validate(&config).is_ok();
    StatusInfo {
        version: cc_launcher::VERSION.to_string(),
        backend: config.backend.backend.clone(),
        binary_ok,
        config_valid,
    }
}

/// 环境变量列表。
#[tauri::command]
pub fn get_env_vars() -> Vec<(String, String)> {
    let config = cc_launcher::config::load_config(&Default::default()).unwrap_or_default();
    let manager = cc_launcher::env::EnvManager::from_config(&config, &Default::default());
    manager.vars().iter().map(|(k, v)| (k.clone(), v.clone())).collect()
}

/// 配置摘要 (序列化为字符串)。
#[tauri::command]
pub fn get_config() -> String {
    let config = cc_launcher::config::load_config(&Default::default()).unwrap_or_default();
    toml::to_string(&config).unwrap_or_default()
}

/// 二进制健康检查。
#[tauri::command]
pub fn check_binary() -> String {
    let config = cc_launcher::config::load_config(&Default::default()).unwrap_or_default();
    let exe = cc_launcher::launch::resolve_exe(&config);
    let status = cc_launcher::launch::check_binary_health(&exe);
    let ver = cc_launcher::launch::preflight::get_version(&exe).unwrap_or_default();
    format!("status={status:?}, version={ver}")
}

/// 最近日志 (前 N 行)。
#[tauri::command]
pub fn load_logs(lines: usize) -> Vec<String> {
    let dir = cc_launcher::util::paths::logs_dir();
    let mut logs: Vec<_> = std::fs::read_dir(&dir)
        .map(|rd| {
            rd.flatten()
                .map(|e| e.path())
                .filter(|p| {
                    p.file_name()
                        .and_then(|n| n.to_str())
                        .map(|n| n.starts_with("cc-launcher-") && n.ends_with(".log"))
                        .unwrap_or(false)
                })
                .collect()
        })
        .unwrap_or_default();
    logs.sort();
    if let Some(latest) = logs.last() {
        if let Ok(content) = std::fs::read_to_string(latest) {
            return content.lines().rev().take(lines).map(String::from).collect();
        }
    }
    Vec::new()
}
