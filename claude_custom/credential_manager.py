"""
API Key 安全存储
使用 keyring 库（若可用）或回退到文件存储
"""

import os
from pathlib import Path

from . import config

SERVICE_NAME = "claude-custom-launcher"
ACCOUNT_NAME = "anthropic-api-key"


def get_api_key() -> str:
    """
    获取 API Key，优先级：
    1. 环境变量 ANTHROPIC_API_KEY
    2. 环境变量 DEEPSEEK_API_KEY
    3. keyring / Windows Credential Manager
    4. .api_key 文件
    """
    # 1. 环境变量
    for ek in ("ANTHROPIC_API_KEY", "DEEPSEEK_API_KEY"):
        val = os.environ.get(ek)
        if val:
            return val

    # 2. keyring
    try:
        import keyring
        val = keyring.get_password(SERVICE_NAME, ACCOUNT_NAME)
        if val:
            return val
    except Exception:
        pass

    # 3. .api_key 文件
    if config.API_KEY_FILE.exists():
        try:
            return config.API_KEY_FILE.read_text(encoding="utf-8").strip()
        except Exception:
            pass

    return ""


def store_api_key(key: str) -> bool:
    """安全存储 API Key"""
    try:
        import keyring
        keyring.set_password(SERVICE_NAME, ACCOUNT_NAME, key)
        return True
    except Exception:
        pass

    # 回退到文件
    try:
        config.API_KEY_FILE.write_text(key, encoding="utf-8")
        # 设置文件权限（仅 Windows）
        try:
            import subprocess
            subprocess.run(["icacls", str(config.API_KEY_FILE), "/inheritance:r", "/grant:r", f"{os.environ.get('USERNAME', '%USERNAME%')}:(R)"],
                           capture_output=True, check=False)
        except Exception:
            pass
        return True
    except Exception:
        return False


def delete_api_key() -> bool:
    """删除已存储的 API Key"""
    try:
        import keyring
        keyring.delete_password(SERVICE_NAME, ACCOUNT_NAME)
    except Exception:
        pass

    if config.API_KEY_FILE.exists():
        try:
            config.API_KEY_FILE.unlink()
        except Exception:
            pass
    return True
