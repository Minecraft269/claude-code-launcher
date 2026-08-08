//! settings.json 环境变量注入-清理: 启动前写入关键 env (API Key、模型、后端 URL),
//! 退出时恢复原状。
//!
//! CC daemon 不继承启动器进程的环境变量, 但会读取 `settings.json` 的 `env` 块。
//! 因此关键变量 (ANTHROPIC_MODEL / API Key / ANTHROPIC_BASE_URL 等) 需要写入
//! settings.json 才能在 CC 中生效。
//!
//! 特性:
//! - 启动前自检: 若存在上次残留的注入键, 先擦除再注入。
//! - 备份原文件内容, 退出时精确恢复 (无论正常退出还是 panic)。
//! - 安装 SIGTERM/Ctrl+C 处理器, 保证异常终止也清理。

use anyhow::{Context, Result};
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};

/// 全局注入状态 (供信号处理器读取)。
struct InjectorState {
    settings_path: PathBuf,
    original_content: Option<String>,
    active: AtomicBool,
}

/// 进程级单例注入状态。
static STATE: Mutex<Option<Arc<InjectorState>>> = Mutex::new(None);

/// settings.json 环境注入-清理上下文管理器。
pub struct EnvInjector {
    settings_path: PathBuf,
    original_content: Option<String>,
    started: bool,
    /// 本次注入的键集合 (用于清理残留)。
    injected_keys: Vec<String>,
}

impl EnvInjector {
    /// 基于配置目录创建注入器。
    pub fn new(config_dir: &Path) -> Self {
        Self {
            settings_path: config_dir.join("settings.json"),
            original_content: None,
            started: false,
            injected_keys: Vec::new(),
        }
    }

    /// 进入注入: 记录键 → 自检残留 → 备份 → 写入 → 注册信号处理器。
    pub fn start(&mut self, env: &HashMap<String, String>) -> Result<()> {
        self.injected_keys = env.keys().cloned().collect();

        // 1. 自检: 清理上次残留的注入键
        self.cleanup_stale()?;

        // 2. 备份原始内容
        let content = std::fs::read_to_string(&self.settings_path).context("read settings.json")?;
        self.original_content = Some(content.clone());

        // 3. 注入所有键
        let mut settings: serde_json::Value =
            serde_json::from_str(&content).unwrap_or(serde_json::json!({}));
        if !settings.is_object() {
            settings = serde_json::json!({});
        }
        if settings.get("env").map(|e| !e.is_object()).unwrap_or(true) {
            settings["env"] = serde_json::json!({});
        }
        if let Some(env_obj) = settings["env"].as_object_mut() {
            for (k, v) in env {
                env_obj.insert(k.clone(), serde_json::Value::String(v.clone()));
            }
        }
        let new_content =
            serde_json::to_string_pretty(&settings).context("serialize settings.json")?;
        crate::util::fs::atomic_write_str(&self.settings_path, &new_content)
            .context("write injected settings.json")?;

        // 4. 注册信号处理器
        self.register_cleanup();
        self.started = true;
        Ok(())
    }

    /// 清理上次运行可能残留的注入键。
    fn cleanup_stale(&self) -> Result<()> {
        if !self.settings_path.exists() || self.injected_keys.is_empty() {
            return Ok(());
        }
        let content = std::fs::read_to_string(&self.settings_path)
            .context("read settings.json for stale cleanup")?;
        let mut settings: serde_json::Value = match serde_json::from_str(&content) {
            Ok(v) => v,
            Err(_) => return Ok(()), // 非 JSON, 跳过
        };
        let mut changed = false;
        if let Some(env) = settings.get_mut("env")
            && let Some(obj) = env.as_object_mut()
        {
            for key in &self.injected_keys {
                if obj.remove(key).is_some() {
                    changed = true;
                }
            }
        }
        if changed {
            let new_content = serde_json::to_string_pretty(&settings)
                .context("serialize settings after stale cleanup")?;
            crate::util::fs::atomic_write_str(&self.settings_path, &new_content)
                .context("write cleaned settings.json")?;
        }
        Ok(())
    }

    /// 注册 SIGTERM/Ctrl+C 处理器: 退出前恢复原文件。
    fn register_cleanup(&self) {
        let settings_path = self.settings_path.clone();
        let original = self.original_content.clone();
        *STATE.lock().unwrap() = Some(Arc::new(InjectorState {
            settings_path,
            original_content: original,
            active: AtomicBool::new(true),
        }));

        let state = STATE.lock().unwrap().clone();
        if let Some(state) = state {
            ctrlc::set_handler(move || {
                restore_from_state(&state);
                std::process::exit(130);
            })
            .ok();
        }
    }

    /// 退出清理: 恢复原始 settings.json 内容。
    pub fn stop(&mut self) {
        if !self.started {
            return;
        }
        match &self.original_content {
            Some(orig) => {
                let _ = crate::util::fs::atomic_write_str(&self.settings_path, orig);
            }
            None => {
                let _ = self.cleanup_stale();
            }
        }
        if let Some(s) = STATE.lock().unwrap().as_ref() {
            s.active.store(false, Ordering::SeqCst);
        }
        self.started = false;
    }
}

/// 从全局状态恢复 settings.json (供信号处理器调用)。
fn restore_from_state(state: &InjectorState) {
    if !state.active.load(Ordering::SeqCst) {
        return;
    }
    match &state.original_content {
        Some(orig) => {
            let _ = crate::util::fs::atomic_write_str(&state.settings_path, orig);
        }
        None => {
            let _ = crate::util::fs::remove_if_exists(&state.settings_path);
        }
    }
}

/// 全局恢复入口 (供正常退出路径兜底)。
pub fn global_restore() {
    if let Ok(guard) = STATE.lock()
        && let Some(s) = guard.as_ref()
    {
        restore_from_state(s);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample_env() -> HashMap<String, String> {
        let mut m = HashMap::new();
        m.insert("ANTHROPIC_AUTH_TOKEN".to_string(), "sk-test".to_string());
        m.insert("ANTHROPIC_MODEL".to_string(), "deepseek-v4-pro[1m]".to_string());
        m.insert(
            "ANTHROPIC_BASE_URL".to_string(),
            "https://api.deepseek.com/anthropic".to_string(),
        );
        m
    }

    #[test]
    fn inject_and_restore() {
        let dir = tempfile::tempdir().unwrap();
        let settings = dir.path().join("settings.json");
        let original = r#"{"env":{"MY_VAR":"x"},"theme":"dark"}"#;
        std::fs::write(&settings, original).unwrap();

        let mut inj = EnvInjector::new(dir.path());
        inj.start(&sample_env()).unwrap();

        let after = std::fs::read_to_string(&settings).unwrap();
        assert!(after.contains("sk-test"));
        assert!(after.contains("deepseek-v4-pro[1m]"));
        assert!(after.contains("ANTHROPIC_MODEL"));

        inj.stop();
        let restored = std::fs::read_to_string(&settings).unwrap();
        let orig_v: serde_json::Value = serde_json::from_str(original).unwrap();
        let rest_v: serde_json::Value = serde_json::from_str(&restored).unwrap();
        assert_eq!(orig_v, rest_v);
        assert!(!restored.contains("sk-test"));
    }

    #[test]
    fn stale_keys_cleaned_on_start() {
        let dir = tempfile::tempdir().unwrap();
        let settings = dir.path().join("settings.json");
        // 模拟上次残留 (ANTHROPIC_MODEL + token), 用户自己的 MY_VAR 保留
        let stale =
            r#"{"env":{"ANTHROPIC_MODEL":"old","ANTHROPIC_AUTH_TOKEN":"stale","MY_VAR":"keep"}}"#;
        std::fs::write(&settings, stale).unwrap();

        let mut inj = EnvInjector::new(dir.path());
        inj.start(&sample_env()).unwrap();
        let after = std::fs::read_to_string(&settings).unwrap();
        assert!(after.contains("deepseek-v4-pro[1m]"));
        assert!(!after.contains("stale"));
        assert!(after.contains("\"keep\""));
        inj.stop();
    }

    #[test]
    fn empty_env_starts_noop() {
        let dir = tempfile::tempdir().unwrap();
        let settings = dir.path().join("settings.json");
        std::fs::write(&settings, r#"{"theme":"dark"}"#).unwrap();
        let mut inj = EnvInjector::new(dir.path());
        inj.start(&HashMap::new()).unwrap();
        let after = std::fs::read_to_string(&settings).unwrap();
        assert!(after.contains("theme"));
        inj.stop();
    }
}
