"""
CC 启动器 — subprocess 调用 claude.exe，stdio 透传
"""

import os
import subprocess
import sys
from pathlib import Path
from typing import Optional

from . import config
from .auth_manager import setup_daemon_bypass, apply_backend_config
from .settings_manager import ApiKeyInjector
from .env_manager import get_env_manager


def _check_binary(exe_path: Path) -> bool:
    """检查二进制文件健康状态"""
    if not exe_path.exists():
        return False
    # 文件大小检查
    if exe_path.stat().st_size < 1000000:
        return False
    # 尝试运行 --version
    try:
        result = subprocess.run(
            [str(exe_path), "--version"],
            capture_output=True, text=True, timeout=10,
            env={**os.environ, "CLAUDE_CODE_SIMPLE": "1"}  # 避免 daemon 启动
        )
        return result.returncode == 0 and "error" not in result.stdout.lower()
    except Exception:
        return False


def launch_cc(
    passthru_args: list[str] = None,
    work_dir: Optional[str] = None,
    model: Optional[str] = None,
    effort: Optional[str] = None,
    lang: Optional[str] = None,
    api_key: Optional[str] = None,
    init_project: bool = False,
    skip_check: bool = False,
) -> int:
    """
    启动 Claude Code。

    参数:
        passthru_args: 透传给 CC 的参数列表
        work_dir: 工作目录
        model: 模型覆盖
        effort: Effort 级别覆盖
        lang: 语言覆盖
        api_key: API Key 覆盖
        init_project: --init
        skip_check: 跳过启动前检查

    返回:
        CC 的退出码
    """
    try:
        exe_path = config.get_claude_exe()
    except FileNotFoundError as e:
        print(f"\n{e}", file=sys.stderr)
        return 1

    # ── 1. 环境变量 ────────────────────────────────────
    env_manager = get_env_manager()
    env_manager.apply_user_config()

    # 用户配置中的 backend URL/模型
    apply_backend_config(env_manager)

    # 命令行覆盖
    if model:
        os.environ["ANTHROPIC_MODEL"] = model
    if effort:
        os.environ["CLAUDE_CODE_EFFORT_LEVEL"] = effort
    if lang:
        os.environ["CLAUDE_LANGUAGE"] = lang

    # Daemon 绕过（核心）
    setup_daemon_bypass(api_key or "")

    # 配置目录
    cfg = config.load_user_config()
    os.environ.setdefault("CLAUDE_CONFIG_DIR", str(config.CONFIG_DIR))

    # ── 2. 启动前检查（交互式更新确认）──────────────────
    if not skip_check:
        _prelaunch_interactive_check(mirror=config.load_user_config().get("mirror", True))

    # ── 3. 启动前验证 ──────────────────────────────────
    if not skip_check:
        print("\n  [环境] 启动前验证:")
        for key in ("ANTHROPIC_BASE_URL", "ANTHROPIC_MODEL", "CLAUDE_CONFIG_DIR", "CLAUDE_CODE_EFFORT_LEVEL"):
            val = os.environ.get(key, "(未设置)")
            print(f"    {key} = {val}")
        if os.environ.get("ANTHROPIC_API_KEY"):
            print("    ANTHROPIC_API_KEY = ***")

    # ── 3. 工作目录 ────────────────────────────────────
    if work_dir:
        work_path = Path(work_dir)
        if not work_path.exists():
            work_path.mkdir(parents=True, exist_ok=True)
        os.chdir(str(work_path))

    # ── 4. CC 参数 ─────────────────────────────────────
    cc_args = list(passthru_args or [])
    if init_project:
        cc_args.append("--init")

    # ── 5. 启动（含 API Key 注入）───────────────────────
    api_key_val = api_key or os.environ.get("ANTHROPIC_API_KEY", "")

    print(f"""
{"="*44}
  启动 Claude Code（{cfg.get('backend', 'deepseek')} 后端）
{"="*44}
  配置目录: {os.environ.get('CLAUDE_CONFIG_DIR', '')}
  模型: {os.environ.get('ANTHROPIC_MODEL', '')}
  Effort: {os.environ.get('CLAUDE_CODE_EFFORT_LEVEL', '')}
""")

    with ApiKeyInjector(api_key_val):
        try:
            result = subprocess.run(
                [str(exe_path)] + cc_args,
                env=os.environ,
                # 透传 stdio 实现交互
            )
            return result.returncode
        except FileNotFoundError:
            print(f"\n[错误] CC 可执行文件未找到: {exe_path}", file=sys.stderr)
            print("请运行 claude-custom --fix --mirror 修复", file=sys.stderr)
            return 1
        except KeyboardInterrupt:
            print("\n[中断] 用户取消")
            return 130


def check_binary_health() -> bool:
    """公开的二进制健康检查"""
    try:
        return _check_binary(config.get_claude_exe())
    except FileNotFoundError:
        return False


def _prelaunch_interactive_check(mirror: bool = True):
    """启动前交互式检查更新（需用户确认同意后才执行）"""
    from .updater import check_cc_update, check_binary_health as updater_health

    print()
    print("正在检查更新...")

    cc_update = check_cc_update(mirror=mirror)
    if cc_update:
        print()
        answer = input("  有新版本可用，是否升级？[Y/n] ")
        if answer == "" or answer.strip().lower().startswith("y"):
            print()
            from .updater import update_cc
            try:
                update_cc(mirror=mirror)
            except Exception:
                print("  镜像源失败，切换官方源重试...")
                try:
                    update_cc(mirror=False)
                except Exception as e:
                    print(f"  [跳过] 升级失败: {e}")
        else:
            print("  [跳过] 已推迟升级")

    print()
    print("正在检查二进制文件...")
    if not updater_health():
        print("  [警告] 二进制文件损坏或缺失")
        answer = input("  立即修复？[Y/n] ")
        if answer == "" or answer.strip().lower().startswith("y"):
            print()
            from .updater import fix_binary
            try:
                fix_binary(mirror=mirror)
            except Exception:
                print("  镜像源失败，切换官方源重试...")
                try:
                    fix_binary(mirror=False)
                except Exception as e:
                    print(f"  [跳过] 修复失败: {e}")
        else:
            print("  [跳过] 已推迟修复")
    else:
        print("  [OK] 二进制文件正常")

    print()
    print("启动前检查完成。")
    print()
