//! 子命令与启动路由。
//!
//! Phase 1 骨架: dry-run / check / doctor 可用, 其余子命令在 Phase 8 完善。

use cc_launcher::cli::{Cli, Command};
use cc_launcher::config::AppConfig;
use cc_launcher::i18n::I18n;
use cc_launcher::util::paths;
use std::path::PathBuf;

/// 默认启动路径 (无子命令时)。
pub fn run_launch(cli: &Cli, config: &AppConfig, i18n: &I18n) -> anyhow::Result<u8> {
    if cli.launch.dry_run {
        return dry_run(cli, config, i18n);
    }

    // 1. 启动前检查 (根据策略 prompt/notify/auto/off)
    let status = cc_launcher::launch::preflight::check_binary_health(
        &cc_launcher::launch::resolve_exe(config),
    );
    let binary_ok = status == cc_launcher::launch::PreflightStatus::Ok;
    match status {
        cc_launcher::launch::PreflightStatus::Ok => {
            tracing::info!("二进制正常 | binary OK");
        }
        cc_launcher::launch::PreflightStatus::Missing => {
            println!("  [FAIL] {}", i18n.t("launch.binary_not_found"));
        }
        _ => {
            println!("  [WARN] {}", i18n.t("launch.binary_damaged"));
        }
    }

    let skip_checks = cli.launch.skip_check || cli.launch.pre_launch.as_deref() == Some("off");
    if !binary_ok && !skip_checks {
        anyhow::bail!("CC 二进制不可用, 请运行 `cc-launcher repair`");
    }

    // 2. 执行完整启动 (env + auth + spawn + wait)
    let exit_code = cc_launcher::launch::launch_cc(config, cli, |_| {})?;
    Ok(exit_code as u8)
}

/// 子命令路由。
pub fn run_subcommand(
    cli: &Cli,
    cmd: &Command,
    config: &AppConfig,
    i18n: &I18n,
) -> anyhow::Result<u8> {
    match cmd {
        Command::Check | Command::Doctor => run_check(cli, config, i18n),
        Command::Reset { .. } => Err(not_impl("reset")),
        Command::Env => Err(not_impl("env")),
        Command::Logs { .. } => Err(not_impl("logs")),
        Command::ConfigPath => Err(not_impl("config-path")),
        Command::Update { .. } => Err(not_impl("update")),
        Command::Repair { .. } => Err(not_impl("repair")),
        Command::Rollback => Err(not_impl("rollback")),
        Command::Completions { .. } => Err(not_impl("completions")),
        Command::Tui { .. } => Err(not_impl("tui")),
        Command::Gui => Err(not_impl("gui")),
    }
}

fn not_impl(name: &str) -> anyhow::Error {
    anyhow::anyhow!(
        "子命令 {name} 尚未实现 (Phase 8) | subcommand {name} not yet implemented (Phase 8)"
    )
}

/// 预览模式: 打印将要执行的操作。
fn dry_run(cli: &Cli, config: &AppConfig, i18n: &I18n) -> anyhow::Result<u8> {
    println!("{}", i18n.t("launch.dry_run_banner"));
    let exe = config.paths.cc_exe.clone().unwrap_or_else(|| "auto-detect".to_string());
    println!("{}", i18n.tr("launch.dry_run_exe", &[("exe", &exe)]));
    println!("{}", i18n.tr("launch.dry_run_backend", &[("backend", &config.backend.backend)]));
    let model = &config.backend.models.default;
    println!("{}", i18n.tr("launch.dry_run_model", &[("model", model)]));
    let dir = cli.launch.dir.clone().unwrap_or_else(|| PathBuf::from(".")).display().to_string();
    println!("{}", i18n.tr("launch.dry_run_workdir", &[("dir", &dir)]));
    let count = config.env.len().to_string();
    println!("{}", i18n.tr("launch.dry_run_env_count", &[("count", &count)]));
    if !cli.passthru.is_empty() {
        let args = cli.passthru.join(" ");
        println!("{}", i18n.tr("launch.dry_run_cc_args", &[("args", &args)]));
    }
    Ok(0)
}

/// 全面诊断检查 (Phase 1 最小实现: 配置 + 路径)。
fn run_check(cli: &Cli, config: &AppConfig, i18n: &I18n) -> anyhow::Result<u8> {
    println!("{}", i18n.t("check.title"));
    match cc_launcher::config::loader::validate(config) {
        Ok(()) => println!("  [OK] {}", i18n.t("check.config_valid")),
        Err(e) => {
            println!("  [FAIL] {}", i18n.tr("check.config_invalid", &[("error", &e)]));
            return Ok(1);
        }
    }
    let paths_list = [("config", paths::config_file()), ("logs", paths::logs_dir())];
    for (name, p) in &paths_list {
        let status = if p.exists() {
            i18n.t("config_path.status_ok")
        } else {
            i18n.t("config_path.status_missing")
        };
        println!("  [{}] {}: {}", status, name, p.display());
    }
    let src = cli
        .global
        .config
        .as_ref()
        .map(|p| p.display().to_string())
        .unwrap_or_else(|| "(default)".to_string());
    println!("  配置文件 | config file: {}", src);
    let _ = config;
    Ok(0)
}
