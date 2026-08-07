//! SHA-256 校验: 本地文件哈希 + 从远端获取期望哈希。

use anyhow::{Context, Result};
use sha2::{Digest, Sha256};
use std::io::Read;
use std::path::Path;

/// 计算文件 SHA-256 十六进制。
pub fn sha256_file(path: &Path) -> Result<String> {
    let mut f = std::fs::File::open(path).with_context(|| format!("open {}", path.display()))?;
    let mut hasher = Sha256::new();
    let mut buf = [0u8; 64 * 1024];
    loop {
        let n = f.read(&mut buf).context("read file for hashing")?;
        if n == 0 {
            break;
        }
        hasher.update(&buf[..n]);
    }
    Ok(hex::encode(hasher.finalize()))
}

/// 校验文件 SHA-256 是否匹配期望值。
pub fn verify_sha256(path: &Path, expected: &str) -> Result<()> {
    let actual = sha256_file(path)?;
    if !actual.eq_ignore_ascii_case(expected.trim()) {
        anyhow::bail!("SHA-256 不匹配: 期望 {expected}, 实际 {actual}");
    }
    Ok(())
}

/// 从远端获取期望哈希 (URL 直接返回哈希内容)。
pub async fn fetch_expected_hash(url: &str, timeout_secs: u64) -> Result<String> {
    let client = reqwest::Client::builder()
        .timeout(std::time::Duration::from_secs(timeout_secs.max(1)))
        .user_agent("cc-launcher/0.1")
        .build()
        .context("build http client")?;
    let resp = client.get(url).send().await.context("fetch expected hash")?;
    let status = resp.status();
    if !status.is_success() {
        anyhow::bail!("获取哈希 HTTP {status}");
    }
    let text = resp.text().await.context("read hash body")?;
    let hash = text.split_whitespace().next().context("empty hash response")?;
    Ok(hash.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write;

    #[test]
    fn sha256_matches_known() {
        let dir = tempfile::tempdir().unwrap();
        let f = dir.path().join("a.txt");
        let mut file = std::fs::File::create(&f).unwrap();
        file.write_all(b"hello").unwrap();
        drop(file);
        let hash = sha256_file(&f).unwrap();
        assert_eq!(hash, "2cf24dba5fb0a30e26e83b2ac5b9e29e1b161e5c1fa7425e73043362938b9824");
    }

    #[test]
    fn verify_ok_and_fail() {
        let dir = tempfile::tempdir().unwrap();
        let f = dir.path().join("b.bin");
        std::fs::write(&f, b"data").unwrap();
        let good = sha256_file(&f).unwrap();
        assert!(verify_sha256(&f, &good).is_ok());
        assert!(
            verify_sha256(&f, "0000000000000000000000000000000000000000000000000000000000000000")
                .is_err()
        );
    }
}
