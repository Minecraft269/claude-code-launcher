# CLAUDE.md

This file provides guidance to Claude Code (claude.ai/code) when working with code in this repository.

## 工作约定

- **GitHub 操作**：使用 `gh` CLI，不用浏览器手动操作
- **提交信息**：不要包含 `Co-Authored-By` 尾注
- **个人排除项**：不要编辑 `.gitignore`，用户通过 `.git/info/exclude` 自行管理
- **代码修改**：始终先 `EnterWorktree` 隔离工作，提交后推送并创建 draft PR

## 项目概述

Claude Code Custom Launcher — Claude Code 的 Python 通用启动器，支持多后端切换、环境变量管理、插件更新和配置 GUI。不是一个 pip 包，通过 `python -m claude_custom` 直接运行。要求 Python 3.10+。

**三个入口点：**
- `claude-custom.cmd` → 普通用户 CLI 入口（设置 PYTHONPATH 后调用 `python -m claude_custom`）
- `python -m claude_custom` → 开发者直接调用
- `claude-config.pyw` → GUI 独立入口（双击启动，无控制台窗口）

## 常用命令

```bash
# 首次安装依赖
pip install -r requirements.txt
```

```bash
# 直接启动
python -m claude_custom

# 预览模式（查看配置但不启动）
python -m claude_custom -n

# 运行诊断检查
python -m claude_custom --check

# 启动 GUI
python -m claude_custom --gui          # CLI 触发
python claude-config.pyw               # 双击启动（无控制台窗口）

# 本地导入测试
python -c "import sys; sys.path.insert(0, '.'); from claude_custom import config"
```

本项目无测试套件、无 linter 配置、无构建步骤。验证方式：直接运行 `python -m claude_custom --help` 和 `python -m claude_custom --check`。

## 核心架构

### 启动流程（无参启动路径）

```
__main__.py:main()
  → 参数分类（自定义 FLAGS vs 透传 CC 参数）
  → 无管理参数时 → launch_cc()
    → config.get_claude_exe()     # 查找 CC 可执行文件
    → env_manager.apply()         # 应用 user_config.yaml 中的环境变量
    → auth_manager.setup_daemon_bypass()  # 注入 ANTHROPIC_AUTH_TOKEN + CLAUDE_CODE_SIMPLE
    → _prelaunch_interactive_check()      # 交互式更新/修复确认（-s 跳过）
    → ApiKeyInjector 上下文注入 API Key
    → subprocess.run(claude.exe)          # 透传 stdio
```

### 模块职责

| 模块 | 职责 |
|------|------|
| `__main__.py` | CLI 入口，参数路由。`--` 分隔自定义参数和 CC 透传参数 |
| `config.py` | 路径推导（基于 `__file__` + 环境变量覆盖 + `user_config.yaml`）+ YAML 配置读写 |
| `launcher.py` | subprocess 启动 CC、启动前交互式检查、二进制健康检查 |
| `auth_manager.py` | Daemon OAuth 绕过：设置 `ANTHROPIC_AUTH_TOKEN`+`CLAUDE_CODE_SIMPLE` |
| `env_manager.py` | 环境变量分层管理（快照/回滚），支持 `user_config.yaml` 中 `env:` 块 |
| `settings_manager.py` | `settings.json` 安全读写（原子写入 + 备份）；`ApiKeyInjector` 上下文管理器（进入注入 API Key，退出清理） |
| `credential_manager.py` | 多源 API Key 查找：命令行 `-k` → 环境变量 → keyring → `.api_key` 文件 |
| `updater.py` | CC 二进制升级/修复、插件/Skills 更新，支持镜像源回退 |
| `diagnostics.py` | `--check`/`--doctor`/`--reset`/`--env`/`--logs`/`--config` 等管理操作 |
| `network.py` | HTTP GET（带重试 + 指数退避 + 镜像回退） |
| `gui/` | PySide6 配置 GUI（7 个标签页），`claude-config.pyw` 独立入口 |

### 路径推导

所有路径基于 `__file__` 相对推导，按优先级可被覆盖：
- `CLAUDECODE_ROOT` → `ROOT_DIR`
- `CLAUDECODE_MAIN_DIR` → `MAIN_DIR`（CC npm 包所在目录）
- `CLAUDECODE_CONFIG_DIR` → `CONFIG_DIR`
- `CLAUDECODE_EXE_PATH` → CC 可执行文件路径（最高优先级）
- `user_config.yaml` 中 `custom_exe_path` → 次优先级

## 关键设计模式

### 参数透传
`__main__.py:main()` 将参数分为三类：自定义 FLAGS（管理操作）、自定义 VALUED（`-m`/`-d`/`-k` 等）、其余全部透传给 CC。不识别 = 透传，无需在启动器中重复定义 CC 原生参数。

### API Key 安全
`ApiKeyInjector` 上下文管理器在 subprocess 启动前将 API Key 注入 `settings.json`，进程退出后在 `__exit__` 中自动清除。支持 keyring 系统凭据管理器。

### 错误处理
- `launcher.py:launch_cc()` 在 `get_claude_exe()` 调用外捕获 `FileNotFoundError`，输出格式化错误信息（问题描述 + 修复步骤 + 默认路径），返回退出码 1
- `__main__.py:main()` 有顶层 `try/except` 兜底（`FileNotFoundError`/`KeyboardInterrupt`/`Exception`）
- `_run_management()` 使用 `except (RuntimeError, FileNotFoundError, TimeoutError)` 模式
- `network.py` 使用返回 `None` 而非抛异常处理网络失败

### 镜像回退
`network.py` 和 `updater.py` 支持 `--mirror` 参数切换到国内 npm 镜像源。网络操作失败时自动尝试回退到官方源。

## 配置

- **Python**: 3.10+
- `user_config.yaml`：用户可编辑，`backend`/`mirror`/`skip_check`/`custom_exe_path`/`env`/`launch_presets`
- 环境变量优先级：命令行参数 > `user_config.yaml` `env:` > 系统环境变量 > 代码内置默认值
