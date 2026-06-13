"""
GUI 初始化
"""


def launch_gui():
    """启动配置 GUI（独立进程入口）"""
    try:
        from PySide6.QtWidgets import QApplication
        from .main_window import MainWindow

        app = QApplication([])
        app.setApplicationName("Claude Code Launcher")
        window = MainWindow()
        window.show()
        app.exec()
    except ImportError:
        print("[错误] PySide6 未安装。请运行: pip install PySide6")
        print("GUI 需要 PySide6 库支持。")
        print("您仍然可以使用 CLI 模式: claude-custom [参数]")
        raise SystemExit(1)
