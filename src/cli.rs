//! CLI 参数定义 (clap derive)。帮助文本中英双语。
//!
//! 子命令分组: 无子命令 = 启动 CC; 有子命令 = 管理操作。

use clap::{Args, Parser, Subcommand, ValueEnum};
use std::path::PathBuf;

/// Claude Code 配置驱动启动器: 多源更新、自愈修复、环境注入、国际化
/// / Config-driven launcher for Claude Code: updates, repair, env, I18N
#[derive(Parser, Debug)]
#[command(
    name = "cc-launcher",
    version,
    about = "Claude Code 配置驱动启动器 | Config-driven CC launcher",
    long_about = None,
    propagate_version = true
)]
pub struct Cli {
    /// 全局选项 / Global options
    #[command(flatten)]
    pub global: GlobalArgs,

    /// 启动选项 (无子命令时生效) / Launch options (used when no subcommand)
    #[command(flatten)]
    pub launch: LaunchArgs,

    /// 透传给 CC 的参数 (位于 `--` 之后) / Args passed through to CC (after `--`)
    #[arg(trailing_var_arg = true, allow_hyphen_values = true, hide = true)]
    pub passthru: Vec<String>,

    /// 管理子命令 / Management subcommands
    #[command(subcommand)]
    pub command: Option<Command>,
}

/// 全局选项 / Global options
#[derive(Args, Debug, Default)]
pub struct GlobalArgs {
    /// 指定配置文件路径 (默认 config/config.toml)
    /// / Path to config file (default: config/config.toml)
    #[arg(short = 'c', long = "config", global = true)]
    pub config: Option<PathBuf>,

    /// 激活命名配置预设 / Activate a named profile
    #[arg(short = 'p', long = "profile", global = true)]
    pub profile: Option<String>,

    /// 详细输出 (等价日志级别 debug)
    /// / Verbose output (equivalent to log level debug)
    #[arg(short = 'v', long = "verbose", global = true)]
    pub verbose: bool,

    /// 强制界面语言 (zh-CN | en-US | auto)
    /// / Force UI language (zh-CN | en-US | auto)
    #[arg(short = 'L', long = "lang", global = true)]
    pub lang: Option<String>,
}

/// 启动选项 / Launch options
#[derive(Args, Debug, Default)]
pub struct LaunchArgs {
    /// 覆盖 AI 模型 / Override AI model
    #[arg(short = 'm', long = "model")]
    pub model: Option<String>,

    /// 临时指定 API Key (最高优先级, 退出后不保留)
    /// / Temporarily set API key (highest priority, not persisted)
    #[arg(short = 'k', long = "api-key")]
    pub api_key: Option<String>,

    /// 指定工作目录 / Working directory
    #[arg(short = 'd', long = "dir")]
    pub dir: Option<PathBuf>,

    /// 设置 Effort 等级 (low|medium|high|xhigh)
    /// / Set effort level (low|medium|high|xhigh)
    #[arg(short = 'e', long = "effort")]
    pub effort: Option<String>,

    /// 在新窗口中运行 CC / Run CC in a separate window
    #[arg(long = "separate-window")]
    pub separate_window: bool,

    /// 启动前检查策略: prompt|notify|auto|off
    /// / Pre-launch check strategy: prompt|notify|auto|off
    #[arg(long = "pre-launch")]
    pub pre_launch: Option<String>,

    /// 跳过所有启动前检查 / Skip all pre-launch checks
    #[arg(short = 's', long = "skip-check")]
    pub skip_check: bool,

    /// 预览模式 (解析配置但不启动) / Preview mode (parse config, don't launch)
    #[arg(short = 'n', long = "dry-run")]
    pub dry_run: bool,

    /// 初始化项目 (透传 CC --init) / Init project (passthrough CC --init)
    #[arg(long = "init")]
    pub init: bool,
}

/// 补全目标 Shell
#[derive(ValueEnum, Debug, Clone, Copy, PartialEq, Eq)]
pub enum Shell {
    Bash,
    Zsh,
    Fish,
    Powershell,
    Elvish,
}

/// 管理子命令 / Management subcommands
#[derive(Subcommand, Debug)]
pub enum Command {
    /// 升级/安装 Claude Code / Upgrade or install Claude Code
    Update {
        /// 安装指定版本 (如 2.1.220) / Install specific version (e.g. 2.1.220)
        #[arg(long = "version")]
        version: Option<String>,

        /// 使用本地 zip 安装 / Install from a local zip file
        #[arg(long = "file")]
        file: Option<PathBuf>,

        /// 强制更新源: native|github|mirror
        /// / Force update source: native|github|mirror
        #[arg(long = "source")]
        source: Option<String>,
    },

    /// 修复 CC 二进制 / Repair CC binary
    Repair {
        /// 使用本地 zip 修复 / Repair from a local zip file
        #[arg(long = "file")]
        file: Option<PathBuf>,
    },

    /// 回退到上一个版本 / Roll back to previous version
    Rollback,

    /// 全面诊断检查 / Full diagnostic check
    Check,

    /// 环境诊断 (check 别名) / Environment diagnostic (alias of check)
    Doctor,

    /// 清理缓存和会话数据 / Clear cache and session data
    Reset {
        /// 跳过确认提示 / Skip confirmation prompt
        #[arg(long = "force", short = 'f')]
        force: bool,
    },

    /// 显示 CC 环境变量 / Show CC environment variables
    Env,

    /// 查看启动器日志 / View launcher logs
    Logs {
        /// 显示最后 N 行 (默认 20) / Show last N lines (default 20)
        #[arg(long = "lines", default_value = "20")]
        lines: usize,
    },

    /// 显示配置和路径信息 / Show config paths
    #[command(name = "config-path")]
    ConfigPath,

    /// 生成 Shell 补全脚本 / Generate shell completions
    Completions {
        /// bash | zsh | fish | powershell | elvish
        #[arg(value_enum)]
        shell: Shell,
    },

    /// 启动 TUI 仪表盘 / Launch TUI dashboard
    Tui {
        /// 初始面板: overview|download|diagnostics|logs
        #[arg(default_value = "overview")]
        tab: String,
    },

    /// 启动 GUI / Launch GUI
    Gui,
}
