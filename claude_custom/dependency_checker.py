"""
前置依赖检测 — git / npm / curl / gh / python
缺失时友好提示而非静默失败
"""

import shutil
import subprocess
import sys
from dataclasses import dataclass
from typing import Optional


@dataclass
class Dependency:
    name: str
    command: str
    required: bool = True
    install_hint: str = ""
    version_arg: str = "--version"


DEPENDENCIES = [
    Dependency("git", "git", True, "https://git-scm.com/download/win"),
    Dependency("npm", "npm", True, "https://nodejs.org/ (推荐安装 Node.js LTS)"),
    Dependency("curl", "curl", False, "Windows 10+ 自带，或 https://curl.se/windows/"),
    Dependency("gh", "gh", False, "winget install GitHub.cli  或  https://cli.github.com/"),
    Dependency("pwsh", "pwsh", False, "winget install Microsoft.PowerShell"),
]


def check_command(cmd: str) -> Optional[str]:
    """检查命令是否可用，返回路径或 None"""
    found = shutil.which(cmd)
    if found:
        return found
    # Windows 上尝试 where
    try:
        result = subprocess.run(["where", cmd], capture_output=True, text=True, timeout=5)
        if result.returncode == 0 and result.stdout.strip():
            return result.stdout.strip().split("\n")[0]
    except Exception:
        pass
    return None


def check_all() -> dict[str, dict]:
    """
    检查所有依赖，返回结果字典
    {name: {available: bool, path: str|None, required: bool, hint: str}}
    """
    results = {}
    for dep in DEPENDENCIES:
        path = check_command(dep.command)
        version = None
        if path:
            try:
                result = subprocess.run([dep.command, dep.version_arg],
                                        capture_output=True, text=True, timeout=5)
                version = (result.stdout or result.stderr).strip().split("\n")[0]
            except Exception:
                pass
        results[dep.name] = {
            "available": path is not None,
            "path": path,
            "required": dep.required,
            "hint": dep.install_hint,
            "version": version,
        }
    # Python 自身
    results["python"] = {
        "available": True,
        "path": sys.executable,
        "required": True,
        "hint": "",
        "version": f"Python {sys.version_info.major}.{sys.version_info.minor}",
    }
    return results


def print_dependency_report(results: dict) -> int:
    """打印依赖检查报告，返回缺失数量"""
    missing = 0
    print("\n  [依赖检查] 正在检查依赖工具...\n")
    for name, info in results.items():
        status = "[OK]" if info["available"] else "[缺失]"
        ver = f" — {info['version']}" if info.get("version") else ""
        required = "(必需)" if info["required"] else "(可选)"
        print(f"  {status} {name} {required}{ver}")
        if not info["available"] and info["required"]:
            print(f"         安装: {info['hint']}")
            missing += 1
    print()
    return missing
