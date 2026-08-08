//! API Key 多源查找: CLI -k > 环境变量 > keyring > .api_key 文件。

use crate::config::AppConfig;
use crate::util::paths;
use std::path::PathBuf;

/// API Key 解析结果。
#[derive(Debug, Clone)]
pub struct ResolvedKey {
    /// 明文 Key。
    pub value: String,
    /// 来源描述 (用于日志)。
    pub source: String,
}

/// 多源解析 API Key。
///
/// 优先级:
/// 1. 显式 `-k` 参数
/// 2. 配置 `api_key_source` 指定:
///    - `env:VAR`    从环境变量读取
///    - `file:path`  从配置文件同目录下文件读取
///    - `keyring`    从系统凭据管理器读取
/// 3. 通用环境变量 (`ANTHROPIC_API_KEY` / `DEEPSEEK_API_KEY`)
/// 4. 配置文件同目录的 `.api_key` 文件
pub fn resolve_api_key(
    config: &AppConfig,
    cli_key: Option<&str>,
    config_dir: Option<&std::path::Path>,
) -> Option<ResolvedKey> {
    // 1. CLI 显式
    if let Some(k) = cli_key
        && !k.is_empty()
    {
        return Some(ResolvedKey { value: k.to_string(), source: "cli".to_string() });
    }

    // 2. 配置指定的来源
    let source_spec = config.backend.api_key_source.clone();
    if let Some(key) = resolve_spec(&source_spec, config_dir) {
        return Some(key);
    }

    // 3. 通用环境变量
    for var in ["ANTHROPIC_API_KEY", "DEEPSEEK_API_KEY"] {
        if let Ok(v) = std::env::var(var)
            && !v.is_empty()
        {
            return Some(ResolvedKey { value: v, source: format!("env:{var}") });
        }
    }

    // 4. .api_key 文件 (配置目录)
    let base = config_dir.map(std::path::Path::to_path_buf).unwrap_or_else(paths::config_dir);
    let f = base.join(".api_key");
    if let Ok(contents) = std::fs::read_to_string(&f) {
        let trimmed = contents.trim().to_string();
        if !trimmed.is_empty() {
            return Some(ResolvedKey { value: trimmed, source: format!("file:{}", f.display()) });
        }
    }

    None
}

/// 解析单个来源说明 (env:VAR | file:path | keyring)。
fn resolve_spec(spec: &str, config_dir: Option<&std::path::Path>) -> Option<ResolvedKey> {
    if spec.is_empty() {
        return None;
    }
    if let Some(var) = spec.strip_prefix("env:") {
        if let Ok(v) = std::env::var(var)
            && !v.is_empty()
        {
            return Some(ResolvedKey { value: v, source: format!("env:{var}") });
        }
        return None;
    }
    if let Some(rel) = spec.strip_prefix("file:") {
        let base = config_dir.map(std::path::Path::to_path_buf).unwrap_or_else(paths::config_dir);
        let f = if std::path::Path::new(rel).is_absolute() {
            PathBuf::from(rel)
        } else {
            base.join(rel)
        };
        if let Ok(contents) = std::fs::read_to_string(&f) {
            let trimmed = contents.trim().to_string();
            if !trimmed.is_empty() {
                return Some(ResolvedKey {
                    value: trimmed,
                    source: format!("file:{}", f.display()),
                });
            }
        }
        return None;
    }
    if spec == "keyring" {
        return keyring_lookup();
    }
    None
}

/// 从系统凭据管理器读取。失败静默返回 None。
fn keyring_lookup() -> Option<ResolvedKey> {
    let entry = keyring::Entry::new("cc-launcher", "anthropic-api-key").ok()?;
    entry.get_password().ok().map(|v| ResolvedKey { value: v, source: "keyring".to_string() })
}

/// 存储 API Key 到 keyring (失败时回退 .api_key 文件)。
///
/// 写入 .api_key 文件时设置 owner-only 权限 (Unix: 0o600), 防止同机其他用户读取凭据。
pub fn store_api_key(config: &AppConfig, key: &str) -> Result<(), String> {
    if let Ok(entry) = keyring::Entry::new("cc-launcher", "anthropic-api-key")
        && entry.set_password(key).is_ok()
    {
        return Ok(());
    }
    let dir = paths::config_dir();
    std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    // 配置目录 owner-only (Unix)
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let _ = std::fs::set_permissions(&dir, std::fs::Permissions::from_mode(0o700));
    }
    let f = dir.join(".api_key");
    write_api_key_file(&f, key)?;
    let _ = config;
    Ok(())
}

/// 以 owner-only 权限写 .api_key 文件 (Unix: 0o600)。
fn write_api_key_file(path: &std::path::Path, key: &str) -> Result<(), String> {
    let mut opts = std::fs::OpenOptions::new();
    opts.write(true).create(true).truncate(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        opts.mode(0o600);
    }
    use std::io::Write;
    opts.open(path).map_err(|e| e.to_string())?.write_all(key.as_bytes()).map_err(|e| e.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;
    use serial_test::serial;

    #[test]
    #[serial(env)]
    fn cli_key_highest_priority() {
        let cfg = AppConfig::default();
        let r = resolve_api_key(&cfg, Some("cli-key"), None);
        assert_eq!(r.unwrap().source, "cli");
    }

    #[test]
    #[serial(env)]
    fn env_source_spec() {
        let mut cfg = AppConfig::default();
        cfg.backend.api_key_source = "env:CCL_TEST_KEY".to_string();
        unsafe { std::env::set_var("CCL_TEST_KEY", "env-value") };
        let r = resolve_api_key(&cfg, None, None);
        assert_eq!(r.unwrap().value, "env-value");
        unsafe { std::env::remove_var("CCL_TEST_KEY") };
    }

    #[test]
    #[serial(env)]
    fn common_env_fallback() {
        let mut cfg = AppConfig::default();
        cfg.backend.api_key_source = "env:CCL_NO_SUCH_KEY".to_string();
        // 清空系统可能已有的通用变量, 确保只命中测试值
        unsafe { std::env::remove_var("ANTHROPIC_API_KEY") };
        unsafe { std::env::set_var("DEEPSEEK_API_KEY", "deepseek-value") };
        let r = resolve_api_key(&cfg, None, None);
        assert_eq!(r.unwrap().value, "deepseek-value");
        unsafe { std::env::remove_var("DEEPSEEK_API_KEY") };
    }

    #[test]
    #[serial(env)]
    fn none_when_all_missing() {
        let mut cfg = AppConfig::default();
        cfg.backend.api_key_source = "env:CCL_NO_SUCH_KEY".to_string();
        unsafe { std::env::remove_var("ANTHROPIC_API_KEY") };
        unsafe { std::env::remove_var("DEEPSEEK_API_KEY") };
        assert!(resolve_api_key(&cfg, None, None).is_none());
    }
}
