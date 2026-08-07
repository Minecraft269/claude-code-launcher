//! 更新源解析: CC 自更新 / GitHub Releases / 加速通道。

use crate::config::{AppConfig, Platform};
use crate::util::version::Version;
use anyhow::{Context, Result};
use std::time::Duration;

/// 更新源类型。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum UpdateSource {
    /// CC 自更新 (`claude install`)。
    Native,
    /// GitHub Releases 直链。
    Github,
    /// 加速通道 (代理/镜像)。
    Mirror,
}

/// 根据策略解析要尝试的更新源顺序。
pub fn resolve_update_sources(config: &AppConfig) -> Vec<UpdateSource> {
    match config.update.strategy.as_str() {
        "native-only" => vec![UpdateSource::Native],
        "github-only" => vec![UpdateSource::Github],
        "mirror-first" => vec![UpdateSource::Mirror, UpdateSource::Github],
        _ => vec![UpdateSource::Native, UpdateSource::Mirror, UpdateSource::Github],
    }
}

/// 查询 GitHub Releases 最新版本号。
pub async fn fetch_latest_version(config: &AppConfig) -> Result<String> {
    let url = &config.update.version_check_url;
    let client = reqwest::Client::builder()
        .timeout(Duration::from_secs(config.update.connect_timeout_secs.max(1)))
        .user_agent("cc-launcher/0.1")
        .build()
        .context("build http client")?;
    let resp = client.get(url).send().await.context("request latest version")?;
    let status = resp.status();
    if !status.is_success() {
        anyhow::bail!("版本检查 HTTP {status}");
    }
    let json: serde_json::Value = resp.json().await.context("parse release json")?;
    let tag =
        json.get("tag_name").and_then(|t| t.as_str()).context("missing tag_name in response")?;
    let v = Version::parse(tag).context("parse version tag")?;
    Ok(v.to_string())
}

/// 构建某版本 + 某平台的下载 URL (用模板 + 通道前缀)。
pub fn build_download_url(
    config: &AppConfig,
    base: &str,
    version: &str,
    platform: Platform,
) -> String {
    let asset = platform.default_asset_name();
    let template = config.update.download_url_template.clone();
    let url = template.replace("${version}", version).replace("${asset}", asset);
    if base.is_empty() { url } else { format!("{base}/{url}") }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn strategy_resolution() {
        let mut cfg = AppConfig::default();
        cfg.update.strategy = "native-only".to_string();
        assert_eq!(resolve_update_sources(&cfg), vec![UpdateSource::Native]);
        cfg.update.strategy = "github-only".to_string();
        assert_eq!(resolve_update_sources(&cfg), vec![UpdateSource::Github]);
        cfg.update.strategy = "mirror-first".to_string();
        assert_eq!(resolve_update_sources(&cfg), vec![UpdateSource::Mirror, UpdateSource::Github]);
        cfg.update.strategy = "auto".to_string();
        assert_eq!(
            resolve_update_sources(&cfg),
            vec![UpdateSource::Native, UpdateSource::Mirror, UpdateSource::Github]
        );
    }

    #[test]
    fn url_template_substitution() {
        let mut cfg = AppConfig::default();
        cfg.update.download_url_template =
            "https://github.com/x/y/releases/download/v${version}/${asset}".to_string();
        let url = build_download_url(&cfg, "", "2.1.5", Platform::Windows);
        assert!(url.contains("v2.1.5"));
        assert!(url.contains("claude-win32-x64.zip"));
    }

    #[test]
    fn channel_prefix_prepended() {
        let mut cfg = AppConfig::default();
        cfg.update.download_url_template =
            "https://github.com/x/y/releases/download/v${version}/${asset}".to_string();
        let url = build_download_url(&cfg, "https://gh.proxy", "2.1.5", Platform::Windows);
        assert!(url.starts_with("https://gh.proxy/"));
    }
}
