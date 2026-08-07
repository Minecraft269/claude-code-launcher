//! 启动前检查: 二进制健康、CC 路径解析。

use crate::config::AppConfig;
use crate::util::paths;
use std::path::PathBuf;

/// 二进制健康状态。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PreflightStatus {
    Ok,
    Missing,
    TooSmall,
    Unhealthy,
}

/// 启动前检查结果。
#[derive(Debug, Clone)]
pub struct PreflightResult {
    pub exe: PathBuf,
    pub status: PreflightStatus,
    pub version: Option<String>,
}

/// 解析 CC 可执行文件路径 (配置 > 自动探测)。
pub fn resolve_exe(config: &AppConfig) -> PathBuf {
    if let Some(p) = &config.paths.cc_exe
        && !p.is_empty()
    {
        let resolved = paths::resolve_path(p);
        if resolved.exists() {
            return resolved;
        }
    }
    auto_detect_exe()
}

/// 自动探测 CC 可执行文件: 常见安装位置 + PATH。
fn auto_detect_exe() -> PathBuf {
    let root = paths::app_root();
    let platform = crate::config::schema::Platform::current();
    let main_dir = root.join("claude-code-main");
    let candidates: Vec<PathBuf> = match platform {
        crate::config::schema::Platform::Windows => {
            vec![main_dir.join("claude.exe"), root.join("claude.exe")]
        }
        _ => vec![main_dir.join("claude"), root.join("claude")],
    };
    for c in candidates {
        if c.exists() {
            return c;
        }
    }
    if let Ok(found) = which::which("claude") {
        return found;
    }
    if platform == crate::config::schema::Platform::Windows {
        main_dir.join("claude.exe")
    } else {
        main_dir.join("claude")
    }
}

/// 二进制健康检查: 存在 + 大小 > 1MB + --version 可运行。
pub fn check_binary_health(exe: &std::path::Path) -> PreflightStatus {
    if !exe.exists() {
        return PreflightStatus::Missing;
    }
    let Ok(meta) = std::fs::metadata(exe) else {
        return PreflightStatus::Unhealthy;
    };
    if meta.len() < 1024 * 1024 {
        return PreflightStatus::TooSmall;
    }
    let output = std::process::Command::new(exe)
        .arg("--version")
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .status();
    match output {
        Ok(status) if status.success() => PreflightStatus::Ok,
        _ => PreflightStatus::Unhealthy,
    }
}

/// 执行完整启动前检查 (解析路径 + 健康检查 + 版本探测)。
pub fn run_preflight(config: &AppConfig) -> PreflightResult {
    let exe = resolve_exe(config);
    let status = check_binary_health(&exe);
    let version = if status == PreflightStatus::Ok { get_version(&exe) } else { None };
    PreflightResult { exe, status, version }
}

/// 获取 CC 版本 (通过 --version 输出解析)。
pub fn get_version(exe: &std::path::Path) -> Option<String> {
    let out = std::process::Command::new(exe).arg("--version").output().ok()?;
    let text = String::from_utf8_lossy(&out.stdout).to_string();
    crate::util::version::Version::extract(&text).map(|v| v.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn resolve_uses_config() {
        let mut cfg = AppConfig::default();
        cfg.paths.cc_exe = Some("${EXE_DIR}/__nonexistent__.exe".to_string());
        let _ = resolve_exe(&cfg);
    }

    #[test]
    fn missing_binary_reports_missing() {
        let p = std::path::Path::new("Z:/definitely/not/here/claude.exe");
        assert_eq!(check_binary_health(p), PreflightStatus::Missing);
    }
}
