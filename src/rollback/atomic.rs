//! 原子回滚: 替换失败时恢复原版本。

use anyhow::{Context, Result};
use std::path::Path;

/// 原子替换可执行文件。
///
/// 流程: 备份当前 → 写入新文件 → 校验 → 删除备份。
/// 任一步失败 → 从备份恢复当前。
pub fn atomic_swap(
    current: &Path,
    new_content: &[u8],
    verify: impl FnOnce(&Path) -> bool,
) -> Result<()> {
    let had_backup = current.exists();
    let backup = if had_backup {
        let bak = current.with_extension("previous");
        std::fs::copy(current, &bak).with_context(|| "备份当前可执行文件")?;
        Some(bak)
    } else {
        None
    };

    let write_result =
        crate::util::fs::atomic_write(current, new_content).with_context(|| "写入新可执行文件");
    if let Err(e) = write_result {
        restore(backup.as_deref(), current, had_backup)?;
        return Err(e);
    }

    if !verify(current) {
        restore(backup.as_deref(), current, had_backup)?;
        anyhow::bail!("新可执行文件校验失败, 已恢复原版本");
    }

    if let Some(bak) = backup {
        let _ = crate::util::fs::remove_if_exists(&bak);
    }
    Ok(())
}

/// 从备份恢复 (无备份且原文件不存在时, 删除当前)。
fn restore(backup: Option<&Path>, current: &Path, had_backup: bool) -> Result<()> {
    match backup {
        Some(bak) => crate::util::fs::restore(bak, current).context("恢复备份"),
        None if had_backup => Ok(()),
        None => crate::util::fs::remove_if_exists(current),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn successful_swap() {
        let dir = tempfile::tempdir().unwrap();
        let f = dir.path().join("bin.exe");
        std::fs::write(&f, b"old").unwrap();
        atomic_swap(&f, b"new", |p| p.metadata().map(|m| m.len() == 3).unwrap_or(false)).unwrap();
        assert_eq!(std::fs::read(&f).unwrap(), b"new");
        assert!(!f.with_extension("previous").exists());
    }

    #[test]
    fn verify_failure_restores() {
        let dir = tempfile::tempdir().unwrap();
        let f = dir.path().join("bin.exe");
        std::fs::write(&f, b"old-data").unwrap();
        let res = atomic_swap(&f, b"bad", |_| false);
        assert!(res.is_err());
        assert_eq!(std::fs::read(&f).unwrap(), b"old-data");
    }

    #[test]
    fn swap_when_missing_creates() {
        let dir = tempfile::tempdir().unwrap();
        let f = dir.path().join("new.exe");
        atomic_swap(&f, b"hello", |p| p.exists()).unwrap();
        assert_eq!(std::fs::read(&f).unwrap(), b"hello");
    }
}
