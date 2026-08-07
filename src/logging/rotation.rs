//! 日志轮转: 删除超过 N 天的旧日志文件。

use crate::util::paths;
use std::fs;
use std::time::{Duration, SystemTime};

/// 删除 logs/ 目录下超过 `retention_days` 天的 `cc-launcher-*.log` 文件。
pub fn rotate_old_logs(retention_days: u32) {
    if retention_days == 0 {
        return;
    }
    let dir = paths::logs_dir();
    let cutoff = SystemTime::now() - Duration::from_secs(u64::from(retention_days) * 86400);
    let Ok(entries) = fs::read_dir(&dir) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        let is_log = path
            .file_name()
            .and_then(|n| n.to_str())
            .map(|n| n.starts_with("cc-launcher-") && n.ends_with(".log"))
            .unwrap_or(false);
        if !is_log {
            continue;
        }
        let modified =
            entry.metadata().and_then(|m| m.modified()).unwrap_or(SystemTime::UNIX_EPOCH);
        if modified < cutoff {
            let _ = fs::remove_file(&path);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn zero_retention_is_noop() {
        rotate_old_logs(0);
    }

    #[test]
    fn missing_dir_is_noop() {
        rotate_old_logs(30);
    }
}
