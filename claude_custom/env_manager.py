"""
环境变量管理器 — 读取/设置/恢复/追踪原始值
GUI 中展示修改前后对比
"""

import os
from dataclasses import dataclass, field
from typing import Optional

from . import config

# ── 支持的 CC 环境变量 ─────────────────────────────────────


@dataclass
class EnvVarSpec:
    """环境变量规格定义"""
    key: str
    default: str
    description: str
    sensitive: bool = False
    group: str = "模型"


# 所有 CC 相关变量定义
ENV_VAR_SPECS = [
    # ── 后端连接 ──
    EnvVarSpec("ANTHROPIC_BASE_URL", "", "API 基础 URL（留空使用后端默认）", group="后端连接"),
    # ── 认证 ──
    EnvVarSpec("ANTHROPIC_API_KEY", "", "API 认证密钥", sensitive=True, group="认证"),
    EnvVarSpec("ANTHROPIC_AUTH_TOKEN", "", "Auth Token（daemon 用，自动同步 API Key）", sensitive=True, group="认证"),
    EnvVarSpec("DEEPSEEK_API_KEY", "", "DeepSeek API Key（自动映射到 ANTHROPIC_API_KEY）", sensitive=True, group="认证"),
    EnvVarSpec("GITHUB_PERSONAL_ACCESS_TOKEN", "", "GitHub Personal Access Token（从 gh CLI 自动获取）", sensitive=True, group="认证"),
    # ── 模型 ──
    EnvVarSpec("ANTHROPIC_MODEL", "", "默认主模型", group="模型"),
    EnvVarSpec("ANTHROPIC_DEFAULT_OPUS_MODEL", "", "Opus 级别模型", group="模型"),
    EnvVarSpec("ANTHROPIC_DEFAULT_SONNET_MODEL", "", "Sonnet 级别模型", group="模型"),
    EnvVarSpec("ANTHROPIC_DEFAULT_HAIKU_MODEL", "", "Haiku 级别模型", group="模型"),
    EnvVarSpec("CLAUDE_CODE_SUBAGENT_MODEL", "", "子代理默认模型", group="模型"),
    # ── 行为 ──
    EnvVarSpec("CLAUDE_CODE_EFFORT_LEVEL", "", "Effort 级别（low/medium/high/xhigh/max）", group="行为"),
    EnvVarSpec("CLAUDE_LANGUAGE", "", "界面语言（zh/en 等）", group="行为"),
    # ── 路径 ──
    EnvVarSpec("CLAUDE_CONFIG_DIR", str(config.CONFIG_DIR), "CC 配置目录", group="路径"),
    # ── 高级 ──
    EnvVarSpec("CLAUDE_CODE_SIMPLE", "", "跳过 OAuth/Keychain（第三方后端建议设为 1）", group="高级"),
]


@dataclass
class EnvVarState:
    """单个环境变量的状态"""
    spec: EnvVarSpec
    original_value: Optional[str]  # 启动时的原始值
    current_value: Optional[str]   # 当前值（可能被修改）
    is_modified: bool = False


class EnvManager:
    """环境变量管理器"""

    def __init__(self):
        self._snapshot: dict[str, EnvVarState] = {}
        self._capture_original()

    def _capture_original(self):
        """快照所有 CC 相关变量的原始值"""
        for spec in ENV_VAR_SPECS:
            original = os.environ.get(spec.key)
            self._snapshot[spec.key] = EnvVarState(
                spec=spec,
                original_value=original,
                current_value=original,
            )

    def get_all(self) -> list[EnvVarState]:
        """获取所有变量状态"""
        return list(self._snapshot.values())

    def get(self, key: str) -> Optional[EnvVarState]:
        """获取单个变量状态"""
        return self._snapshot.get(key)

    def set(self, key: str, value: str):
        """设置环境变量值"""
        if key not in self._snapshot:
            # 动态添加
            spec = EnvVarSpec(key, "", "自定义变量")
            self._snapshot[key] = EnvVarState(spec=spec, original_value=None, current_value=value, is_modified=True)
        else:
            self._snapshot[key].current_value = value
            self._snapshot[key].is_modified = (value != self._snapshot[key].original_value)
        os.environ[key] = value

    def reset(self, key: str):
        """重置为原始值"""
        if key in self._snapshot:
            orig = self._snapshot[key].original_value
            self._snapshot[key].current_value = orig
            self._snapshot[key].is_modified = False
            if orig is not None:
                os.environ[key] = orig
            else:
                os.environ.pop(key, None)

    def reset_all(self):
        """重置所有变量"""
        for key in self._snapshot:
            self.reset(key)

    def reset_to_default(self, key: str):
        """重置为默认值"""
        if key in self._snapshot:
            default = self._snapshot[key].spec.default
            self._snapshot[key].current_value = default
            self._snapshot[key].is_modified = (default != self._snapshot[key].original_value)
            if default:
                os.environ[key] = default
            else:
                os.environ.pop(key, None)

    def apply_user_config(self):
        """应用 user_config.yaml 中的环境变量"""
        cfg = config.load_user_config()
        for key, val in cfg.get("env", {}).items():
            if val:  # 只设置非空值
                self.set(key, val)

    def to_dict(self) -> dict[str, str]:
        """导出当前环境变量为 dict"""
        return {k: v.current_value for k, v in self._snapshot.items() if v.current_value is not None}


# ── 全局单例 ────────────────────────────────────────────────

_env_manager: Optional[EnvManager] = None


def get_env_manager() -> EnvManager:
    global _env_manager
    if _env_manager is None:
        _env_manager = EnvManager()
    return _env_manager
