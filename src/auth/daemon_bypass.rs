//! Daemon OAuth 绕过: 设置 ANTHROPIC_AUTH_TOKEN + CLAUDE_CODE_SIMPLE=1。

use super::key_manager::ResolvedKey;
use crate::config::AppConfig;
use crate::env::EnvManager;
use std::collections::HashMap;

/// 计算 Daemon 绕过所需的环境变量注入。
///
/// 对非 Anthropic 后端 (DeepSeek/OpenAI/custom) 绕过 CC daemon 的 OAuth 流程:
/// - `ANTHROPIC_AUTH_TOKEN` = API Key (Bearer 认证)
/// - `ANTHROPIC_API_KEY`    = API Key (X-Api-Key, 兼容旧版)
/// - `CLAUDE_CODE_SIMPLE`   = "1" (跳过 OAuth/Keychain + skills 发现)
pub fn compute_daemon_bypass(key: &ResolvedKey, config: &AppConfig) -> HashMap<String, String> {
    let mut env = HashMap::new();
    let backend = config.backend.backend.as_str();
    // 仅对非 anthropic 后端注入绕过 (anthropic 走官方 OAuth)
    if backend != "anthropic" {
        env.insert("ANTHROPIC_AUTH_TOKEN".to_string(), key.value.clone());
        env.insert("ANTHROPIC_API_KEY".to_string(), key.value.clone());
        env.insert("CLAUDE_CODE_SIMPLE".to_string(), "1".to_string());
    }
    // 根据后端设置 base URL
    let base_url = backend_base_url(config);
    if let Some(url) = base_url {
        env.insert("ANTHROPIC_BASE_URL".to_string(), url);
    }
    env
}

/// 计算后端对应的 ANTHROPIC_BASE_URL (null = 使用 SDK 默认)。
pub fn backend_base_url(config: &AppConfig) -> Option<String> {
    if let Some(url) = &config.backend.base_url
        && !url.is_empty()
    {
        return Some(url.clone());
    }
    match config.backend.backend.as_str() {
        "deepseek" => Some("https://api.deepseek.com/anthropic".to_string()),
        "openai" => Some("https://api.openai.com/v1".to_string()),
        "anthropic" => None,
        _ => None,
    }
}

/// 应用 Daemon 绕过到当前进程环境 (供 launch 调用)。
pub fn setup_daemon_bypass(env_manager: &mut EnvManager, key: &ResolvedKey, config: &AppConfig) {
    let _ = env_manager;
    let bypass = compute_daemon_bypass(key, config);
    for (k, v) in bypass {
        unsafe { std::env::set_var(&k, &v) };
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn key() -> ResolvedKey {
        ResolvedKey { value: "sk-test".to_string(), source: "env".to_string() }
    }

    #[test]
    fn deepseek_gets_bypass() {
        let cfg = AppConfig::default(); // backend = deepseek
        let env = compute_daemon_bypass(&key(), &cfg);
        assert_eq!(env.get("ANTHROPIC_AUTH_TOKEN").unwrap(), "sk-test");
        assert_eq!(env.get("CLAUDE_CODE_SIMPLE").unwrap(), "1");
        assert_eq!(env.get("ANTHROPIC_BASE_URL").unwrap(), "https://api.deepseek.com/anthropic");
    }

    #[test]
    fn anthropic_no_bypass() {
        let mut cfg = AppConfig::default();
        cfg.backend.backend = "anthropic".to_string();
        let env = compute_daemon_bypass(&key(), &cfg);
        assert!(!env.contains_key("ANTHROPIC_AUTH_TOKEN"));
        assert!(!env.contains_key("CLAUDE_CODE_SIMPLE"));
    }

    #[test]
    fn custom_backend_url() {
        let mut cfg = AppConfig::default();
        cfg.backend.backend = "custom".to_string();
        cfg.backend.base_url = Some("https://my.proxy/v1".to_string());
        let env = compute_daemon_bypass(&key(), &cfg);
        assert_eq!(env.get("ANTHROPIC_BASE_URL").unwrap(), "https://my.proxy/v1");
    }
}
