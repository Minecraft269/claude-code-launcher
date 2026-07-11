"""
路径解析 + 用户配置读写
基于脚本位置自动推导所有路径，支持环境变量覆盖和便携模式
"""

import os
import sys
from pathlib import Path
from typing import Optional

import yaml

# ── 路径推导 ──────────────────────────────────────────────
_PACKAGE_DIR = Path(__file__).resolve().parent  # claude_custom/
_BIN_DIR = _PACKAGE_DIR.parent                   # .bin/


def _resolve_root() -> Path:
    """推导 ROOT_DIR，环境变量可覆盖"""
    env_root = os.environ.get("CLAUDECODE_ROOT")
    if env_root:
        return Path(env_root)
    return _BIN_DIR.parent  # 默认：launcher 所在目录的父目录


ROOT_DIR = _resolve_root()
MAIN_DIR = Path(os.environ.get("CLAUDECODE_MAIN_DIR", ROOT_DIR / "claude-code-main"))
CONFIG_DIR = Path(os.environ.get("CLAUDECODE_CONFIG_DIR", ROOT_DIR / "claude-code-config"))
PLUGINS_DIR = Path(os.environ.get("CLAUDECODE_PLUGINS_DIR", CONFIG_DIR / "plugins"))
SKILLS_DIR = Path(os.environ.get("CLAUDECODE_SKILLS_DIR", CONFIG_DIR / "skills"))
PLUGIN_CACHE = PLUGINS_DIR / "plugin-catalog-cache.json"
INSTALLED_JSON = PLUGINS_DIR / "installed_plugins.json"
PKG_JSON = MAIN_DIR / "package.json"
SETTINGS_JSON = CONFIG_DIR / "settings.json"
API_KEY_FILE = CONFIG_DIR / ".api_key"
USER_CONFIG_FILE = _BIN_DIR / "user_config.yaml"
LOGS_DIR = CONFIG_DIR / "logs"
USR_PLUGIN_DIR = Path(os.environ.get("USERPROFILE", "~/.claude")) / "plugins"

# ── CC 可执行文件 ──────────────────────────────────────────


def resolve_exe_path() -> Optional[Path]:
    """解析 CC 入口路径（优先级：环境变量 > 用户配置 > 默认推导）"""
    env_path = os.environ.get("CLAUDECODE_EXE_PATH")
    if env_path:
        p = Path(env_path)
        if p.exists():
            return p

    # 从用户配置读取
    config = load_user_config()
    custom = config.get("custom_exe_path", "")
    if custom:
        p = Path(custom)
        if p.exists():
            return p

    # 默认推导
    default = MAIN_DIR / "node_modules" / "@anthropic-ai" / "claude-code" / "bin" / "claude.exe"
    if default.exists():
        return default

    # win32 备选
    alt = MAIN_DIR / "node_modules" / "@anthropic-ai" / "claude-code-win32-x64" / "claude.exe"
    if alt.exists():
        return alt

    return None


# ── 用户配置 ────────────────────────────────────────────────

DEFAULT_USER_CONFIG = {
    "backend": "",
    "mirror": True,
    "skip_check": False,
    "custom_exe_path": "",
    "env": {},
    "launch_presets": {},
}


def load_user_config() -> dict:
    """加载用户配置文件，不存在则返回默认值"""
    if USER_CONFIG_FILE.exists():
        try:
            with open(USER_CONFIG_FILE, "r", encoding="utf-8") as f:
                data = yaml.safe_load(f) or {}
            # 合并默认值
            merged = DEFAULT_USER_CONFIG.copy()
            merged.update(data)
            if "env" in data:
                user_env = data.get("env")
                if isinstance(user_env, dict):
                    merged["env"] = {**DEFAULT_USER_CONFIG["env"], **user_env}
                elif user_env is not None:
                    print(f"[警告] user_config.yaml 中 'env' 格式无效，使用默认值", file=sys.stderr)
            return merged
        except yaml.YAMLError as e:
            print(f"[警告] user_config.yaml 解析失败: {e}，使用默认配置", file=sys.stderr)
            return DEFAULT_USER_CONFIG.copy()
        except (IOError, PermissionError) as e:
            print(f"[警告] 无法读取 user_config.yaml: {e}，使用默认配置", file=sys.stderr)
            return DEFAULT_USER_CONFIG.copy()
    return DEFAULT_USER_CONFIG.copy()


def save_user_config(config: dict) -> bool:
    """保存用户配置到 YAML 文件，返回是否成功"""
    try:
        USER_CONFIG_FILE.parent.mkdir(parents=True, exist_ok=True)
        with open(USER_CONFIG_FILE, "w", encoding="utf-8") as f:
            yaml.safe_dump(config, f, allow_unicode=True, default_flow_style=False, sort_keys=False)
        return True
    except (IOError, PermissionError, yaml.YAMLError) as e:
        import sys
        print(f"[错误] 无法保存配置: {e}", file=sys.stderr)
        return False


def get_claude_exe() -> Path:
    """获取 CC 可执行文件路径（必须存在）"""
    exe = resolve_exe_path()
    if not exe or not exe.exists():
        raise FileNotFoundError(
            f"错误: 找不到 Claude Code 可执行文件\n\n"
            f"修复方法（任选其一）:\n"
            f"  1. 设置环境变量:\n"
            f"     set CLAUDECODE_EXE_PATH=D:\\path\\to\\claude.exe\n\n"
            f"  2. 编辑 {USER_CONFIG_FILE.name}，添加:\n"
            f"     custom_exe_path: D:\\path\\to\\claude.exe\n\n"
            f"默认搜索路径: {MAIN_DIR / 'node_modules' / '@anthropic-ai' / 'claude-code' / 'bin' / 'claude.exe'}"
        )
    return exe
