//! 路径解析: 基于可执行文件位置推导 config/、logs/、CC 相关目录。
//!
//! 便携式部署要求 config/ 与 logs/ 紧邻二进制所在目录, 不依赖系统目录。

use std::env;
use std::path::{Path, PathBuf};

/// 程序自身所在目录 (即二进制文件所在目录)。
pub fn exe_dir() -> PathBuf {
    env::current_exe()
        .ok()
        .and_then(|p| p.parent().map(|p| p.to_path_buf()))
        .unwrap_or_else(|| env::current_dir().unwrap_or_else(|_| PathBuf::from(".")))
}

/// 程序根目录。
///
/// 向上查找第一个包含 `Cargo.toml` (开发) 或 `config/` (部署) 的目录,
/// 使 `config/`、`logs/` 在开发时落在项目根, 部署时落在应用目录。
pub fn app_root() -> PathBuf {
    let mut dir = exe_dir();
    for _ in 0..5 {
        if dir.join("Cargo.toml").exists() || dir.join("config").exists() {
            return dir;
        }
        match dir.parent() {
            Some(parent) => dir = parent.to_path_buf(),
            None => break,
        }
    }
    exe_dir().parent().map(Path::to_path_buf).unwrap_or_else(exe_dir)
}

/// 配置目录: `<app_root>/config`。
pub fn config_dir() -> PathBuf {
    app_root().join("config")
}

/// 日志目录: `<app_root>/logs`。
pub fn logs_dir() -> PathBuf {
    app_root().join("logs")
}

/// 用户配置文件路径: `<config_dir>/config.toml`。
pub fn config_file() -> PathBuf {
    config_dir().join("config.toml")
}

/// 展开 `${VAR}` / `${HOME}` 等模板变量。
///
/// 支持的内置占位符:
/// - `${EXE_DIR}`  二进制所在目录
/// - `${APP_ROOT}` 程序根目录
/// - `${HOME}`     用户主目录
/// - 其余 `${X}` 从当前进程环境变量读取, 缺失则保留原样。
pub fn expand_template(template: &str) -> String {
    let re = regex::Regex::new(r"\$\{([^}]+)\}").expect("static template regex");
    re.replace_all(template, |caps: &regex::Captures| {
        let name = &caps[1];
        match name {
            "EXE_DIR" => exe_dir().to_string_lossy().to_string(),
            "APP_ROOT" => app_root().to_string_lossy().to_string(),
            "HOME" | "USERPROFILE" => env::var("HOME")
                .or_else(|_| env::var("USERPROFILE"))
                .unwrap_or_else(|_| name.to_string()),
            other => env::var(other).unwrap_or_else(|_| format!("${{{other}}}")),
        }
    })
    .to_string()
}

/// 将路径字符串展开模板后解析为 PathBuf。
pub fn resolve_path(template: &str) -> PathBuf {
    PathBuf::from(expand_template(template))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn exe_dir_is_absolute() {
        assert!(exe_dir().is_absolute());
    }

    #[test]
    fn config_dir_is_under_app_root() {
        assert!(config_dir().starts_with(app_root()));
    }

    #[test]
    fn expand_known_vars() {
        assert!(!expand_template("${EXE_DIR}/x").is_empty());
        assert!(!expand_template("${APP_ROOT}/y").is_empty());
    }

    #[test]
    fn expand_unknown_var_preserved() {
        let out = expand_template("${NO_SUCH_VAR_XYZ}/p");
        assert!(out.contains("NO_SUCH_VAR_XYZ"));
    }
}
