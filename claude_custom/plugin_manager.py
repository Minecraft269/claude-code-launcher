"""
插件管理 — Marketplace + Git 源插件
导出/导入插件列表
"""

import json
import subprocess
from datetime import datetime
from pathlib import Path
from typing import Optional

from . import config


def list_plugins() -> list[dict]:
    """列出所有已安装插件"""
    plugins = []

    # Marketplace 安装的
    if config.INSTALLED_JSON.exists():
        try:
            data = json.loads(config.INSTALLED_JSON.read_text(encoding="utf-8"))
            for key, info_list in data.get("plugins", {}).items():
                info = info_list[0] if isinstance(info_list, list) else info_list
                plugins.append({
                    "name": key,
                    "version": info.get("version", "?"),
                    "source": "marketplace",
                    "path": info.get("installPath", ""),
                })
        except Exception:
            pass

    # Git 源插件
    if config.PLUGINS_DIR.exists():
        for p_dir in config.PLUGINS_DIR.iterdir():
            if not p_dir.is_dir() or p_dir.name in ("cache", "marketplaces", "backups"):
                continue
            if (p_dir / ".git").exists():
                try:
                    branch = subprocess.run(
                        ["git", "rev-parse", "--abbrev-ref", "HEAD"],
                        cwd=str(p_dir), capture_output=True, text=True, timeout=5
                    ).stdout.strip()
                    commit = subprocess.run(
                        ["git", "rev-parse", "--short", "HEAD"],
                        cwd=str(p_dir), capture_output=True, text=True, timeout=5
                    ).stdout.strip()
                except Exception:
                    branch = "?"
                    commit = "?"
                plugins.append({
                    "name": p_dir.name,
                    "version": f"{branch}@{commit}",
                    "source": "git",
                    "path": str(p_dir),
                })
            else:
                plugins.append({
                    "name": p_dir.name,
                    "version": "local",
                    "source": "local",
                    "path": str(p_dir),
                })

    return plugins


def export_plugins(output_file: str) -> bool:
    """导出已安装插件列表为 JSON"""
    plugins = list_plugins()
    export_data = {
        "exported_at": datetime.now().isoformat(),
        "plugins": plugins,
    }
    try:
        Path(output_file).write_text(
            json.dumps(export_data, indent=2, ensure_ascii=False),
            encoding="utf-8"
        )
        print(f"  [导出] 插件列表已导出到: {output_file}")
        return True
    except Exception as e:
        print(f"  [错误] 导出失败: {e}")
        return False


def import_plugins(input_file: str, force: bool = False) -> bool:
    """从 JSON 导入并安装插件"""
    try:
        data = json.loads(Path(input_file).read_text(encoding="utf-8"))
        plugins = data.get("plugins", [])
    except Exception as e:
        print(f"  [错误] 无法读取导入文件: {e}")
        return False

    if not plugins:
        print("  [信息] 导入文件中没有插件数据")
        return False

    exe = config.resolve_exe_path()
    if not exe:
        print("  [错误] CC 可执行文件未找到，无法安装 marketplace 插件")
        return False

    success = 0
    for p in plugins:
        if p.get("source") == "marketplace":
            print(f"  安装 {p['name']}...", end="")
            try:
                result = subprocess.run(
                    [str(exe), "plugin", "install", p["name"]] + (["--force"] if force else []),
                    capture_output=True, text=True, timeout=60
                )
                if result.returncode == 0:
                    print(" [OK]")
                    success += 1
                else:
                    print(f" [失败] {result.stderr.strip()}")
            except Exception as e:
                print(f" [失败] {e}")
        elif p.get("source") == "git":
            print(f"  [跳过] git 插件需手动克隆: {p['name']} ({p.get('path', '')})")

    print(f"\n  [完成] {success}/{len(plugins)} 个插件已安装")
    return success > 0
