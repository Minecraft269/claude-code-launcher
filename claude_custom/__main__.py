"""
CLI 入口 — 参数路由
用法: python -m claude_custom [选项] [-- CC 参数...]

核心规则：
- 无参数       → 直接启动 CC
- 自定义参数   → 管理操作
- 其他参数     → 透传给 CC
"""

import sys
import os

# 确保 .bin 在 sys.path 中（双击 .pyw 时需要）
_SCRIPT_DIR = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
if _SCRIPT_DIR not in sys.path:
    sys.path.insert(0, _SCRIPT_DIR)


def main():
    from . import config
    from .launcher import launch_cc

    # ── 参数分类 ──────────────────────────────────────────
    # 自定义 FLAG（无值）
    CUSTOM_FLAGS = {
        "--help", "-h", "--version", "-V", "--upgrade", "-U", "--fix",
        "--check", "--doctor", "--reset", "--env", "--logs", "--config",
        "--dry-run", "-n", "--skip-check", "-s", "--mirror", "--force",
        "--gui", "--init", "--upgrade-all",
    }
    # 自定义 KEY=VALUE（有值参数）
    CUSTOM_VALUED = {
        "-d", "--dir", "-l", "--lang", "-k", "--api-key",
        "-m", "--model", "-e", "--effort",
    }
    # 触发管理操作的 FLAG（含修饰符），按当前行为精确匹配
    MANAGEMENT_FLAGS = {
        "--upgrade", "-U", "--fix", "--check", "--doctor",
        "--reset", "--env", "--logs", "--config",
        "--upgrade-all",
        "--mirror", "--force",
    }

    args = sys.argv[1:]
    custom_args = {}
    passthru_args = []
    i = 0
    passthru_flag = False

    while i < len(args):
        a = args[i]

        if a == "--":
            passthru_flag = True
            i += 1
            continue
        if passthru_flag:
            passthru_args.append(a)
            i += 1
            continue

        if a in CUSTOM_FLAGS:
            custom_args[a] = True
        elif a in CUSTOM_VALUED:
            if i + 1 < len(args) and not args[i + 1].startswith("-"):
                custom_args[a] = args[i + 1]
                i += 1
            else:
                custom_args[a] = ""
        else:
            # ★ 不认识的参数全透传给 CC
            passthru_args.append(a)

        i += 1

    # ── 帮助 ──────────────────────────────────────────────
    if custom_args.get("--help") or custom_args.get("-h"):
        _print_help()
        sys.exit(0)

    # ── 版本 ──────────────────────────────────────────────
    if custom_args.get("--version") or custom_args.get("-V"):
        from .diagnostics import show_version_info
        show_version_info()
        sys.exit(0)

    # ── GUI ───────────────────────────────────────────────
    if custom_args.get("--gui"):
        from .gui import launch_gui
        launch_gui()
        sys.exit(0)

    # ── 管理操作 ──────────────────────────────────────────
    management_actions = {k: v for k, v in custom_args.items()
                         if k in MANAGEMENT_FLAGS}
    if management_actions:
        _run_management(management_actions)
        sys.exit(0)

    # ── 默认行为：启动 CC ──────────────────────────────────
    # 从自定义参数中提取覆盖值
    work_dir = custom_args.get("-d") or custom_args.get("--dir")
    lang = custom_args.get("-l") or custom_args.get("--lang")
    api_key = custom_args.get("-k") or custom_args.get("--api-key")
    model = custom_args.get("-m") or custom_args.get("--model")
    effort = custom_args.get("-e") or custom_args.get("--effort")
    init_project = bool(custom_args.get("--init"))
    skip_check = bool(custom_args.get("--skip-check") or custom_args.get("-s"))

    try:
        # Dry-run 预览模式
        if custom_args.get("--dry-run") or custom_args.get("-n"):
            _dry_run(model, effort, lang, work_dir, skip_check, passthru_args)
            sys.exit(0)

        exit_code = launch_cc(
            passthru_args=passthru_args,
            work_dir=work_dir,
            model=model,
            effort=effort,
            lang=lang,
            api_key=api_key,
            init_project=init_project,
            skip_check=skip_check,
        )
        sys.exit(exit_code)
    except FileNotFoundError as e:
        print(f"\n{e}", file=sys.stderr)
        sys.exit(1)
    except KeyboardInterrupt:
        print("\n[中断] 用户取消", file=sys.stderr)
        sys.exit(130)
    except Exception as e:
        print(f"\n[错误] 启动失败: {e}", file=sys.stderr)
        print("如需查看详细信息，请运行 claude-custom --doctor", file=sys.stderr)
        sys.exit(1)


def _run_management(actions: dict):
    """执行管理操作"""
    mirror = actions.get("--mirror", True)  # 默认使用镜像
    force = actions.get("--force", False)

    try:
        if actions.get("--upgrade-all"):
            from .diagnostics import upgrade_all
            upgrade_all(mirror=mirror, force=force)
        elif actions.get("--upgrade") or actions.get("-U"):
            from .updater import update_cc
            update_cc(mirror=mirror)
        elif actions.get("--fix"):
            from .updater import fix_binary
            fix_binary(mirror=mirror)
        elif actions.get("--check") or actions.get("--doctor"):
            from .diagnostics import do_check
            do_check()
        elif actions.get("--reset"):
            from .diagnostics import reset_cc
            reset_cc(force=force)
        elif actions.get("--env"):
            from .diagnostics import show_env_vars
            show_env_vars()
        elif actions.get("--logs"):
            from .diagnostics import show_logs
            show_logs()
        elif actions.get("--config"):
            from .diagnostics import show_config_paths
            show_config_paths()
    except (RuntimeError, FileNotFoundError, TimeoutError) as e:
        print(f"\n[错误] {e}", file=sys.stderr)
        sys.exit(1)


def _dry_run(model, effort, lang, work_dir, skip_check, passthru_args):
    """预览模式"""
    from . import config
    from .credential_manager import get_api_key

    print()
    print("  [预览模式] 将要执行:")
    print(f"  配置目录: {config.CONFIG_DIR}")
    print(f"  可执行文件: {config.resolve_exe_path()}")
    print(f"  工作目录: {work_dir or os.getcwd()}")
    print(f"  模型: {model or os.environ.get('ANTHROPIC_MODEL', '未设置')}")
    print(f"  Effort: {effort or os.environ.get('CLAUDE_CODE_EFFORT_LEVEL', '未设置')}")
    print(f"  语言: {lang or os.environ.get('CLAUDE_LANGUAGE', '未设置')}")
    print(f"  API Key: {'已设置' if get_api_key() else '未设置'}")
    print(f"  跳过检查: {'是' if skip_check else '否'}")
    print(f"  透传参数: {' '.join(passthru_args) if passthru_args else '(无)'}")
    print()


def _print_help():
    """帮助信息"""
    from . import config as cfg_module

    cfg = cfg_module.load_user_config()
    backend = cfg.get("backend", "deepseek")

    print(f"""
╔══════════════════════════════════════════════════════════╗
║       Claude Code 定制启动器（{backend} 后端）           ║
╚══════════════════════════════════════════════════════════╝

用法: claude-custom [选项] [-- CC 参数...]

直接启动:       claude-custom           → 加载配置 → 启动 CC
预览:           claude-custom -n        → 预览模式（不启动）
指定目录:       claude-custom -d <路径>  → 在指定目录启动
跳过检查:       claude-custom -s        → 跳过启动前检查

管理功能:
  -U, --upgrade     升级 Claude Code
  --fix             修复二进制
  --fix --mirror    修复（国内镜像）
  --check           全面检查（CC版本 + 插件 + Skills）
  --doctor          环境诊断
  --reset           清理缓存和会话
  --reset --force   强制清理（不确认）
  --env             显示环境变量
  --logs            查看最近日志
  --config          查看配置路径
  --gui             启动配置 GUI

启动选项:
  -m, --model <模型>  指定模型
  -e, --effort <级别> Effort 级别
  -k, --api-key ***   临时 API Key
  -d, --dir <路径>    指定工作目录
  -l, --lang <zh|en>  语言
  --init              初始化项目
  -s, --skip-check    跳过启动前检查
  -n, --dry-run       预览模式

  --mirror            使用国内镜像源
  --upgrade-all       一键更新全部（CC+插件+Skills）

配置文件: {cfg_module.USER_CONFIG_FILE}
所有 CC 原生参数（--debug, --continue, --resume, --model 等）直接透传。

示例:
  claude-custom                         直接启动
  claude-custom --fix --mirror          秒修二进制
  claude-custom -U --mirror             秒升级
  claude-custom -d /path/to/project --init    在指定目录初始化
  claude-custom -- --debug api,hooks    CC 调试模式
  claude-custom -- --model claude-opus-4-8
""")

# ── 入口 ──────────────────────────────────────────────────
if __name__ == "__main__":
    main()
