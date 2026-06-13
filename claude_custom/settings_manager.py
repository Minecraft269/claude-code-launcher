"""
settings.json 安全读写
- 启动前注入 API Key（供 daemon 读取）
- 退出前清理（try/finally 保证）
- 修改前自动备份
"""

import json
import os
import sys
from datetime import datetime, timezone
from pathlib import Path
from typing import Optional

from . import config

BACKUP_MAX_COUNT = 10


def _backup() -> None:
    """备份当前 settings.json"""
    if not config.SETTINGS_JSON.exists():
        return
    backup_dir = config.CONFIG_DIR / "backups"
    backup_dir.mkdir(parents=True, exist_ok=True)
    ts = datetime.now(timezone.utc).strftime("%Y%m%d_%H%M%S")
    backup_path = backup_dir / f"settings_{ts}.json"
    try:
        backup_path.write_bytes(config.SETTINGS_JSON.read_bytes())
        # 清理旧备份
        backups = sorted(backup_dir.glob("settings_*.json"), key=lambda p: p.stat().st_mtime, reverse=True)
        for old in backups[BACKUP_MAX_COUNT:]:
            old.unlink(missing_ok=True)
    except (IOError, PermissionError) as e:
        print(f"  [警告] 备份 settings.json 失败: {e}", file=sys.stderr)


def load_settings() -> dict:
    """读取 settings.json 内容"""
    if config.SETTINGS_JSON.exists():
        try:
            return json.loads(config.SETTINGS_JSON.read_text(encoding="utf-8"))
        except json.JSONDecodeError as e:
            print(f"  [警告] settings.json 损坏: {e}，使用空配置", file=sys.stderr)
        except (IOError, PermissionError) as e:
            print(f"  [警告] 无法读取 settings.json: {e}", file=sys.stderr)
    return {}


def save_settings(data: dict) -> bool:
    """写入 settings.json"""
    try:
        config.SETTINGS_JSON.write_text(
            json.dumps(data, indent=2, ensure_ascii=False),
            encoding="utf-8"
        )
        return True
    except Exception as e:
        print(f"[警告] 无法写入 settings.json: {e}")
        return False


class ApiKeyInjector:
    """
    API Key 注入器 — 上下文管理器
    用法:
        with ApiKeyInjector(api_key):
            launch_cc()
        # 退出时自动清理
    """

    def __init__(self, api_key: str):
        self._api_key = api_key
        self._injected = False
        self._original_content: Optional[str] = None

    def __enter__(self):
        if not self._api_key:
            return self
        try:
            # 备份原始内容
            if config.SETTINGS_JSON.exists():
                self._original_content = config.SETTINGS_JSON.read_text(encoding="utf-8")

            _backup()
            settings = load_settings()
            if "env" not in settings:
                settings["env"] = {}
            settings["env"]["ANTHROPIC_API_KEY"] = self._api_key
            if save_settings(settings):
                self._injected = True
                print("  [注入] ANTHROPIC_API_KEY 已写入 settings.json（daemon 可读）")
        except Exception as e:
            print(f"  [警告] API Key 注入失败: {e}")
        return self

    def __exit__(self, exc_type, exc_val, exc_tb):
        if not self._injected:
            return False

        try:
            if self._original_content is not None:
                # 恢复原始内容
                config.SETTINGS_JSON.write_text(self._original_content, encoding="utf-8")
            else:
                # 删除我们添加的 key
                settings = load_settings()
                env = settings.get("env", {})
                if "ANTHROPIC_API_KEY" in env:
                    del env["ANTHROPIC_API_KEY"]
                    if not env:
                        del settings["env"]
                    save_settings(settings)

            print("  [清理] ANTHROPIC_API_KEY 已从 settings.json 移除")
        except Exception as e:
            print(f"  [警告] 无法清理 settings.json: {e}")
        return False
