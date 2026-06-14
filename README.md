# Claude Code Custom Launcher

> **免责声明**
>
> 本项目为第三方社区工具，**非 Anthropic 官方产品**，与 Anthropic PBC 及 Claude Code 开发团队无任何关联、赞助或认可关系。
>
> - 本工具通过环境变量和命令行参数对 Claude Code 进行封装启动，不修改、分发或逆向 Claude Code 本身。
> - 多后端支持（DeepSeek、OpenAI 等）仅为用户提供便利，不代表相关服务商的官方推荐。使用第三方后端请自行阅读并遵守其服务条款。
> - **API Key 安全**: 请妥善保管您的 API Key。本工具仅在本地运行，不会上传或泄露您的凭据。建议使用系统凭据管理器（Windows Credential Manager / macOS Keychain）存储，避免明文保存。
> - 本工具按"现状"提供，不提供任何明示或默示的担保。使用本工具产生的 API 调用费用、数据丢失、服务中断等问题，作者不承担任何责任。
> - Claude Code 更新可能导致本工具部分功能失效，请及时关注本仓库的更新。
>
> 使用本工具即表示您已阅读并同意上述条款。

Claude Code 的通用启动器 — 支持多后端切换、环境变量管理、插件更新和独立配置 GUI。

## 特性

- **即开即用** — `claude-custom` 无参数直接启动 Claude Code
- **多后端** — DeepSeek / Anthropic / OpenAI / 自定义
- **参数透传** — CC 原生参数（`--debug`, `--resume`, `--output-format` 等）全透传
- **Daemon 绕过** — 自动处理认证，解决第三方后端 OAuth 问题
- **配置 GUI** — 仪表盘、环境变量编辑、启动预设、插件/Skills 管理、诊断
- **API Key 安全** — 退出时自动清理，支持系统凭据管理器存储

## 快速开始

### 安装

```bash
# 克隆仓库
git clone https://github.com/Minecraft269/CCL-dev.git
cd CCL-dev

# 安装依赖
pip install -r requirements.txt

# 可选：加入 PATH 实现全局调用
# Windows: set PATH=%cd%;%PATH%
# Linux/macOS: export PATH=$PWD:$PATH
```

### 基本用法

```bash
# 直接启动
claude-custom

# 预览模式（查看将使用的配置但不启动）
claude-custom -n

# 跳过启动前检查
claude-custom -s

# 查看帮助
claude-custom --help
```

### 管理操作

```bash
# 全面检查（版本 + 插件 + Skills）
claude-custom --check

# 修复二进制（国内镜像）
claude-custom --fix --mirror

# 升级
claude-custom -U --mirror

# 清理缓存和会话
claude-custom --reset
claude-custom --reset --force    # 跳过确认

# 显示环境变量
claude-custom --env

# 查看最近日志
claude-custom --logs

# 查看配置路径
claude-custom --config

# 打开配置 GUI
claude-custom --gui
```

### CC 原生参数透传

```bash
claude-custom -- --debug api,hooks
claude-custom -- --model claude-opus-4-8
claude-custom -- --resume
claude-custom -- --continue
```

## 配置

编辑项目目录下的 `user_config.yaml`，或通过 `claude-custom --gui` 修改：

```yaml
backend: deepsek              # deepseek / anthropic / openai / custom
mirror: true                   # 使用 npm 镜像源
skip_check: false              # 启动前自动检查更新
custom_exe_path: ""            # 自定义 CC 路径（空=自动检测）

env:                           # 环境变量（按需取消注释）
  # ANTHROPIC_BASE_URL: "https://api.deepseek.com/anthropic"
  # ANTHROPIC_MODEL: ""
  # CLAUDE_CODE_EFFORT_LEVEL: ""
  # ...
```

### 环境变量优先级

1. 命令行参数（`-m`, `-e`, `-k` 等）
2. `user_config.yaml` 中 `env:` 配置
3. 系统环境变量
4. 代码内置默认值

### API Key

启动器按以下优先级查找 API Key：

1. 命令行 `-k` / `--api-key` 参数
2. `ANTHROPIC_API_KEY` / `DEEPSEEK_API_KEY` 环境变量
3. 系统凭据管理器（Windows Credential Manager / macOS Keychain / Linux Secret Service）
4. `<配置目录>/.api_key` 文件（默认路径可通过环境变量 `CLAUDE_CONFIG_DIR` 配置）

## 目录结构

```
├── claude_custom/            # Python 包
│   ├── __main__.py            # CLI 入口
│   ├── config.py              # 路径解析 & 配置读写
│   ├── launcher.py            # CC 启动 & 预检
│   ├── auth_manager.py        # Daemon 绕过
│   ├── updater.py             # CC & 插件更新
│   ├── diagnostics.py         # 检查/修复/清理/日志
│   ├── plugin_manager.py      # 插件导入导出
│   ├── skill_manager.py       # Skills 完整性扫描
│   ├── env_manager.py         # 环境变量管理
│   ├── credential_manager.py  # 凭据安全存储
│   ├── settings_manager.py    # settings.json 安全读写
│   ├── network.py             # HTTP 请求（重试 + 镜像）
│   ├── dependency_checker.py  # 前置依赖检测
│   └── gui/                   # 配置 GUI (PySide6)
│       ├── main_window.py     # 主窗口
│       ├── dashboard_tab.py   # 仪表盘
│       ├── launch_tab.py      # 启动预设
│       ├── env_tab.py         # 环境变量编辑器
│       ├── plugins_tab.py     # 插件管理
│       ├── skills_tab.py      # Skills 管理
│       ├── diagnostics_tab.py # 诊断工具
│       └── widgets.py         # 公共组件
├── user_config.yaml           # 用户配置文件
├── claude-custom.cmd          # Windows 批处理入口
├── claude-config.pyw          # GUI 快捷入口
└── requirements.txt
```

## 依赖

| 包 | 必需 | 说明 |
|----|------|------|
| Python 3.10+ | ✅ | 运行环境 |
| PyYAML | ✅ | 配置文件读写 |
| PySide6 | 可选 | GUI 界面 |
| keyring | 可选 | 系统凭据安全存储 |

## 许可证

[MIT](LICENSE)
