//! 版本清单: 已安装 CC 版本历史 (带时间戳), 支持回滚。

use anyhow::{Context, Result};
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};

/// 单个版本条目。
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct VersionEntry {
    /// 版本号。
    pub version: String,
    /// 安装时间 (ISO 8601)。
    pub installed_at: DateTime<Utc>,
    /// 备份的可执行文件路径。
    pub binary_path: PathBuf,
}

/// 版本清单 (TOML 持久化)。
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct VersionManifest {
    /// 当前版本。
    pub current: String,
    /// 历史版本列表 (新→旧排序)。
    pub history: Vec<VersionEntry>,
}

impl VersionManifest {
    /// 从文件加载; 不存在时返回空清单。
    pub fn load(path: &Path) -> Result<Self> {
        if !path.exists() {
            return Ok(Self::default());
        }
        let content = std::fs::read_to_string(path)
            .with_context(|| format!("read manifest {}", path.display()))?;
        Ok(toml::from_str(&content).unwrap_or_default())
    }

    /// 保存到文件 (原子写入)。
    pub fn save(&self, path: &Path) -> Result<()> {
        let content = toml::to_string(self)?;
        crate::util::fs::atomic_write_str(path, &content)
            .with_context(|| format!("write manifest {}", path.display()))
    }

    /// 记录一个新版本为当前, 并将旧当前版本加入历史。
    pub fn record_install(&mut self, new_version: &str, old_binary: &Path) {
        if !self.current.is_empty() && !self.current.eq_ignore_ascii_case(new_version) {
            self.history.insert(
                0,
                VersionEntry {
                    version: self.current.clone(),
                    installed_at: Utc::now(),
                    binary_path: old_binary.to_path_buf(),
                },
            );
        }
        self.current = new_version.to_string();
    }

    /// 获取上一个版本 (最新的历史条目)。
    pub fn previous(&self) -> Option<&VersionEntry> {
        self.history.first()
    }

    /// 修剪历史, 只保留最近的 N 个条目。
    pub fn prune(&mut self, keep: usize) {
        if self.history.len() > keep {
            self.history.truncate(keep);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn record_and_previous() {
        let mut m = VersionManifest::default();
        let exe = std::path::Path::new("D:/claude/claude.exe");
        m.record_install("2.1.5", exe);
        assert_eq!(m.current, "2.1.5");
        m.record_install("2.1.6", exe);
        assert_eq!(m.current, "2.1.6");
        assert_eq!(m.previous().unwrap().version, "2.1.5");
    }

    #[test]
    fn save_load_roundtrip() {
        let dir = tempfile::tempdir().unwrap();
        let p = dir.path().join("manifest.toml");
        let mut m = VersionManifest::default();
        m.record_install("2.1.5", std::path::Path::new("x"));
        m.save(&p).unwrap();
        let loaded = VersionManifest::load(&p).unwrap();
        assert_eq!(loaded.current, "2.1.5");
    }

    #[test]
    fn load_missing_is_empty() {
        let m = VersionManifest::load(Path::new("Z:/nonexistent.toml")).unwrap();
        assert!(m.current.is_empty());
    }

    #[test]
    fn prune_limits_history() {
        let mut m = VersionManifest::default();
        let exe = std::path::Path::new("x");
        for v in ["1.0.0", "1.0.1", "1.0.2", "1.0.3", "1.0.4"] {
            m.record_install(v, exe);
        }
        m.prune(2);
        assert!(m.history.len() <= 2);
    }
}
