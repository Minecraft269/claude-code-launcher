//! 配置加载: 路径查找、模板自动生成、解析、校验、Profile 应用。

use super::profiles;
use super::schema::AppConfig;
use crate::util::paths;
use anyhow::{Context, Result};
use std::fs;
use std::path::{Path, PathBuf};
use thiserror::Error;

/// 配置相关错误。
#[derive(Debug, Error)]
pub enum ConfigError {
    #[error("配置解析失败 {path}: {source}")]
    Parse { path: PathBuf, source: toml::de::Error },
    #[error("配置校验失败: {0}")]
    Validation(String),
    #[error("未知的 profile: {0}")]
    UnknownProfile(String),
}

/// 加载选项。
#[derive(Debug, Clone)]
pub struct LoadOptions {
    /// 显式配置文件路径 (来自 `-c/--config`)。None = 使用默认位置。
    pub config_path: Option<PathBuf>,
    /// 要应用的 profile 名称 (来自 `-p/--profile`)。
    pub profile: Option<String>,
    /// 是否自动创建缺失的模板文件。默认 true。
    pub create_if_missing: bool,
}

impl Default for LoadOptions {
    fn default() -> Self {
        Self { config_path: None, profile: None, create_if_missing: true }
    }
}

impl LoadOptions {
    pub fn new() -> Self {
        Self::default()
    }
}

/// 解析配置目录 (settings.json 所在): 配置 > 默认 `config/`。
pub fn resolve_config_dir(config: &AppConfig) -> PathBuf {
    if let Some(d) = &config.paths.config_dir
        && !d.is_empty()
    {
        return crate::util::paths::resolve_path(d);
    }
    crate::util::paths::config_dir()
}

/// 解析配置文件路径: 显式 > 环境变量 `CCL_CONFIG` > 默认 `config/config.toml`。
pub fn resolve_config_path(explicit: Option<&Path>) -> PathBuf {
    if let Some(p) = explicit {
        return p.to_path_buf();
    }
    if let Ok(p) = std::env::var("CCL_CONFIG")
        && !p.is_empty()
    {
        return PathBuf::from(p);
    }
    paths::config_file()
}

/// 加载配置。首次运行自动生成全注释模板文件 (不包含默认值)。
pub fn load_config(options: &LoadOptions) -> Result<AppConfig> {
    let path = resolve_config_path(options.config_path.as_deref());

    if !path.exists() && options.create_if_missing {
        ensure_template(&path).context("generate config template")?;
    }

    let mut config = if path.exists() { parse_config_file(&path)? } else { AppConfig::default() };

    validate(&config).map_err(ConfigError::Validation).context("config validation")?;

    if let Some(profile) = &options.profile {
        config = profiles::apply_profile(config, profile).map_err(ConfigError::UnknownProfile)?
    }

    Ok(config)
}

/// 解析单个配置文件为 AppConfig (缺失字段由 serde 默认补齐)。
fn parse_config_file(path: &Path) -> Result<AppConfig> {
    let content =
        fs::read_to_string(path).with_context(|| format!("read config file {}", path.display()))?;
    toml::from_str::<AppConfig>(&content)
        .map_err(|source| ConfigError::Parse { path: path.to_path_buf(), source })
        .context("parse config")
}

/// 若配置文件不存在, 复制内嵌模板并创建目录。
fn ensure_template(path: &Path) -> Result<()> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)
            .with_context(|| format!("create config dir {}", parent.display()))?;
    }
    let template = include_str!("template.toml");
    fs::write(path, template)
        .with_context(|| format!("write config template {}", path.display()))?;
    Ok(())
}

/// 配置校验: 检查非法值/越界, 返回首个错误描述。
pub fn validate(config: &AppConfig) -> std::result::Result<(), String> {
    if config.update.max_threads == 0 {
        return Err("update.max_threads 必须 >= 1".into());
    }
    if config.update.chunk_size == 0 {
        return Err("update.chunk_size 必须 >= 1".into());
    }
    if config.update.connect_timeout_secs == 0 {
        return Err("update.connect_timeout_secs 必须 >= 1".into());
    }
    if config.update.retry_count == 0 {
        return Err("update.retry_count 必须 >= 1".into());
    }
    if config.repair.backoff_multiplier < 1.0 {
        return Err("repair.backoff_multiplier 必须 >= 1.0".into());
    }
    if config.repair.grace_period_secs == 0 {
        return Err("repair.grace_period_secs 必须 >= 1".into());
    }
    if config.logging.retention_days == 0 {
        return Err("logging.retention_days 必须 >= 1".into());
    }
    match config.launch.pre_launch.as_str() {
        "prompt" | "notify" | "auto" | "off" => {}
        other => {
            return Err(format!("launch.pre_launch 非法值: {other} (应为 prompt/notify/auto/off)"));
        }
    }
    match config.update.strategy.as_str() {
        "auto" | "native-only" | "github-only" | "mirror-first" => {}
        other => {
            return Err(format!(
                "update.strategy 非法值: {other} (应为 auto/native-only/github-only/mirror-first)"
            ));
        }
    }
    match config.backend.backend.as_str() {
        "deepseek" | "anthropic" | "openai" | "custom" => {}
        other => {
            return Err(format!(
                "backend.backend 非法值: {other} (应为 deepseek/anthropic/openai/custom)"
            ));
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write;

    fn write_cfg(dir: &Path, content: &str) -> PathBuf {
        let p = dir.join("config.toml");
        let mut f = fs::File::create(&p).unwrap();
        f.write_all(content.as_bytes()).unwrap();
        p
    }

    #[test]
    fn load_without_file_uses_defaults() {
        let dir = tempfile::tempdir().unwrap();
        let opts = LoadOptions {
            config_path: Some(dir.path().join("nonexistent.toml")),
            create_if_missing: false,
            ..LoadOptions::new()
        };
        let cfg = load_config(&opts).unwrap();
        assert_eq!(cfg.backend.backend, "deepseek");
        assert_eq!(cfg.update.max_threads, 8);
    }

    #[test]
    fn create_template_on_first_run() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("config.toml");
        let opts = LoadOptions { config_path: Some(path.clone()), ..LoadOptions::new() };
        let _cfg = load_config(&opts).unwrap();
        assert!(path.exists());
        let content = fs::read_to_string(&path).unwrap();
        assert!(content.contains("[i18n]"));
    }

    #[test]
    fn parse_valid_toml_overrides_defaults() {
        let dir = tempfile::tempdir().unwrap();
        let path = write_cfg(
            dir.path(),
            "[update]\nmax_threads = 16\n[backend]\nbackend = \"anthropic\"\n",
        );
        let cfg = parse_config_file(&path).unwrap();
        assert_eq!(cfg.update.max_threads, 16);
        assert_eq!(cfg.backend.backend, "anthropic");
        assert_eq!(cfg.update.chunk_size, 8 * 1024 * 1024);
    }

    #[test]
    fn invalid_toml_reports_error() {
        let dir = tempfile::tempdir().unwrap();
        let path = write_cfg(dir.path(), "not valid toml [[[");
        let err = parse_config_file(&path);
        assert!(err.is_err());
    }

    #[test]
    fn validation_rejects_zero_threads() {
        let dir = tempfile::tempdir().unwrap();
        let path = write_cfg(dir.path(), "[update]\nmax_threads = 0\n");
        let cfg = parse_config_file(&path).unwrap();
        assert!(validate(&cfg).is_err());
    }

    #[test]
    fn logging_and_launch_fields_parsed() {
        let dir = tempfile::tempdir().unwrap();
        let path = write_cfg(
            dir.path(),
            "[logging]
level = \"trace\"
[launch]
separate_window = true
",
        );
        let cfg = parse_config_file(&path).unwrap();
        assert_eq!(cfg.logging.level, "trace");
        assert!(cfg.launch.separate_window);
    }

    #[test]
    fn validation_rejects_bad_pre_launch() {
        let dir = tempfile::tempdir().unwrap();
        let path = write_cfg(dir.path(), "[launch]\npre_launch = \"bogus\"\n");
        let cfg = parse_config_file(&path).unwrap();
        assert!(validate(&cfg).is_err());
    }
}
