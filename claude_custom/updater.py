"""
CC 升级/修复 + 插件/Skills 更新
统一行为：update = npm install @latest, fix = 重装当前版本
"""

import json
import os
import subprocess
from pathlib import Path
from typing import Optional

from . import config
from . import network as net


# ── CC 版本 ────────────────────────────────────────────────


def get_cc_version() -> str:
    """读取实际安装的 CC 版本号"""
    version = "?"
    # 优先从 node_modules 读取
    installed_pkg = config.MAIN_DIR / "node_modules" / "@anthropic-ai" / "claude-code" / "package.json"
    if installed_pkg.exists():
        try:
            pkg = json.loads(installed_pkg.read_text(encoding="utf-8"))
            version = pkg.get("version", "?")
        except Exception:
            pass
    # 回退：从根 package.json 的 dependencies
    if version == "?" and config.PKG_JSON.exists():
        try:
            pkg = json.loads(config.PKG_JSON.read_text(encoding="utf-8"))
            version = pkg.get("dependencies", {}).get("@anthropic-ai/claude-code", "?")
        except Exception:
            pass
    # 清理 ^/~/
    if version.startswith("^") or version.startswith("~"):
        version = version[1:]
    return version


def check_binary_health() -> bool:
    """检查 CC 可执行文件是否健康"""
    exe = config.resolve_exe_path()
    if not exe:
        return False
    if exe.stat().st_size < 1000000:
        return False
    try:
        result = subprocess.run(
            [str(exe), "--version"],
            capture_output=True, text=True, timeout=10,
            env={**os.environ, "CLAUDE_CODE_SIMPLE": "1"}
        )
        return result.returncode == 0 and "error" not in result.stdout.lower()
    except Exception:
        return False


# ── CC 更新 ────────────────────────────────────────────────


def check_cc_update(mirror: bool = False) -> Optional[dict]:
    """检查 CC 新版本"""
    print("  [检查] 正在检查 CC 版本...")
    current = get_cc_version()
    print(f"    当前版本: v{current}")

    latest = net.fetch_npm_latest("@anthropic-ai/claude-code", use_mirror=mirror)
    if not latest:
        print("    [警告] 无法获取最新版本（网络问题）")
        return None

    print(f"    最新版本: v{latest}")
    if current != latest and current != "?":
        print(f"    [升级] v{current} → v{latest} 可用")
        return {"current": current, "latest": latest}
    else:
        print("    [OK] 已是最新版本")
        return None


def _npm_install_core(version_spec: str, mirror: bool) -> subprocess.CompletedProcess:
    """在 MAIN_DIR 中执行 npm install（共享核心逻辑）"""
    if not config.MAIN_DIR.exists():
        raise FileNotFoundError(f"主目录不存在: {config.MAIN_DIR}")

    registry = net.NPM_MIRROR if mirror else net.NPM_OFFICIAL
    try:
        return subprocess.run(
            ["npm", "install", version_spec, f"--registry={registry}"],
            cwd=str(config.MAIN_DIR),
            capture_output=False,
            timeout=300,
        )
    except subprocess.TimeoutExpired:
        raise TimeoutError("npm install 超时（5分钟）")


def update_cc(mirror: bool = False):
    """升级 CC 到最新版本"""
    tag = "镜像源" if mirror else "官方源"
    print(f"  [升级-{tag}] 正在升级 Claude Code...")

    try:
        result = _npm_install_core("@anthropic-ai/claude-code@latest", mirror)
        if result.returncode == 0:
            new_ver = get_cc_version()
            print(f"  [完成] 已升级到 v{new_ver}")
        else:
            raise RuntimeError("npm install 返回非零退出码")
    except Exception as e:
        raise RuntimeError(f"升级出错: {e}")


def fix_binary(mirror: bool = False):
    """修复二进制（仅重装当前版本，不升级）"""
    tag = "镜像源" if mirror else "官方源"
    print(f"  [修复-{tag}] 正在重新安装 Claude Code 二进制...")

    current = get_cc_version()
    version_spec = f"@anthropic-ai/claude-code@{current}" if current != "?" else "@anthropic-ai/claude-code@latest"

    try:
        result = _npm_install_core(version_spec, mirror)
        if result.returncode == 0 and check_binary_health():
            print("  [完成] 二进制已重新安装成功")
        else:
            raise RuntimeError("重装后二进制仍然异常")
    except Exception as e:
        raise RuntimeError(f"修复出错: {e}")


# ── 插件更新 ────────────────────────────────────────────────


def _check_marketplace_updates(plugins: dict) -> list[dict]:
    """检查 marketplace 插件的版本更新"""
    updates = []

    for plugin_key, info_list in plugins.items():
        info = info_list[0] if isinstance(info_list, list) else info_list
        current_ver = info.get("version", "?")
        print(f"    检查 {plugin_key} (v{current_ver})...", end="")

        latest_ver = None
        market_dirs = [
            config.USR_PLUGIN_DIR / "marketplaces",
            config.PLUGINS_DIR / "marketplaces",
        ]
        for market_dir in market_dirs:
            if not market_dir.exists():
                continue
            for mf in market_dir.rglob("marketplace.json"):
                try:
                    mkt = json.loads(mf.read_text(encoding="utf-8"))
                    if plugin_key in mkt.get("plugins", {}):
                        latest_ver = mkt["plugins"][plugin_key].get("version")
                        break
                except Exception:
                    pass
            if latest_ver:
                break

        if latest_ver and latest_ver != current_ver:
            print(f" v{current_ver} → v{latest_ver} [有更新]")
            updates.append({"key": plugin_key, "current": current_ver, "latest": latest_ver, "type": "marketplace"})
        else:
            print(" 已是最新")

    return updates


def _check_git_updates() -> list[dict]:
    """检查 git 源插件的提交落后情况"""
    updates = []

    if not config.PLUGINS_DIR.exists():
        return updates

    for p_dir in config.PLUGINS_DIR.iterdir():
        if not p_dir.is_dir() or p_dir.name in ("cache", "marketplaces", "backups"):
            continue
        if not (p_dir / ".git").exists():
            continue

        try:
            subprocess.run(["git", "fetch", "origin"], cwd=str(p_dir),
                           capture_output=True, timeout=15)
            current = subprocess.run(["git", "rev-parse", "--short", "HEAD"],
                                     cwd=str(p_dir), capture_output=True, text=True).stdout.strip()

            default_branch = _get_default_branch(str(p_dir))
            behind_result = subprocess.run(
                ["git", "rev-list", "--count", f"HEAD..origin/{default_branch}"],
                cwd=str(p_dir), capture_output=True, text=True
            )
            behind = behind_result.stdout.strip()

            if behind.isdigit() and int(behind) > 0:
                print(f"       {p_dir.name} ({current}): [落后] {behind} 个提交")
                updates.append({"key": p_dir.name, "type": "git", "behind": int(behind), "path": str(p_dir)})
            else:
                print(f"       {p_dir.name} ({current}): [OK] 已是最新")
        except Exception as e:
            print(f"       {p_dir.name}: [警告] 检查出错: {e}")

    return updates


def check_plugin_updates() -> list[dict]:
    """检查所有已安装插件的更新（marketplace + git）"""
    print("  [插件] 正在检查插件更新...")
    updates = []

    # Marketplace 插件
    if config.INSTALLED_JSON.exists():
        try:
            installed = json.loads(config.INSTALLED_JSON.read_text(encoding="utf-8"))
            plugins = installed.get("plugins", {})
        except Exception:
            plugins = {}
    else:
        plugins = {}

    updates.extend(_check_marketplace_updates(plugins))
    updates.extend(_check_git_updates())
    return updates


def update_plugins(updates: list[dict] = None):
    """更新所有可更新的插件"""
    if updates is None:
        updates = check_plugin_updates()

    if not updates:
        print("  [OK] 所有插件已是最新")
        return

    print(f"\n  发现 {len(updates)} 个更新:")

    # Marketplace
    market_updates = [u for u in updates if u.get("type") != "git"]
    for u in market_updates:
        print(f"  [marketplace] {u['key']}: v{u['current']} → v{u['latest']}")
        exe = config.resolve_exe_path()
        if exe:
            try:
                subprocess.run([str(exe), "plugin", "install", u["key"], "--force"],
                               capture_output=True, timeout=60)
                print(f"    [OK]")
            except Exception as e:
                print(f"    [失败] {e}")

    # Git
    git_updates = [u for u in updates if u.get("type") == "git"]
    for u in git_updates:
        p_dir = u["path"]
        print(f"  [git] {u['key']}: 落后 {u['behind']} 提交")
        try:
            default_branch = _get_default_branch(p_dir)
            # stash → pull → pop
            stash_needed = False
            status = subprocess.run(["git", "status", "--porcelain"], cwd=p_dir,
                                    capture_output=True, text=True).stdout.strip()
            if status:
                subprocess.run(["git", "stash"], cwd=p_dir, capture_output=True, timeout=10)
                stash_needed = True

            subprocess.run(["git", "pull", "origin", default_branch], cwd=p_dir,
                           capture_output=False, timeout=60)

            if stash_needed:
                subprocess.run(["git", "stash", "pop"], cwd=p_dir, capture_output=True, timeout=10)

            print(f"    [OK]")
        except Exception as e:
            print(f"    [失败] {e}")


def _get_default_branch(repo_path: str) -> str:
    """动态获取远程默认分支"""
    try:
        result = subprocess.run(
            ["git", "symbolic-ref", "refs/remotes/origin/HEAD", "--short"],
            cwd=repo_path, capture_output=True, text=True, timeout=5
        )
        if result.returncode == 0:
            branch = result.stdout.strip()
            return branch.replace("origin/", "")
    except Exception:
        pass
    return "main"  # 默认回退
