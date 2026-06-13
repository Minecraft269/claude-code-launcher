"""
诊断工具 — 版本检查、环境变量、日志查看、缓存清理、全面检查、一键更新
"""

import os
import sys
from datetime import datetime
from pathlib import Path

from . import config
from .credential_manager import get_api_key


def show_version_info():
    """显示完整版本和环境信息"""
    from .updater import get_cc_version, check_binary_health

    v = get_cc_version()
    exe_ok = check_binary_health()
    exe_path = config.resolve_exe_path()

    print()
    print(f"  Claude Code 版本: v{v}")
    print(f"  可执行文件: {exe_path}")
    print(f"  状态: {'正常' if exe_ok else '异常'}")
    print(f"  根目录: {config.ROOT_DIR}")
    print(f"  配置目录: {config.CONFIG_DIR}")
    print(f"  插件目录: {config.PLUGINS_DIR}")
    print(f"  Skills 目录: {config.SKILLS_DIR}")
    print()


def show_env_vars():
    """显示 CC 相关环境变量"""
    print()
    print("  [环境变量] Claude Code 环境变量")
    print()

    keys = [
        "ANTHROPIC_BASE_URL", "ANTHROPIC_MODEL",
        "ANTHROPIC_DEFAULT_OPUS_MODEL", "ANTHROPIC_DEFAULT_SONNET_MODEL",
        "ANTHROPIC_DEFAULT_HAIKU_MODEL", "CLAUDE_CODE_SUBAGENT_MODEL",
        "CLAUDE_CODE_EFFORT_LEVEL", "CLAUDE_CONFIG_DIR",
        "CLAUDE_LANGUAGE", "CLAUDE_CODE_SIMPLE",
        "ANTHROPIC_API_KEY", "ANTHROPIC_AUTH_TOKEN",
        "DEEPSEEK_API_KEY", "GITHUB_PERSONAL_ACCESS_TOKEN",
    ]

    for key in keys:
        val = os.environ.get(key)
        if val:
            display = "***" if "KEY" in key or "TOKEN" in key else val
            print(f"  {key} = {display}")
        else:
            print(f"  {key} = (未设置)")
    print()


def show_config_paths():
    """显示所有 CC 相关路径及状态"""
    print()
    print("  [配置] Claude Code 路径一览")
    print()

    items = [
        ("根目录 (Root)", config.ROOT_DIR),
        ("主目录 (npm)", config.MAIN_DIR),
        ("配置目录 (Config)", config.CONFIG_DIR),
        ("设置文件 (settings.json)", config.SETTINGS_JSON),
        ("可执行文件 (Binary)", str(config.resolve_exe_path() or "未找到")),
        ("插件目录 (Plugins)", config.PLUGINS_DIR),
        ("Skills 目录", config.SKILLS_DIR),
        ("会话目录 (Sessions)", config.CONFIG_DIR / "sessions"),
        ("用户插件 (User plugins)", config.USR_PLUGIN_DIR),
    ]

    for name, path in items:
        path_obj = Path(path)
        exists = path_obj.exists()
        icon = "[OK]" if exists else "[缺失]"
        print(f"  {icon} {name:<25} {path}")
    print()


def show_logs(lines: int = 20):
    """显示最近日志"""
    patterns = [
        config.CONFIG_DIR / "cache" / "*.log",
        config.CONFIG_DIR / "*.log",
        Path(os.environ.get("USERPROFILE", ".")) / ".claude" / "*.log",
        Path(os.environ.get("TEMP", ".")) / "claude*.log",
    ]

    log_files = []
    for pattern in patterns:
        try:
            log_files.extend(pattern.parent.glob(pattern.name))
        except Exception:
            pass

    if not log_files:
        print("  [日志] 未找到日志文件")
        return

    log_files.sort(key=lambda f: f.stat().st_mtime, reverse=True)

    print()
    print("  [日志] 最近的日志文件:")
    for f in log_files:
        mtime = datetime.fromtimestamp(f.stat().st_mtime).strftime("%Y-%m-%d %H:%M:%S")
        print(f"    {mtime}  {f.name} [{f.stat().st_size} 字节]")

    latest = log_files[0]
    print()
    print(f"  [日志] 显示 {latest.name} 末尾 {lines} 行:")
    print()

    try:
        content = latest.read_text(encoding="utf-8", errors="replace")
        last_lines = content.split("\n")[-lines:]
        for line in last_lines:
            print(f"    {line}")
    except Exception as e:
        print(f"    （无法读取日志: {e}）")
    print()


def reset_cc(force: bool = False):
    """清理缓存和历史"""
    print()
    print("  [清理] 正在清理 Claude Code 缓存和会话...")
    print()

    targets = [
        (config.CONFIG_DIR / "cache", "缓存 (cache)"),
        (config.CONFIG_DIR / "sessions", "会话 (sessions)"),
        (config.CONFIG_DIR / "history.jsonl", "历史 (history)"),
        (config.CONFIG_DIR / "telemetry", "遥测 (telemetry)"),
        (config.CONFIG_DIR / "paste-cache", "粘贴缓存"),
        (config.CONFIG_DIR / "file-history", "文件历史"),
    ]

    existing = [(p, lbl) for p, lbl in targets if p.exists()]
    if not existing:
        print("  [信息] 没有需要清理的内容")
        return

    print(f"  发现 {len(existing)} 项可清理:")
    for p, lbl in existing:
        size = "?"
        try:
            if p.is_dir():
                total = sum(f.stat().st_size for f in p.rglob("*") if f.is_file())
                size = f"{total / 1024 / 1024:.1f} MB"
            else:
                size = f"{p.stat().st_size / 1024:.1f} KB"
        except Exception:
            pass
        print(f"    - {lbl}: {p} ({size})")
    print()

    if not force:
        confirm = input("  确认清理以上项目？[y/N] ")
        if confirm.strip().lower() not in ("y", "yes"):
            print("  [取消] 清理已取消")
            return

    ok = 0
    fail = 0
    for p, lbl in existing:
        try:
            if p.is_dir():
                for item in p.iterdir():
                    if item.is_dir():
                        import shutil
                        shutil.rmtree(str(item), ignore_errors=True)
                    else:
                        item.unlink(missing_ok=True)
                print(f"    [OK] 已清理 {lbl}")
            else:
                p.unlink(missing_ok=True)
                print(f"    [OK] 已删除 {lbl}")
            ok += 1
        except Exception as e:
            print(f"    [失败] {lbl}: {e}")
            fail += 1

    print()
    print(f"  [完成] {ok} 项已清理，{fail} 项失败")


def do_check():
    """全面检查：版本 + 插件 + Skills"""
    from .updater import check_cc_update, check_plugin_updates
    from .skill_manager import check_skills

    print()
    print("=" * 44)
    print("  Claude Code 全面检查")
    print("=" * 44)
    print()

    show_version_info()
    cc_update = check_cc_update(mirror=True)
    plugin_updates = check_plugin_updates()
    skills_info = check_skills()

    print()
    print("=" * 44)
    print("  总结")
    print("=" * 44)

    if cc_update:
        print(f"  [升级] CC: v{cc_update['current']} → v{cc_update['latest']}")
    else:
        print("  [OK] CC: 已是最新")

    if plugin_updates:
        print(f"  [更新] 插件: {len(plugin_updates)} 个可用")
    else:
        print("  [OK] 插件: 已是最新")

    print(f"  Skills: {skills_info['total']} 个已安装")
    print()


def upgrade_all(mirror: bool = True, force: bool = False):
    """一键更新全部（CC + 插件 + Skills）"""
    from .updater import check_cc_update, update_cc, check_plugin_updates, update_plugins
    from .skill_manager import check_skills

    print()
    print("=" * 44)
    print("  一键更新全部")
    print("=" * 44)
    print()

    # CC
    cc_update = check_cc_update(mirror=mirror)
    if cc_update:
        update_cc(mirror=mirror)

    # 插件
    print()
    plugin_updates = check_plugin_updates()
    if plugin_updates:
        update_plugins(plugin_updates)

    # Skills（报告状态）
    print()
    check_skills()

    print()
    print("  [完成] 一键更新完成")
