"""
Claude Code 配置 GUI — 独立入口（无控制台窗口）
双击启动或通过 claude-custom --gui 调用
"""

import sys
import os

# 确保 .bin 在路径中
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))

try:
    from claude_custom.gui.main_window import MainWindow
    from PySide6.QtWidgets import QApplication

    app = QApplication(sys.argv)
    app.setApplicationName("Claude Code Launcher")
    window = MainWindow()
    window.show()
    sys.exit(app.exec())
except ImportError as e:
    # 使用 MessageBox 显示错误（需要 tkinter，Python 自带）
    import tkinter.messagebox as mb
    mb.showerror(
        "依赖缺失",
        f"PySide6 未安装。\n\n请运行: pip install -r requirements.txt\n\n错误: {e}"
    )
    sys.exit(1)
