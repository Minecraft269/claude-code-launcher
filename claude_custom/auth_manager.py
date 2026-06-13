"""
Daemon 登录绕过 — 阻止 CC daemon 的 OAuth/Keychain 检查
DeepSeek 等第三方后端不支持 Anthropic OAuth → 必须绕过

三个机制协作：
1. ANTHROPIC_AUTH_TOKEN = API Key  → bypass OAuth
2. ANTHROPIC_API_KEY    = API Key  → 主要认证
3. CLAUDE_CODE_SIMPLE   = "1"      → 跳过 OAuth/keychain + skills 发现
"""

import os
import subprocess

from . import config
from .credential_manager import get_api_key


def resolve_api_key(api_key_arg: str = "") -> str:
    """
    解析 API Key，优先级：
    1. 命令行参数 -k/--api-key
    2. 环境变量 ANTHROPIC_API_KEY / DEEPSEEK_API_KEY
    3. keyring 凭据管理器
    4. .api_key 文件
    """
    if api_key_arg:
        return api_key_arg
    return get_api_key()


def get_gh_token() -> str:
    """从 gh CLI 自动获取 GitHub Token"""
    try:
        result = subprocess.run(
            ["gh", "auth", "token"],
            capture_output=True, text=True, timeout=5
        )
        if result.returncode == 0 and result.stdout.strip():
            return result.stdout.strip()
    except Exception:
        pass
    return ""


def setup_daemon_bypass(api_key: str = ""):
    """
    设置所有必要的环境变量以绕过 daemon OAuth 登录检查。
    必须在启动 CC 之前调用。

    参数:
        api_key: 从命令行传入的 API Key（可选）
    """
    key = resolve_api_key(api_key)

    if not key:
        print("[警告] 未设置 API Key，CC 可能无法正常启动")
        return

    # 1. 主要认证
    os.environ["ANTHROPIC_API_KEY"] = key

    # 2. Daemon 认证（绕过 OAuth）
    os.environ["ANTHROPIC_AUTH_TOKEN"] = key

    # 3. 跳过 OAuth/Keychain 流程
    os.environ["CLAUDE_CODE_SIMPLE"] = "1"

    # GitHub MCP Token
    if not os.environ.get("GITHUB_PERSONAL_ACCESS_TOKEN"):
        gh_token = get_gh_token()
        if gh_token:
            os.environ["GITHUB_PERSONAL_ACCESS_TOKEN"] = gh_token


def apply_backend_config(env_manager=None):
    """根据 user_config.yaml 中的 backend 设置应用对应 URL 和模型"""
    cfg = config.load_user_config()
    backend = cfg.get("backend", "deepseek")

    if backend == "deepseek" and not os.environ.get("ANTHROPIC_BASE_URL"):
        os.environ["ANTHROPIC_BASE_URL"] = "https://api.deepseek.com/anthropic"
    elif backend == "anthropic":
        os.environ.pop("ANTHROPIC_BASE_URL", None)  # 使用 Anthropic 默认 URL
    elif backend == "openai":
        os.environ["ANTHROPIC_BASE_URL"] = "https://api.openai.com/v1"
    # 自定义后端由 user_config.yaml 中的 env.ANTHROPIC_BASE_URL 处理
