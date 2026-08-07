//! settings.json 注入-清理: 启动前写入 API Key, 退出时恢复原状。
//!
//! 特性:
//! - 启动前自检: 若存在上次残留的注入 Key, 先擦除再注入。
//! - 备份原文件内容, 退出时精确恢复 (无论正常退出还是 panic)。
//! - 安装 SIGTERM/Ctrl+C 处理器, 保证异常终止也清理。

use anyhow::{Context, Result};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};

/// 注入到 settings.json 的 Key (避免与用户自定义 Key 冲突)。
const INJECTED_KEY: &str = "ANTHROPIC_AUTH_TOKEN";

/// 全局注入状态 (供信号处理器读取)。
struct InjectorState {
    settings_path: PathBuf,
    original_content: Option<String>,
    active: AtomicBool,
}

/// 进程级单例注入状态。
static STATE: Mutex<Option<Arc<InjectorState>>> = Mutex::new(None);

/// settings.json 注入-清理上下文管理器。
pub struct ApiKeyInjector {
    settings_path: PathBuf,
    original_content: Option<String>,
    started: bool,
}

impl ApiKeyInjector {
    /// 基于配置目录创建注入器。
    pub fn new(config_dir: &Path) -> Self {
        Self {
            settings_path: config_dir.join("settings.json"),
            original_content: None,
            started: false,
        }
    }

    /// 进入注入: 自检残留 → 备份 → 写入 → 注册信号处理器。
    pub fn start(&mut self, api_key: &str) -> Result<()> {
        // 1. 自检: 清理上次残留的注入 Key
        self.cleanup_stale()?;

        // 2. 备份原始内容
        let content = std::fs::read_to_string(&self.settings_path).context("read settings.json")?;
        self.original_content = Some(content.clone());

        // 3. 注入 Key
        let mut settings: serde_json::Value =
            serde_json::from_str(&content).unwrap_or(serde_json::json!({}));
        if !settings.is_object() {
            settings = serde_json::json!({});
        }
        if settings.get("env").map(|e| !e.is_object()).unwrap_or(true) {
            settings["env"] = serde_json::json!({});
        }
        settings["env"][INJECTED_KEY] = serde_json::Value::String(api_key.to_string());
        let new_content =
            serde_json::to_string_pretty(&settings).context("serialize settings.json")?;
        crate::util::fs::atomic_write_str(&self.settings_path, &new_content)
            .context("write injected settings.json")?;

        // 4. 注册信号处理器
        self.register_cleanup();
        self.started = true;
        Ok(())
    }

    /// 清理上次运行可能残留的注入 Key。
    fn cleanup_stale(&self) -> Result<()> {
        if !self.settings_path.exists() {
            return Ok(());
        }
        let content = std::fs::read_to_string(&self.settings_path)
            .context("read settings.json for stale cleanup")?;
        let mut settings: serde_json::Value = match serde_json::from_str(&content) {
            Ok(v) => v,
            Err(_) => return Ok(()), // 非 JSON, 跳过
        };
        if let Some(env) = settings.get_mut("env")
            && env.as_object().map(|o| o.contains_key(INJECTED_KEY)).unwrap_or(false)
        {
            env.as_object_mut().map(|o| o.remove(INJECTED_KEY));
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

    #[test]
    fn inject_and_restore() {
        let dir = tempfile::tempdir().unwrap();
        let settings = dir.path().join("settings.json");
        let original = r#"{"env":{"MY_VAR":"x"},"theme":"dark"}"#;
        std::fs::write(&settings, original).unwrap();

        let mut inj = ApiKeyInjector::new(dir.path());
        inj.start("sk-test").unwrap();

        let after = std::fs::read_to_string(&settings).unwrap();
        assert!(after.contains("sk-test"));
        assert!(after.contains(INJECTED_KEY));

        inj.stop();
        let restored = std::fs::read_to_string(&settings).unwrap();
        let orig_v: serde_json::Value = serde_json::from_str(original).unwrap();
        let rest_v: serde_json::Value = serde_json::from_str(&restored).unwrap();
        assert_eq!(orig_v, rest_v);
        assert!(!restored.contains("sk-test"));
    }

    #[test]
    fn stale_key_cleaned_on_start() {
        let dir = tempfile::tempdir().unwrap();
        let settings = dir.path().join("settings.json");
        let stale = format!(r#"{{"env":{{"{}":"stale-token"}}}}"#, INJECTED_KEY);
        std::fs::write(&settings, &stale).unwrap();

        let mut inj = ApiKeyInjector::new(dir.path());
        inj.start("new-token").unwrap();
        let after = std::fs::read_to_string(&settings).unwrap();
        assert!(after.contains("new-token"));
        assert!(!after.contains("stale-token"));
        inj.stop();
    }
}
