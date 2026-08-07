//! 配置结构定义 (serde 反序列化目标) 与内置默认值。

use serde::{Deserialize, Serialize};
use std::collections::HashMap;

/// 平台检测结果。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Platform {
    Windows,
    MacOs,
    Linux,
    Other,
}

impl Platform {
    /// 从编译目标推导当前平台。
    pub fn current() -> Self {
        #[cfg(target_os = "windows")]
        {
            Platform::Windows
        }
        #[cfg(target_os = "macos")]
        {
            Platform::MacOs
        }
        #[cfg(target_os = "linux")]
        {
            Platform::Linux
        }
        #[cfg(not(any(target_os = "windows", target_os = "macos", target_os = "linux")))]
        {
            Platform::Other
        }
    }

    /// 该平台对应的 GitHub Release 资源文件名 (内置默认, 可被配置覆盖)。
    pub fn default_asset_name(self) -> &'static str {
        match self {
            Platform::Windows => "claude-win32-x64.zip",
            Platform::MacOs => "claude-darwin-arm64.zip",
            Platform::Linux => "claude-linux-x64.tar.gz",
            Platform::Other => "claude",
        }
    }
}

/// 顶层应用配置。
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct AppConfig {
    #[serde(default)]
    pub i18n: I18nConfig,
    #[serde(default)]
    pub paths: PathsConfig,
    #[serde(default)]
    pub backend: BackendConfig,
    #[serde(default)]
    pub env: HashMap<String, String>,
    #[serde(default)]
    pub launch: LaunchConfig,
    #[serde(default)]
    pub update: UpdateConfig,
    #[serde(default)]
    pub channels: Vec<ChannelConfig>,
    #[serde(default)]
    pub geo: GeoConfig,
    #[serde(default)]
    pub repair: RepairConfig,
    #[serde(default)]
    pub logging: LoggingConfig,
    #[serde(default)]
    pub plugins: PluginsConfig,
    #[serde(default)]
    pub profiles: HashMap<String, ProfileConfig>,
}

/// 本地化配置。
#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct I18nConfig {
    /// `auto` 跟随系统 locale; 否则为语言代码 (zh-CN / en-US)。
    #[serde(default = "default_lang")]
    pub lang: String,
}

impl Default for I18nConfig {
    fn default() -> Self {
        Self { lang: default_lang() }
    }
}

fn default_lang() -> String {
    "auto".to_string()
}

/// 路径配置。
#[derive(Debug, Clone, Deserialize, Serialize, Default)]
pub struct PathsConfig {
    /// CC 可执行文件路径。空 = 自动查找。
    #[serde(default)]
    pub cc_exe: Option<String>,
    /// CC 配置目录 (settings.json 等)。
    #[serde(default)]
    pub config_dir: Option<String>,
    /// 插件目录。
    #[serde(default)]
    pub plugins_dir: Option<String>,
    /// Skills 目录。
    #[serde(default)]
    pub skills_dir: Option<String>,
    /// CC 主安装目录。
    #[serde(default)]
    pub main_dir: Option<String>,
}

/// 后端 API 配置。
#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct BackendConfig {
    /// deepseek | anthropic | openai | custom
    #[serde(default = "default_backend")]
    pub backend: String,
    /// API 基础 URL。空 = 使用该后端默认。
    #[serde(default)]
    pub base_url: Option<String>,
    /// API Key 来源: `env:VAR` | `file:path` | `keyring`。
    #[serde(default = "default_api_key_source")]
    pub api_key_source: String,
    #[serde(default)]
    pub models: ModelsConfig,
}

impl Default for BackendConfig {
    fn default() -> Self {
        Self {
            backend: default_backend(),
            base_url: None,
            api_key_source: default_api_key_source(),
            models: ModelsConfig::default(),
        }
    }
}

fn default_backend() -> String {
    "deepseek".to_string()
}

fn default_api_key_source() -> String {
    "env:DEEPSEEK_API_KEY".to_string()
}

/// 各 tier 的模型标识符。
#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct ModelsConfig {
    #[serde(default = "default_model")]
    pub default: String,
    #[serde(default = "default_model")]
    pub opus: String,
    #[serde(default = "default_model")]
    pub sonnet: String,
    #[serde(default = "default_haiku_model")]
    pub haiku: String,
    #[serde(default = "default_haiku_model")]
    pub subagent: String,
}

impl Default for ModelsConfig {
    fn default() -> Self {
        Self {
            default: default_model(),
            opus: default_model(),
            sonnet: default_model(),
            haiku: default_haiku_model(),
            subagent: default_haiku_model(),
        }
    }
}

fn default_model() -> String {
    "deepseek-v4-pro[1m]".to_string()
}

fn default_haiku_model() -> String {
    "deepseek-v4-flash[1m]".to_string()
}

/// 启动行为配置。
#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct LaunchConfig {
    /// prompt | notify | auto | off
    #[serde(default = "default_pre_launch")]
    pub pre_launch: String,
    /// 是否在新窗口运行 CC。
    #[serde(default)]
    pub separate_window: bool,
    /// notify 模式检查间隔 (小时)。
    #[serde(default = "default_check_interval")]
    pub check_interval_hours: u32,
}

impl Default for LaunchConfig {
    fn default() -> Self {
        Self {
            pre_launch: default_pre_launch(),
            separate_window: false,
            check_interval_hours: default_check_interval(),
        }
    }
}

fn default_pre_launch() -> String {
    "prompt".to_string()
}

fn default_check_interval() -> u32 {
    24
}

/// 更新系统配置。
#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct UpdateConfig {
    /// auto | native-only | github-only | mirror-first
    #[serde(default = "default_update_strategy")]
    pub strategy: String,
    /// 分块大小 (字节)。
    #[serde(default = "default_chunk_size")]
    pub chunk_size: u64,
    /// 并发下载线程数。
    #[serde(default = "default_max_threads")]
    pub max_threads: usize,
    /// 连接超时 (秒)。
    #[serde(default = "default_connect_timeout")]
    pub connect_timeout_secs: u64,
    /// 停滞超时 (秒)。
    #[serde(default = "default_stall_timeout")]
    pub stall_timeout_secs: u64,
    /// 总超时 (秒)。
    #[serde(default = "default_total_timeout")]
    pub total_timeout_secs: u64,
    /// 每分块重试次数。
    #[serde(default = "default_retry_count")]
    pub retry_count: u32,
    /// 跨通道重试基础延迟 (毫秒)。
    #[serde(default = "default_retry_delay")]
    pub retry_base_delay_ms: u64,
    /// 下载地址模板 (${version}, ${asset})。
    #[serde(default = "default_download_template")]
    pub download_url_template: String,
    /// 版本检查 API URL。
    #[serde(default = "default_version_check_url")]
    pub version_check_url: String,
    /// 保留的历史版本数 (回滚)。
    #[serde(default = "default_keep_versions")]
    pub keep_versions: usize,
}

impl Default for UpdateConfig {
    fn default() -> Self {
        Self {
            strategy: default_update_strategy(),
            chunk_size: default_chunk_size(),
            max_threads: default_max_threads(),
            connect_timeout_secs: default_connect_timeout(),
            stall_timeout_secs: default_stall_timeout(),
            total_timeout_secs: default_total_timeout(),
            retry_count: default_retry_count(),
            retry_base_delay_ms: default_retry_delay(),
            download_url_template: default_download_template(),
            version_check_url: default_version_check_url(),
            keep_versions: default_keep_versions(),
        }
    }
}

fn default_update_strategy() -> String {
    "auto".to_string()
}
fn default_chunk_size() -> u64 {
    8 * 1024 * 1024
}
fn default_max_threads() -> usize {
    8
}
fn default_connect_timeout() -> u64 {
    10
}
fn default_stall_timeout() -> u64 {
    20
}
fn default_total_timeout() -> u64 {
    600
}
fn default_retry_count() -> u32 {
    3
}
fn default_retry_delay() -> u64 {
    1000
}
fn default_download_template() -> String {
    "https://github.com/anthropics/claude-code/releases/download/v${version}/${asset}".to_string()
}
fn default_version_check_url() -> String {
    "https://api.github.com/repos/anthropics/claude-code/releases/latest".to_string()
}
fn default_keep_versions() -> usize {
    3
}

/// 下载通道配置。
#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct ChannelConfig {
    /// 代理/镜像 URL。空 = 直连。
    #[serde(default)]
    pub url: String,
    /// 环境检测匹配标签 (如 `cn-optimized`)。
    #[serde(default)]
    pub tags: Vec<String>,
    /// 优先级 (越小越先尝试)。
    #[serde(default)]
    pub priority: u32,
}

/// 环境检测配置。
#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct GeoConfig {
    /// 是否启用自动环境检测。
    #[serde(default = "default_true")]
    pub enabled: bool,
    /// 手动强制通道标签 (空 = 自动检测)。
    #[serde(default)]
    pub force_tag: String,
}

impl Default for GeoConfig {
    fn default() -> Self {
        Self { enabled: default_true(), force_tag: String::new() }
    }
}

fn default_true() -> bool {
    true
}

/// 修复系统配置。
#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct RepairConfig {
    /// 崩溃检测宽限期 (秒)。运行少于此时长退出 = 异常。
    #[serde(default = "default_grace_period")]
    pub grace_period_secs: u32,
    /// 最大自动修复重试次数。
    #[serde(default = "default_max_retries")]
    pub max_retries: u32,
    /// 指数退避乘数。
    #[serde(default = "default_backoff_multiplier")]
    pub backoff_multiplier: f64,
    /// 熔断器打开阈值 (连续失败次数)。
    #[serde(default = "default_circuit_threshold")]
    pub circuit_breaker_threshold: u32,
    /// 熔断器自动重置时间 (秒)。
    #[serde(default = "default_circuit_reset")]
    pub circuit_breaker_reset_secs: u64,
}

impl Default for RepairConfig {
    fn default() -> Self {
        Self {
            grace_period_secs: default_grace_period(),
            max_retries: default_max_retries(),
            backoff_multiplier: default_backoff_multiplier(),
            circuit_breaker_threshold: default_circuit_threshold(),
            circuit_breaker_reset_secs: default_circuit_reset(),
        }
    }
}

fn default_grace_period() -> u32 {
    5
}
fn default_max_retries() -> u32 {
    3
}
fn default_backoff_multiplier() -> f64 {
    2.0
}
fn default_circuit_threshold() -> u32 {
    5
}
fn default_circuit_reset() -> u64 {
    300
}

/// 日志系统配置。
#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct LoggingConfig {
    /// trace | debug | info | warn | error
    #[serde(default = "default_log_level")]
    pub level: String,
    /// 日志文件保留天数。
    #[serde(default = "default_retention_days")]
    pub retention_days: u32,
    /// 写入日志文件。
    #[serde(default = "default_true")]
    pub file_enabled: bool,
    /// 终端输出。
    #[serde(default = "default_true")]
    pub console_enabled: bool,
}

impl Default for LoggingConfig {
    fn default() -> Self {
        Self {
            level: default_log_level(),
            retention_days: default_retention_days(),
            file_enabled: default_true(),
            console_enabled: default_true(),
        }
    }
}

fn default_log_level() -> String {
    "info".to_string()
}
fn default_retention_days() -> u32 {
    30
}

/// 插件更新配置。
#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct PluginsConfig {
    /// git pull 更新的插件目录列表。
    #[serde(default)]
    pub git_dirs: Vec<String>,
    /// 检查间隔 (秒)。0 = 每次启动。
    #[serde(default = "default_plugin_interval")]
    pub check_interval_secs: u64,
}

impl Default for PluginsConfig {
    fn default() -> Self {
        Self { git_dirs: Vec::new(), check_interval_secs: default_plugin_interval() }
    }
}

fn default_plugin_interval() -> u64 {
    86400
}

/// 命名配置预设。
#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct ProfileConfig {
    /// 该预设的后端。
    #[serde(default)]
    pub backend: Option<String>,
    /// 该预设的模型 (None = 使用默认模型)。
    #[serde(default)]
    pub model: Option<String>,
    /// 启动行为覆盖。
    #[serde(default)]
    pub launch: Option<LaunchConfig>,
    /// 额外环境变量覆盖。
    #[serde(default)]
    pub env: HashMap<String, String>,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_config_all_fields_valid() {
        let cfg = AppConfig::default();
        assert_eq!(cfg.backend.backend, "deepseek");
        assert_eq!(cfg.update.max_threads, 8);
        assert_eq!(cfg.update.chunk_size, 8 * 1024 * 1024);
        assert_eq!(cfg.logging.retention_days, 30);
        assert!(cfg.repair.max_retries >= 1);
        assert!(cfg.repair.backoff_multiplier >= 1.0);
        assert!(cfg.launch.check_interval_hours >= 1);
    }

    #[test]
    fn default_models_non_empty() {
        let m = ModelsConfig::default();
        assert!(!m.default.is_empty());
        assert!(!m.haiku.is_empty());
        assert!(!m.subagent.is_empty());
    }

    #[test]
    fn platform_asset_names() {
        assert_eq!(Platform::Windows.default_asset_name(), "claude-win32-x64.zip");
        assert_eq!(Platform::MacOs.default_asset_name(), "claude-darwin-arm64.zip");
        assert_eq!(Platform::Linux.default_asset_name(), "claude-linux-x64.tar.gz");
    }

    #[test]
    fn toml_roundtrip() {
        let cfg = AppConfig::default();
        let text = toml::to_string(&cfg).unwrap();
        let parsed: AppConfig = toml::from_str(&text).unwrap();
        assert_eq!(parsed.backend.backend, cfg.backend.backend);
        assert_eq!(parsed.update.max_threads, cfg.update.max_threads);
    }
}
