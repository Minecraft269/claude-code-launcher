//! tracing 初始化: 每次运行创建新日志文件, 格式 `[时间] [级别] [模块] 消息`。

use crate::util::paths;
use anyhow::{Context, Result};
use std::fs;
use std::io::IsTerminal;
use std::path::PathBuf;
use std::str::FromStr;
use tracing_subscriber::filter::LevelFilter;
use tracing_subscriber::fmt;
use tracing_subscriber::fmt::format::FmtSpan;
use tracing_subscriber::layer::{Layer, SubscriberExt};
use tracing_subscriber::util::SubscriberInitExt;

use super::rotation;

/// 日志初始化选项。
#[derive(Debug, Clone)]
pub struct LoggingOptions {
    /// 日志级别: trace/debug/info/warn/error。
    pub level: String,
    /// 是否写入文件。
    pub file_enabled: bool,
    /// 是否控制台输出。
    pub console_enabled: bool,
    /// 日志保留天数 (自动轮转)。
    pub retention_days: u32,
}

impl Default for LoggingOptions {
    fn default() -> Self {
        Self { level: "info".into(), file_enabled: true, console_enabled: true, retention_days: 30 }
    }
}

/// 当前会话的日志文件路径。
static CURRENT_LOG: std::sync::OnceLock<PathBuf> = std::sync::OnceLock::new();

/// 初始化日志系统。
pub fn init_logging(opts: &LoggingOptions) -> Result<PathBuf> {
    // 显式级别过滤 (LevelFilter), 应用到每个 fmt layer 上。
    // 注意: EnvFilter 作为 Vec 中普通 layer 不会过滤兄弟 fmt layer, 故用 with_filter。
    let level_filter =
        LevelFilter::from_str(&resolve_level(&opts.level)).unwrap_or(LevelFilter::INFO);

    let mut layers: Vec<Box<dyn Layer<tracing_subscriber::registry::Registry> + Send + Sync>> =
        Vec::new();

    if opts.console_enabled {
        let console = fmt::layer()
            .with_ansi(std::io::stderr().is_terminal())
            .with_target(false)
            .with_writer(std::io::stderr)
            .with_filter(level_filter)
            .boxed();
        layers.push(console);
    }

    let log_path = if opts.file_enabled {
        let path = create_log_file()?;
        let file_path = path.clone();
        let file_layer = fmt::layer()
            .with_ansi(false)
            .with_target(false)
            .with_writer(move || {
                fs::File::options().append(true).open(&file_path).expect("open log file")
            })
            .with_span_events(FmtSpan::NEW | FmtSpan::CLOSE)
            .with_filter(level_filter)
            .boxed();
        layers.push(file_layer);
        Some(path)
    } else {
        None
    };

    tracing_subscriber::registry().with(layers).try_init().context("init tracing subscriber")?;

    if opts.file_enabled {
        rotation::rotate_old_logs(opts.retention_days);
    }

    if let Some(p) = &log_path {
        let _ = CURRENT_LOG.set(p.clone());
    }

    Ok(log_path.unwrap_or_default())
}

/// 当前日志文件路径 (若已启用文件日志)。
pub fn current_log_path() -> Option<PathBuf> {
    CURRENT_LOG.get().cloned()
}

/// 创建本次运行的日志文件: `logs/cc-launcher-YYYY-MM-DDTHH-mm-ss.log`。
fn create_log_file() -> Result<PathBuf> {
    let dir = paths::logs_dir();
    fs::create_dir_all(&dir).context("create logs dir")?;
    let stamp = chrono::Local::now().format("%Y-%m-%dT%H-%M-%S");
    let path = dir.join(format!("cc-launcher-{stamp}.log"));
    fs::write(&path, "")?;
    Ok(path)
}

/// 将配置的级别名解析为 EnvFilter 支持的 directive。
fn resolve_level(level: &str) -> String {
    match level.to_ascii_lowercase().as_str() {
        "trace" => "trace".to_string(),
        "debug" => "debug".to_string(),
        "warn" => "warn".to_string(),
        "error" => "error".to_string(),
        _ => "info".to_string(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn level_resolution() {
        assert_eq!(resolve_level("info"), "info");
        assert_eq!(resolve_level("DEBUG"), "debug");
        assert_eq!(resolve_level("trace"), "trace");
        assert_eq!(resolve_level("bogus"), "info");
    }

    #[test]
    fn log_filename_format() {
        let stamp = chrono::Local::now().format("%Y-%m-%dT%H-%M-%S");
        let name = format!("cc-launcher-{stamp}.log");
        assert!(name.starts_with("cc-launcher-"));
        assert!(name.ends_with(".log"));
    }
}
