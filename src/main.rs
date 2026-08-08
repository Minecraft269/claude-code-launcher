//! cc-launcher 二进制入口。
//!
//! 流程: 解析 CLI → 初始化日志 → 加载配置 (自动生成模板) → 路由到子命令 / 启动。

use cc_launcher::cli::Cli;
use cc_launcher::config::{LoadOptions, load_config};
use cc_launcher::i18n::{I18n, resolve_lang};
use cc_launcher::logging::{LoggingOptions, init_logging};
use clap::Parser;
use std::process::ExitCode;

fn main() -> ExitCode {
    let cli = Cli::parse();
    match run(cli) {
        Ok(code) => ExitCode::from(code),
        Err(err) => {
            eprintln!("错误 | Error: {err:#}");
            ExitCode::from(1)
        }
    }
}

/// 顶层运行逻辑。返回进程退出码。
fn run(cli: Cli) -> anyhow::Result<u8> {
    // 1. 加载配置 (自动生成模板文件)
    let opts = LoadOptions {
        config_path: cli.global.config.clone(),
        profile: cli.global.profile.clone(),
        create_if_missing: true,
    };
    let config = load_config(&opts)?;
    tracing::debug!(
        "配置已加载 | config loaded: backend={}, level={}, separate_window={}",
        config.backend.backend,
        config.logging.level,
        config.launch.separate_window
    );

    // 2. 解析语言: CLI -L > config i18n.lang > 系统 locale
    let lang = resolve_lang(cli.global.lang.as_deref().or(Some(&config.i18n.lang)));
    let i18n = I18n::load(lang);

    // 3. 初始化日志
    let mut log_opts = LoggingOptions {
        level: config.logging.level.clone(),
        file_enabled: config.logging.file_enabled,
        console_enabled: config.logging.console_enabled,
        retention_days: config.logging.retention_days,
    };
    if cli.global.verbose {
        log_opts.level = "debug".to_string();
    }
    let log_path = init_logging(&log_opts)?;
    tracing::info!(
        "启动 | Started: version={}, lang={}, log={}",
        cc_launcher::VERSION,
        i18n.lang().code(),
        log_path.display()
    );

    // 4. 路由
    match &cli.command {
        Some(cmd) => crate::commands::run_subcommand(&cli, cmd, &config, &i18n),
        None => crate::commands::run_launch(&cli, &config, &i18n),
    }
}

// commands 模块在 Phase 6 完善; 此处定义骨架占位, 逐步填充。
mod commands;
