# CC Launcher (cc-launcher)

Claude Code 配置驱动启动器: 多源更新、自愈修复、环境注入、国际化。

> English: see [README.md](README.md)

## 简介

基于 Rust 重写的 Claude Code 启动器, 替代旧的 Python / PowerShell 实现。
零硬编码, 所有行为由 `config/config.toml` 配置控制。便携式部署: 程序 + `config/` + `logs/` 同目录。

## 特性

- **多源更新**: CC 自更新 (`claude install`) / GitHub Releases 直链 / 加速通道 (按环境检测排序)
- **分段下载**: 多线程 Range 下载 + 进度/速度/ETA + 停滞检测 + SHA-256 校验
- **自愈修复**: 崩溃检测 (宽限期) + 指数退避 + 熔断器 (防无限重装)
- **环境注入**: CLI > 配置 > 系统 > 默认 优先级链 + 快照回滚 + 模板替换
- **认证**: 多源 API Key (CLI/env/file/keyring) + Daemon OAuth 绕过 + settings.json 注入-清理 (自愈)
- **回滚**: 版本清单 + 原子替换 (失败恢复)
- **I18N**: 中英双语, 跟随系统 locale
- **UI**: CLI (clap) + TUI (ratatui 4 Tab) + GUI (Tauri 2 + React, 可选)

## 快速开始

```bash
# 构建
cargo build --release

# 运行二进制 (首次运行自动生成 config/config.toml 模板)
./target/release/cc-launcher --help

# 启动 Claude Code
./target/release/cc-launcher

# 检查更新 / 修复 / 回滚
./target/release/cc-launcher update
./target/release/cc-launcher repair
./target/release/cc-launcher rollback

# 全面诊断
./target/release/cc-launcher check

# TUI 仪表盘
./target/release/cc-launcher tui

# GUI (需先构建 src-tauri)
./target/release/cc-launcher gui
```

## 配置

配置文件: `config/config.toml` (首次运行自动生成全注释模板)。

### 配置项参考

| 配置键 | 类型 | 默认值 | 说明 |
|--------|------|--------|------|
| `i18n.lang` | string | `"auto"` | 界面语言: auto / zh-CN / en-US |
| `paths.cc_exe` | string/null | null | CC 可执行文件路径 (null=自动查找) |
| `paths.config_dir` | string/null | null | CC 配置目录 (settings.json 等) |
| `paths.plugins_dir` | string/null | null | 插件目录 |
| `paths.skills_dir` | string/null | null | Skills 目录 |
| `paths.main_dir` | string/null | null | CC 主安装目录 |
| `backend.backend` | string | `"deepseek"` | 后端: deepseek / anthropic / openai / custom |
| `backend.base_url` | string/null | null | API 地址 (null=后端默认) |
| `backend.api_key_source` | string | `"env:DEEPSEEK_API_KEY"` | Key 来源: env:VAR / file:path / keyring |
| `backend.models.default` | string | `"deepseek-v4-pro[1m]"` | 默认模型 |
| `backend.models.opus` | string | `"deepseek-v4-pro[1m]"` | Opus 级模型 |
| `backend.models.sonnet` | string | `"deepseek-v4-pro[1m]"` | Sonnet 级模型 |
| `backend.models.haiku` | string | `"deepseek-v4-flash[1m]"` | Haiku 级模型 |
| `backend.models.subagent` | string | `"deepseek-v4-flash[1m]"` | 子代理模型 |
| `launch.pre_launch` | string | `"prompt"` | 检查策略: prompt / notify / auto / off |
| `launch.separate_window` | bool | `false` | 分离窗口运行 CC |
| `launch.check_interval_hours` | u32 | `24` | notify 模式检查间隔 (小时) |
| `update.strategy` | string | `"auto"` | 更新策略: auto / native-only / github-only / mirror-first |
| `update.chunk_size` | u64 | `8388608` | 分块大小 (字节, 8MB) |
| `update.max_threads` | usize | `8` | 并发下载线程数 |
| `update.connect_timeout_secs` | u64 | `10` | 连接超时 (秒) |
| `update.stall_timeout_secs` | u64 | `20` | 停滞超时 (秒) |
| `update.total_timeout_secs` | u64 | `600` | 总超时 (秒) |
| `update.retry_count` | u32 | `3` | 每分块重试次数 |
| `update.retry_base_delay_ms` | u64 | `1000` | 重试基础延迟 (毫秒) |
| `update.download_url_template` | string | GitHub URL | 下载地址模板 |
| `update.version_check_url` | string | GitHub API | 版本检查 URL |
| `update.keep_versions` | usize | `3` | 保留的历史版本数 |
| `channels[].url` | string | — | 代理/镜像 URL (空=直连) |
| `channels[].tags` | []string | — | 环境检测标签 |
| `channels[].priority` | u32 | — | 优先级 |
| `geo.enabled` | bool | `true` | 环境检测开关 |
| `geo.force_tag` | string | `""` | 强制通道标签 |
| `repair.grace_period_secs` | u32 | `5` | 崩溃宽限期 (秒) |
| `repair.max_retries` | u32 | `3` | 最大重试次数 |
| `repair.backoff_multiplier` | f64 | `2.0` | 退避乘数 |
| `repair.circuit_breaker_threshold` | u32 | `5` | 熔断器阈值 |
| `repair.circuit_breaker_reset_secs` | u64 | `300` | 熔断器重置时间 (秒) |
| `logging.level` | string | `"info"` | 日志级别 |
| `logging.retention_days` | u32 | `30` | 日志保留天数 |
| `logging.file_enabled` | bool | `true` | 写日志文件 |
| `logging.console_enabled` | bool | `true` | 终端输出 |
| `plugins.git_dirs` | []string | `[]` | git 插件目录 |
| `plugins.check_interval_secs` | u64 | `86400` | 插件检查间隔 |
| `profiles.<name>.*` | — | — | 命名配置预设 |
| `platforms.<os>.asset_name` | string | (平台默认) | Release 资源文件名 |

## 开发

```bash
# 测试 + 风格 + lint
cargo test
cargo fmt --check
cargo clippy --all-targets --all-features -- -D warnings
```

CI (GitHub Actions, YAML): `.github/workflows/` — style / build-test / config-validation / i18n-check。

### GUI (可选)

```bash
# 构建前端 + Tauri
cd src-tauri/frontend && npm install && npm run build
cd .. && cargo build   # 需 Tauri 依赖
```

## 隐私

`config/`、`logs/`、`target/`、`node_modules/` 等本地/构建产物不纳入版本库 (见 `.gitignore`)。
