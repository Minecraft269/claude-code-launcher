# CLAUDE.md

This file provides guidance to Claude Code (claude.ai/code) when working with code in this repository.

## 工作约定

- **GitHub 操作**：使用 `gh` CLI，不用浏览器手动操作
- **提交信息**：不要包含 `Co-Authored-By` 尾注
- **代码修改**：始终先 `EnterWorktree` 隔离工作
- **提交策略**：仅在最终提交时合并 PR 到主目录并清理 worktree（非每次提交）
- **隐私**：提交前必须检查无本地私人文件进仓库（API keys、settings.json、config/、logs/ 等）

## 项目概述

Claude Code 的 Rust 配置驱动启动器（`cc-launcher`）。零硬编码，所有行为由 `config/config.toml` 控制。便携式部署：程序 + `config/` + `logs/` 同目录。

**三个 UI 形态：**
- **CLI**（clap 子命令）→ 默认入口，无子命令时启动 CC
- **TUI**（ratatui 4 Tab）→ `cc-launcher tui`
- **GUI**（Tauri 2 + React）→ `cc-launcher gui`（独立 `src-tauri/` crate，可选构建）

## 常用命令

```bash
# 构建 + 测试 + 风格 + lint
cargo build
cargo test
cargo fmt --check
cargo clippy --all-targets --all-features -- -D warnings

# 启动 Claude Code（默认）
cargo run --

# 管理命令
cargo run -- update
cargo run -- repair
cargo run -- rollback
cargo run -- check
cargo run -- tui

# GUI（独立构建）
cd src-tauri && cargo build
```

## 核心架构

### 模块职责

| 模块 | 职责 |
|------|------|
| `cli.rs` | clap 子命令定义（help 中英双语） |
| `config/` | TOML schema + 加载/校验 + 自动生成模板 + Profile |
| `launch/` | preflight 检查 + 环境注入 + spawn + 崩溃检测 |
| `env/` | 环境变量优先级链 + 快照回滚 + 模板替换 |
| `auth/` | 多源 API Key + daemon 绕过 + settings.json 注入-清理（自愈） |
| `update/` | 多源更新（自更新/GitHub/镜像）+ 分段下载 + SHA-256 |
| `repair/` | 崩溃检测 + 指数退避 + 熔断器 |
| `rollback/` | 版本清单 + 原子替换 |
| `logging/` | tracing 日志（文件+控制台）+ 按天轮转 |
| `i18n/` | 中英双语翻译 + 系统 locale 检测 |
| `tui.rs` | ratatui 4 Tab 仪表盘 |
| `src-tauri/` | Tauri 2 GUI（独立 crate，React 前端） |

### 配置系统

- `config/config.toml`：首次运行自动生成全注释模板（不提供默认配置，用代码内置默认）
- 优先级：CLI 参数 > 配置文件 > 系统环境 > 内置默认
- 校验：加载时检查类型/范围，无效则报具体错误

### 数据流

```
main() → 加载配置 + I18N + 日志
  → 无子命令: launch（preflight → env → auth 注入 → spawn → 崩溃检测/修复）
  → 有子命令: update/repair/rollback/check/reset/env/logs/config-path/completions/tui/gui
```

## 关键设计模式

- **零硬编码**：所有路径/URL/超时/模型名从配置读取，内置默认在 `config/schema.rs`
- **多源更新**：`update.strategy` 控制 auto/native/github/mirror 顺序；通道按环境检测排序
- **API Key 安全**：`ApiKeyInjector` 启动注入 settings.json、退出清理，带脏数据自愈 + 信号处理器
- **错误处理**：库级 `thiserror`，应用级 `anyhow`，绝不静默崩溃
- **自愈**：崩溃检测（宽限期）+ 熔断器防无限重装

## CI

GitHub Actions（`.github/workflows/`，全 YAML，独立 job 文件）：
- `style.yml`：rustfmt + clippy（`-D warnings`）
- `build-test.yml`：3 OS 编译 + 测试 + 构建产物验证（--help/--version/--dry-run）
- `config-validation.yml`：配置 schema 测试
- `i18n-check.yml`：语言文件 key 一致性

触发：仅核心文件变更（src/**, Cargo.toml, Cargo.lock, i18n/**）。
