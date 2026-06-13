"""
网络请求 — HTTP 重试 + 超时 + 镜像切换
"""

import json
import subprocess
import sys
import time
import urllib.request
import urllib.error
from typing import Optional


NPM_MIRROR = "https://registry.npmmirror.com"
NPM_OFFICIAL = "https://registry.npmjs.org"

RETRY_COUNT = 3
RETRY_BASE_DELAY = 1  # seconds, exponential backoff
DEFAULT_TIMEOUT = 10


def http_get(url: str, timeout: int = DEFAULT_TIMEOUT) -> Optional[str]:
    """HTTP GET 请求，带指数退避重试，全部失败返回 None"""
    last_error = None
    for attempt in range(RETRY_COUNT):
        try:
            req = urllib.request.Request(url, headers={"User-Agent": "claude-custom-launcher"})
            with urllib.request.urlopen(req, timeout=timeout) as resp:
                return resp.read().decode("utf-8")
        except Exception as e:
            last_error = e
            if attempt < RETRY_COUNT - 1:
                delay = RETRY_BASE_DELAY * (2 ** attempt)
                time.sleep(delay)
    # 所有重试耗尽，返回 None（调用者自行处理）
    print(f"  [网络] HTTP GET {url} 失败（{RETRY_COUNT}次重试后）: {last_error}", file=sys.stderr)
    return None


def check_network() -> bool:
    """检查网络连通性（快速 ping）"""
    hosts = ["registry.npmjs.org", "api.deepseek.com", "registry.npmmirror.com"]
    for host in hosts:
        try:
            result = subprocess.run(
                ["ping", "-n", "1", "-w", "2000", host],
                capture_output=True, text=True
            )
            if result.returncode == 0:
                return True
        except Exception:
            continue
    return False


def fetch_npm_latest(package: str, use_mirror: bool = False) -> Optional[str]:
    """获取 npm 包的最新版本号"""
    registry = NPM_MIRROR if use_mirror else NPM_OFFICIAL
    for attempt in range(2):  # 主源 + 镜像回退
        url = f"{registry}/{package}/latest"
        try:
            data = http_get(url)
            if data:
                pkg = json.loads(data)
                return pkg.get("version")
        except (json.JSONDecodeError, urllib.error.URLError, OSError) as e:
            print(f"  [网络] 获取版本失败 ({registry}): {e}", file=sys.stderr)
        if attempt == 0 and not use_mirror:
            registry = NPM_MIRROR  # 镜像回退
    return None
