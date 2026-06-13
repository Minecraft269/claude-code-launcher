"""
Skills 管理 — 目录扫描与完整性检查
"""

from pathlib import Path

from . import config


def check_skills() -> dict:
    """
    检查 Skills 目录完整性
    返回: {total, has_readme, has_skill, dirs: [...]}
    """
    print("  [Skills] 正在检查 Skills...")

    if not config.SKILLS_DIR.exists():
        print("    [警告] Skills 目录不存在")
        return {"total": 0, "has_readme": 0, "has_skill": 0, "dirs": []}

    skill_dirs = sorted([
        d for d in config.SKILLS_DIR.iterdir()
        if d.is_dir() and not d.name.startswith(".") and d.name not in ("docs", "scripts", "cache", "backups")
    ])

    total = len(skill_dirs)
    has_readme = 0
    has_skill = 0
    dirs_info = []

    for d in skill_dirs:
        md_files = {f.name for f in d.glob("*.md")}
        is_readme = "README.md" in md_files
        is_skill = "SKILL.md" in md_files
        if is_readme:
            has_readme += 1
        if is_skill:
            has_skill += 1
        dirs_info.append({
            "name": d.name,
            "path": str(d),
            "has_readme": is_readme,
            "has_skill": is_skill,
            "md_files": sorted(md_files),
        })

    print(f"    总计: {total} 个 Skill 目录")
    print(f"    含 README.md: {has_readme}")
    print(f"    含 SKILL.md: {has_skill}")
    print("    [信息] Skills 为本地文件，需手动更新")

    return {
        "total": total,
        "has_readme": has_readme,
        "has_skill": has_skill,
        "dirs": dirs_info,
    }


def list_skills() -> list[dict]:
    """获取 Skills 列表（供 GUI 使用）"""
    if not config.SKILLS_DIR.exists():
        return []

    result = []
    for d in sorted(config.SKILLS_DIR.iterdir()):
        if not d.is_dir() or d.name.startswith(".") or d.name in ("docs", "scripts", "cache", "backups"):
            continue
        md_files = {f.name for f in d.glob("*.md")}
        result.append({
            "name": d.name,
            "path": str(d),
            "has_readme": "README.md" in md_files,
            "has_skill": "SKILL.md" in md_files,
            "md_count": len(md_files),
        })
    return result
