//! 安装替换: 解压 zip → 备份 → 替换 → 健康校验 → 恢复。

use anyhow::{Context, Result};
use std::path::Path;

/// 安装新 CC 二进制: 解压 zip 到主目录, 备份原二进制, 校验健康。
///
/// 失败时恢复原版本。
pub fn install_zip(zip_path: &Path, main_dir: &Path, exe_path: &Path) -> Result<()> {
    // 1. 打开 zip
    let file = std::fs::File::open(zip_path).context("open zip file")?;
    let mut archive = zip::ZipArchive::new(file).context("read zip archive")?;

    if archive.is_empty() {
        anyhow::bail!("zip 为空");
    }

    // 2. 备份原可执行文件
    let backup = crate::util::fs::backup(exe_path)
        .context("backup current executable")?
        .ok_or_else(|| anyhow::anyhow!("当前可执行文件不存在: {}", exe_path.display()))?;

    // 3. 解压
    let extract_result = extract_zip_into(&mut archive, main_dir);
    if let Err(e) = extract_result {
        let _ = crate::util::fs::restore(&backup, exe_path);
        let _ = crate::util::fs::remove_if_exists(&backup);
        return Err(e.context("extract failed, restored backup"));
    }

    // 4. 健康校验
    let status = crate::launch::preflight::check_binary_health(exe_path);
    if status != crate::launch::preflight::PreflightStatus::Ok {
        let _ = crate::util::fs::restore(&backup, exe_path);
        let _ = crate::util::fs::remove_if_exists(&backup);
        anyhow::bail!("新二进制不健康 (status: {status:?}), 已恢复原版本");
    }

    // 5. 清理备份
    let _ = crate::util::fs::remove_if_exists(&backup);
    Ok(())
}

/// 将 zip 全部条目解压到目标目录 (路径穿越保护)。
fn extract_zip_into(archive: &mut zip::ZipArchive<std::fs::File>, dest: &Path) -> Result<()> {
    std::fs::create_dir_all(dest).context("create dest dir")?;
    for i in 0..archive.len() {
        let mut entry = archive.by_index(i).context("read zip entry")?;
        let out_path = match entry.enclosed_name() {
            Some(p) => dest.join(p),
            None => continue,
        };
        if entry.is_dir() {
            std::fs::create_dir_all(&out_path).context("create entry dir")?;
        } else {
            if let Some(parent) = out_path.parent() {
                std::fs::create_dir_all(parent).context("create entry parent")?;
            }
            let mut out = std::fs::File::create(&out_path).context("create entry file")?;
            std::io::copy(&mut entry, &mut out).context("write entry")?;
        }
    }
    Ok(())
}

/// 仅检查 zip 可读性 (不实际安装)。用于 --file 校验。
pub fn validate_zip(zip_path: &Path) -> Result<()> {
    let file = std::fs::File::open(zip_path).context("open zip file")?;
    let archive = zip::ZipArchive::new(file).context("read zip archive")?;
    if archive.is_empty() {
        anyhow::bail!("zip 为空");
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write;

    #[test]
    fn validate_invalid_zip_fails() {
        let dir = tempfile::tempdir().unwrap();
        let f = dir.path().join("bad.zip");
        std::fs::write(&f, b"not a zip").unwrap();
        assert!(validate_zip(&f).is_err());
    }

    #[test]
    fn validate_valid_zip_ok() {
        let dir = tempfile::tempdir().unwrap();
        let f = dir.path().join("good.zip");
        let mut w = zip::ZipWriter::new(std::fs::File::create(&f).unwrap());
        let opts = zip::write::SimpleFileOptions::default();
        w.start_file("claude.txt", opts).unwrap();
        w.write_all(b"fake exe").unwrap();
        w.finish().unwrap();
        assert!(validate_zip(&f).is_ok());
    }
}
