//! 子命令与启动路由。
//!
//! 实现所有管理子命令: update/repair/rollback/check/doctor/reset/env/logs/config-path/completions。

use cc_launcher::cli::{Cli, Command, Shell};
use cc_launcher::config::{AppConfig, Platform};
use cc_launcher::i18n::I18n;
use cc_launcher::util::paths;
use std::path::PathBuf;

/// 默认启动路径 (无子命令时)。
pub fn run_launch(cli: &Cli, config: &AppConfig, i18n: &I18n) -> anyhow::Result<u8> {
    if cli.launch.dry_run {
        return dry_run(cli, config, i18n);
    }

    // 启动前检查 (根据策略 prompt/notify/auto/off)
    let status = cc_launcher::launch::preflight::check_binary_health(
        &cc_launcher::launch::resolve_exe(config),
    );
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
    if status != cc_launcher::launch::PreflightStatus::Ok && !skip_checks {
        anyhow::bail!("CC 二进制不可用, 请运行 `cc-launcher repair`");
    }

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
        Command::Update { version, file, source } => {
            run_update(config, i18n, version.as_deref(), file.as_deref(), source.as_deref())
        }
        Command::Repair { file } => run_repair(config, i18n, file.as_deref()),
        Command::Rollback => run_rollback(config, i18n),
        Command::Reset { force } => run_reset(i18n, *force),
        Command::Env => run_env(config, i18n),
        Command::Logs { lines } => run_logs(i18n, *lines),
        Command::ConfigPath => run_config_path(config, i18n),
        Command::Completions { shell } => run_completions(*shell),
        Command::Tui { tab } => run_tui(cli, config, i18n, tab),
        Command::Gui => run_gui(),
    }
}

/// 执行一个 async 闭包 (用内部 tokio runtime)。
fn with_runtime<T>(f: impl std::future::Future<Output = anyhow::Result<T>>) -> anyhow::Result<T> {
    let rt = tokio::runtime::Runtime::new().context("创建 tokio runtime")?;
    rt.block_on(f)
}

use anyhow::Context;

/// update 子命令: 升级/安装 CC。
fn run_update(
    config: &AppConfig,
    i18n: &I18n,
    version: Option<&str>,
    file: Option<&std::path::Path>,
    source_override: Option<&str>,
) -> anyhow::Result<u8> {
    // 1. 若指定本地 zip, 直接校验 + 安装
    if let Some(zip) = file {
        println!("{}", i18n.tr("update.version_pinned", &[("version", "local zip")]));
        cc_launcher::update::install::validate_zip(zip)?;
        let exe = cc_launcher::launch::resolve_exe(config);
        let main_dir = exe.parent().unwrap_or_else(|| std::path::Path::new("."));
        cc_launcher::update::install::install_zip(zip, main_dir, &exe)?;
        println!("{}", i18n.t("update.install_success"));
        return Ok(0);
    }

    // 2. 确定目标版本
    let target = match version {
        Some(v) => v.to_string(),
        None => with_runtime(cc_launcher::update::fetch_latest_version(config))?,
    };
    println!("{}", i18n.tr("update.downloading", &[("version", &target)]));

    // 3. 解析更新源
    let mut sources = cc_launcher::update::resolve_update_sources(config);
    if let Some(s) = source_override {
        sources = vec![match s {
            "native" => cc_launcher::update::UpdateSource::Native,
            "github" => cc_launcher::update::UpdateSource::Github,
            "mirror" => cc_launcher::update::UpdateSource::Mirror,
            _ => anyhow::bail!("未知更新源: {s} (应为 native/github/mirror)"),
        }];
    }

    // 4. 逐源尝试
    let platform = Platform::current();
    let tmp_dir = std::env::temp_dir().join(format!("cc-update-{target}"));
    std::fs::create_dir_all(&tmp_dir).context("创建临时目录")?;
    let asset = platform.default_asset_name();
    let zip_path = tmp_dir.join(asset);

    for src in &sources {
        match try_source(config, *src, &target, &zip_path, platform) {
            Ok(()) => {
                let exe = cc_launcher::launch::resolve_exe(config);
                let main_dir = exe.parent().unwrap_or_else(|| std::path::Path::new("."));
                cc_launcher::update::install::install_zip(&zip_path, main_dir, &exe)?;
                println!("{}", i18n.tr("update.install_success", &[("version", &target)]));
                let _ = std::fs::remove_dir_all(&tmp_dir);
                return Ok(0);
            }
            Err(e) => {
                tracing::warn!("更新源 {:?} 失败: {e:#}", src);
            }
        }
    }

    println!("{}", i18n.t("update.all_channels_failed"));
    println!("{}", i18n.t("update.manual_hint"));
    let _ = std::fs::remove_dir_all(&tmp_dir);
    Ok(1)
}

/// 尝试单一更新源。
fn try_source(
    config: &AppConfig,
    src: cc_launcher::update::UpdateSource,
    version: &str,
    zip_path: &std::path::Path,
    platform: Platform,
) -> anyhow::Result<()> {
    match src {
        cc_launcher::update::UpdateSource::Native => {
            tracing::info!("尝试 CC 自更新 | trying native update");
            // claude install 走原生二进制
            let exe = cc_launcher::launch::resolve_exe(config);
            let status = std::process::Command::new(&exe)
                .arg("install")
                .status()
                .context("运行 claude install")?;
            if status.success() {
                Ok(())
            } else {
                anyhow::bail!("claude install 退出码 {:?}", status.code())
            }
        }
        cc_launcher::update::UpdateSource::Github => {
            let url =
                cc_launcher::update::source::build_download_url(config, "", version, platform);
            tracing::info!("GitHub 直链: {url}");
            with_runtime(cc_launcher::update::download::segmented_download(
                &url,
                zip_path,
                &config.update,
                None,
            ))
        }
        cc_launcher::update::UpdateSource::Mirror => {
            let channels = cc_launcher::update::geo_rank_channels(config);
            let mut last_err = None;
            for ch in &channels {
                let url = cc_launcher::update::source::build_download_url(
                    config, &ch.url, version, platform,
                );
                tracing::info!("镜像通道: {url}");
                match with_runtime(cc_launcher::update::download::segmented_download(
                    &url,
                    zip_path,
                    &config.update,
                    None,
                )) {
                    Ok(()) => return Ok(()),
                    Err(e) => last_err = Some(e),
                }
            }
            Err(last_err.unwrap_or_else(|| anyhow::anyhow!("所有镜像通道失败")))
        }
    }
}

/// repair 子命令: 修复 CC 二进制。
fn run_repair(
    config: &AppConfig,
    i18n: &I18n,
    file: Option<&std::path::Path>,
) -> anyhow::Result<u8> {
    println!("{}", i18n.t("repair.repairing"));
    // 先尝试原生修复, 失败则走下载
    if file.is_none() {
        let exe = cc_launcher::launch::resolve_exe(config);
        if let Ok(status) = std::process::Command::new(&exe).arg("install").status()
            && status.success()
            && cc_launcher::launch::preflight::check_binary_health(&exe)
                == cc_launcher::launch::PreflightStatus::Ok
        {
            println!("{}", i18n.t("repair.repair_success"));
            return Ok(0);
        }
    }
    // 回退: 下载当前版本 (或最新) 安装
    let version =
        cc_launcher::launch::preflight::get_version(&cc_launcher::launch::resolve_exe(config))
            .unwrap_or_else(|| "latest".to_string());
    let v = if version == "latest" {
        with_runtime(cc_launcher::update::fetch_latest_version(config))?
    } else {
        version
    };
    run_update(config, i18n, Some(&v), file, Some("auto"))
}

/// rollback 子命令: 回退到上一个版本。
fn run_rollback(config: &AppConfig, i18n: &I18n) -> anyhow::Result<u8> {
    let manifest_path = paths::config_dir().join("versions.toml");
    let mut manifest = cc_launcher::rollback::VersionManifest::load(&manifest_path)?;
    let Some(prev) = manifest.previous().cloned() else {
        println!("{}", i18n.t("rollback.no_previous"));
        return Ok(1);
    };
    println!("{}", i18n.tr("rollback.rollbacking", &[("version", &prev.version)]));

    // 从历史备份路径恢复
    if prev.binary_path.exists() {
        let exe = cc_launcher::launch::resolve_exe(config);
        cc_launcher::util::fs::restore(&prev.binary_path, &exe).context("恢复上一版本")?;
        manifest.current = prev.version.clone();
        manifest.history.remove(0);
        manifest.save(&manifest_path)?;
        println!("{}", i18n.tr("rollback.version_installed", &[("version", &prev.version)]));
        Ok(0)
    } else {
        // 备份不存在 → 重新下载上一版本
        run_update(config, i18n, Some(&prev.version), None, Some("auto"))
    }
}

/// reset 子命令: 清理缓存和会话。
fn run_reset(i18n: &I18n, force: bool) -> anyhow::Result<u8> {
    println!("{}", i18n.t("reset.title"));
    let targets: Vec<(&str, PathBuf)> = vec![
        ("cache", paths::config_dir().join("cache")),
        ("sessions", paths::config_dir().join("sessions")),
        ("history", paths::config_dir().join("history.jsonl")),
        ("telemetry", paths::config_dir().join("telemetry")),
        ("paste-cache", paths::config_dir().join("paste-cache")),
        ("file-history", paths::config_dir().join("file-history")),
    ];
    let existing: Vec<_> = targets.into_iter().filter(|(_, p)| p.exists()).collect();
    if existing.is_empty() {
        println!("{}", i18n.t("reset.nothing_to_clean"));
        return Ok(0);
    }
    println!("{}", i18n.tr("reset.found_items", &[("count", &existing.len().to_string())]));
    for (name, p) in &existing {
        println!("  - {name}: {}", p.display());
    }
    if !force {
        print!("{}", i18n.t("reset.confirm_prompt"));
        std::io::Write::flush(&mut std::io::stdout()).ok();
        let mut input = String::new();
        std::io::stdin().read_line(&mut input)?;
        if !input.trim().eq_ignore_ascii_case("y") {
            println!("{}", i18n.t("general.cancelled"));
            return Ok(0);
        }
    }
    let mut ok = 0;
    let mut fail = 0;
    for (_, p) in &existing {
        if p.is_dir() {
            match std::fs::remove_dir_all(p) {
                Ok(()) => ok += 1,
                Err(_) => fail += 1,
            }
        } else if std::fs::remove_file(p).is_ok() {
            ok += 1;
        } else {
            fail += 1;
        }
    }
    println!(
        "{}",
        i18n.tr("reset.cleaned", &[("ok", &ok.to_string()), ("fail", &fail.to_string())])
    );
    Ok(0)
}

/// env 子命令: 显示 CC 环境变量。
fn run_env(config: &AppConfig, i18n: &I18n) -> anyhow::Result<u8> {
    println!("{}", i18n.t("env.title"));
    let env_manager = cc_launcher::env::EnvManager::from_config(config, &Default::default());
    for (k, v) in env_manager.vars() {
        let masked = k.contains("KEY") || k.contains("TOKEN");
        let display = if masked { i18n.t("env.masked") } else { v.clone() };
        println!("  {k} = {display}");
    }
    Ok(0)
}

/// logs 子命令: 查看日志。
fn run_logs(i18n: &I18n, lines: usize) -> anyhow::Result<u8> {
    println!("{}", i18n.t("logs.title"));
    let dir = paths::logs_dir();
    let mut logs: Vec<PathBuf> = std::fs::read_dir(&dir)
        .map(|rd| {
            rd.flatten()
                .map(|e| e.path())
                .filter(|p| {
                    p.file_name()
                        .and_then(|n| n.to_str())
                        .map(|n| n.starts_with("cc-launcher-") && n.ends_with(".log"))
                        .unwrap_or(false)
                })
                .collect()
        })
        .unwrap_or_default();
    if logs.is_empty() {
        println!("{}", i18n.t("logs.none_found"));
        return Ok(0);
    }
    logs.sort();
    let latest = logs.last().unwrap().clone();
    println!(
        "{}",
        i18n.tr(
            "logs.showing_tail",
            &[("file", &latest.display().to_string()), ("lines", &lines.to_string())]
        )
    );
    let content = std::fs::read_to_string(&latest)?;
    let tail: Vec<&str> = content.lines().rev().take(lines).collect();
    for line in tail.iter().rev() {
        println!("  {line}");
    }
    Ok(0)
}

/// config-path 子命令: 显示路径。
fn run_config_path(config: &AppConfig, i18n: &I18n) -> anyhow::Result<u8> {
    println!("{}", i18n.t("config_path.title"));
    let items = [
        ("config", paths::config_file()),
        ("logs", paths::logs_dir()),
        ("config_dir", cc_launcher::config::resolve_config_dir(config)),
    ];
    for (name, p) in &items {
        let status = if p.exists() {
            i18n.t("config_path.status_ok")
        } else {
            i18n.t("config_path.status_missing")
        };
        println!("  [{}] {name}: {}", status, p.display());
    }
    Ok(0)
}

/// completions 子命令: 生成补全脚本。
fn run_completions(shell: Shell) -> anyhow::Result<u8> {
    use clap::CommandFactory;
    let mut cmd = Cli::command();
    let mut stdout = std::io::stdout();
    match shell {
        Shell::Bash => clap_complete::generate(
            clap_complete::shells::Bash,
            &mut cmd,
            "cc-launcher",
            &mut stdout,
        ),
        Shell::Zsh => clap_complete::generate(
            clap_complete::shells::Zsh,
            &mut cmd,
            "cc-launcher",
            &mut stdout,
        ),
        Shell::Fish => clap_complete::generate(
            clap_complete::shells::Fish,
            &mut cmd,
            "cc-launcher",
            &mut stdout,
        ),
        Shell::Powershell => clap_complete::generate(
            clap_complete::shells::PowerShell,
            &mut cmd,
            "cc-launcher",
            &mut stdout,
        ),
        Shell::Elvish => clap_complete::generate(
            clap_complete::shells::Elvish,
            &mut cmd,
            "cc-launcher",
            &mut stdout,
        ),
    }
    Ok(0)
}

/// TUI 子命令。
fn run_tui(cli: &Cli, config: &AppConfig, i18n: &I18n, tab: &str) -> anyhow::Result<u8> {
    let _ = cli;
    cc_launcher::tui::run_tui(config, i18n, tab)
}

/// GUI 子命令: 尝试启动独立 GUI 二进制。
fn run_gui() -> anyhow::Result<u8> {
    let gui_bin =
        std::path::Path::new("src-tauri").join("target").join("debug").join("cc-launcher-gui");
    if gui_bin.exists() {
        let status = std::process::Command::new(&gui_bin).status().context("启动 GUI")?;
        return Ok(status.code().unwrap_or(1) as u8);
    }
    anyhow::bail!(
        "GUI 未构建。请运行: cd src-tauri && cargo build (需要 Tauri 依赖)。\
         | GUI not built. Run: cd src-tauri && cargo build"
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

/// 全面诊断检查。
fn run_check(cli: &Cli, config: &AppConfig, i18n: &I18n) -> anyhow::Result<u8> {
    println!("{}", i18n.t("check.title"));

    // 配置校验
    match cc_launcher::config::loader::validate(config) {
        Ok(()) => println!("  [OK] {}", i18n.t("check.config_valid")),
        Err(e) => {
            println!("  [FAIL] {}", i18n.tr("check.config_invalid", &[("error", &e)]));
        }
    }

    // 二进制健康
    let exe = cc_launcher::launch::resolve_exe(config);
    match cc_launcher::launch::check_binary_health(&exe) {
        cc_launcher::launch::PreflightStatus::Ok => {
            let ver = cc_launcher::launch::preflight::get_version(&exe)
                .unwrap_or_else(|| "?".to_string());
            println!("  [OK] {}", i18n.tr("check.version_ok", &[("version", &ver)]));
        }
        cc_launcher::launch::PreflightStatus::Missing => {
            println!("  [FAIL] {}", i18n.t("check.binary_health_fail"));
        }
        _ => {
            println!("  [WARN] {}", i18n.t("check.binary_health_fail"));
        }
    }

    // 路径
    for (name, p) in [("config", paths::config_file()), ("logs", paths::logs_dir())] {
        let status = if p.exists() {
            i18n.t("config_path.status_ok")
        } else {
            i18n.t("config_path.status_missing")
        };
        println!("  [{}] {name}: {}", status, p.display());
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
