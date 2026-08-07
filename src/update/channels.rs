//! 下载通道: 环境检测排序 + 回退。

use crate::config::AppConfig;

/// 下载通道 (含排序后的顺序信息)。
#[derive(Debug, Clone)]
pub struct Channel {
    /// 代理/镜像 URL。空 = 直连。
    pub url: String,
    /// 标签 (用于环境匹配)。
    pub tags: Vec<String>,
    /// 配置优先级 (越小越先)。
    pub priority: u32,
    /// 环境检测匹配得分 (越高越优先)。
    pub geo_score: u32,
}

/// 按环境检测对配置通道排序, 并始终追加直连兜底。
///
/// 匹配规则:
/// - `geo.force_tag` 非空时只保留带该标签的通道。
/// - 否则根据系统 locale/时区检测地区, 匹配 `cn-optimized` 等标签。
/// - 排序: geo_score 降序 → priority 升序。
pub fn geo_rank_channels(config: &AppConfig) -> Vec<Channel> {
    let region = detect_region(&config.geo.force_tag);

    let mut channels: Vec<Channel> = config
        .channels
        .iter()
        .filter(|c| region.is_empty() || c.tags.iter().any(|t| t == &region))
        .map(|c| {
            let geo_score = if region.is_empty() { 0 } else { 1 };
            Channel { url: c.url.clone(), tags: c.tags.clone(), priority: c.priority, geo_score }
        })
        .collect();

    channels.sort_by(|a, b| b.geo_score.cmp(&a.geo_score).then(a.priority.cmp(&b.priority)));

    let has_direct = channels.iter().any(|c| c.url.is_empty());
    if !has_direct {
        channels.push(Channel {
            url: String::new(),
            tags: vec!["global".to_string()],
            priority: u32::MAX,
            geo_score: 0,
        });
    }
    channels
}

/// 检测地区标签: force_tag 优先, 否则从 locale/时区推导。
fn detect_region(force_tag: &str) -> String {
    if !force_tag.is_empty() {
        return force_tag.to_string();
    }
    for var in ["LC_ALL", "LC_MESSAGES", "LANG"] {
        if let Ok(v) = std::env::var(var) {
            let lower = v.to_ascii_lowercase();
            if lower.contains("zh") || lower.contains("cn") {
                return "cn-optimized".to_string();
            }
        }
    }
    #[cfg(target_os = "windows")]
    {
        use std::os::windows::process::CommandExt;
        use std::process::Command;
        if let Ok(out) = Command::new("powershell")
            .args([
                "-NoProfile",
                "-Command",
                "[System.Globalization.CultureInfo]::CurrentUICulture.Name",
            ])
            .creation_flags(0x08000000)
            .output()
        {
            let s = String::from_utf8_lossy(&out.stdout).to_ascii_lowercase();
            if s.contains("zh") || s.contains("cn") {
                return "cn-optimized".to_string();
            }
        }
    }
    String::new()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::ChannelConfig;

    fn cfg_with_channels() -> AppConfig {
        AppConfig {
            channels: vec![
                ChannelConfig {
                    url: "https://gh.jasonzeng.dev".to_string(),
                    tags: vec!["cn-optimized".to_string()],
                    priority: 1,
                },
                ChannelConfig {
                    url: "".to_string(),
                    tags: vec!["global".to_string()],
                    priority: 99,
                },
            ],
            ..Default::default()
        }
    }

    #[test]
    fn force_tag_filters_channels() {
        let mut cfg = cfg_with_channels();
        cfg.geo.force_tag = "global".to_string();
        let ranked = geo_rank_channels(&cfg);
        assert_eq!(ranked.len(), 1);
        assert_eq!(ranked[0].url, "");
    }

    #[test]
    fn direct_fallback_appended() {
        let cfg = AppConfig {
            channels: vec![ChannelConfig {
                url: "https://gh.proxy".to_string(),
                tags: vec!["global".to_string()],
                priority: 1,
            }],
            ..Default::default()
        };
        let ranked = geo_rank_channels(&cfg);
        assert!(ranked.iter().any(|c| c.url.is_empty()));
    }

    #[test]
    fn empty_config_yields_direct_only() {
        let cfg = AppConfig::default();
        let ranked = geo_rank_channels(&cfg);
        assert_eq!(ranked.len(), 1);
        assert_eq!(ranked[0].url, "");
    }
}
