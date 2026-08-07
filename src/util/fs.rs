//! 文件系统辅助: 原子写入、备份恢复。

use anyhow::{Context, Result};
use std::fs;
use std::path::{Path, PathBuf};

/// 原子写入文件: 先写临时文件, 再 rename 替换, 避免写一半崩溃留下损坏文件。
pub fn atomic_write(path: &Path, contents: &[u8]) -> Result<()> {
    let parent = path.parent().context("path has no parent")?;
    fs::create_dir_all(parent).context("create parent dir")?;
    let tmp = parent.join(format!(
        ".{}.tmp-{}",
        path.file_name().and_then(|n| n.to_str()).unwrap_or("file"),
        std::process::id()
    ));
    fs::write(&tmp, contents).context("write temp file")?;
    fs::rename(&tmp, path).context("rename temp file to target")?;
    Ok(())
}

/// 原子写入文本文件。
pub fn atomic_write_str(path: &Path, contents: &str) -> Result<()> {
    atomic_write(path, contents.as_bytes())
}

/// 创建带时间戳的备份: `<path>.bak-<YYYYMMDD-HHMMSS>`。
pub fn backup(path: &Path) -> Result<Option<PathBuf>> {
    if !path.exists() {
        return Ok(None);
    }
    let stamp = chrono::Local::now().format("%Y%m%d-%H%M%S");
    let backup_path = path.with_extension(format!(
        "{}.bak-{}",
        path.extension().and_then(|e| e.to_str()).unwrap_or("bin"),
        stamp
    ));
    fs::copy(path, &backup_path).context("copy file to backup")?;
    Ok(Some(backup_path))
}

/// 从备份恢复文件到目标位置。
pub fn restore(backup: &Path, target: &Path) -> Result<()> {
    if let Some(parent) = target.parent() {
        fs::create_dir_all(parent).context("create target parent dir")?;
    }
    fs::copy(backup, target).context("copy backup to target")?;
    Ok(())
}

/// 安全删除文件: 不存在时静默成功。
pub fn remove_if_exists(path: &Path) -> Result<()> {
    match fs::remove_file(path) {
        Ok(()) => Ok(()),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(()),
        Err(e) => Err(e).context("remove file"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn atomic_write_roundtrip() {
        let dir = tempfile::tempdir().unwrap();
        let f = dir.path().join("a.txt");
        atomic_write_str(&f, "hello").unwrap();
        assert_eq!(fs::read_to_string(&f).unwrap(), "hello");
    }

    #[test]
    fn backup_and_restore() {
        let dir = tempfile::tempdir().unwrap();
        let f = dir.path().join("x.bin");
        fs::write(&f, b"orig").unwrap();
        let bak = backup(&f).unwrap().unwrap();
        fs::write(&f, b"new").unwrap();
        restore(&bak, &f).unwrap();
        assert_eq!(fs::read(&f).unwrap(), b"orig");
    }

    #[test]
    fn remove_missing_is_ok() {
        let dir = tempfile::tempdir().unwrap();
        remove_if_exists(&dir.path().join("nope.txt")).unwrap();
    }
}
