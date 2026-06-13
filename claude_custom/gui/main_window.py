"""
GUI 主窗口 — Tab 容器
"""

from PySide6.QtWidgets import (
    QMainWindow, QTabWidget, QWidget, QVBoxLayout, QStatusBar, QLabel,
    QMenuBar, QMessageBox,
)
from PySide6.QtCore import Qt, QTimer
from PySide6.QtGui import QAction

from .. import __version__


class MainWindow(QMainWindow):
    """Claude Code 配置 GUI 主窗口"""

    def __init__(self):
        super().__init__()
        self.setWindowTitle(f"Claude Code Launcher v{__version__}")
        self.setMinimumSize(900, 600)
        self.resize(1000, 700)

        self._setup_menu()
        self._setup_tabs()
        self._setup_statusbar()

        # 启动时刷新仪表盘
        QTimer.singleShot(100, self._refresh_dashboard)

    def _setup_menu(self):
        """菜单栏"""
        menubar = self.menuBar()

        # 文件菜单
        file_menu = menubar.addMenu("文件(&F)")
        refresh_action = QAction("刷新(&R)", self)
        refresh_action.triggered.connect(self._refresh_dashboard)
        file_menu.addAction(refresh_action)
        file_menu.addSeparator()
        quit_action = QAction("退出(&Q)", self)
        quit_action.triggered.connect(self.close)
        file_menu.addAction(quit_action)

        # 帮助菜单
        help_menu = menubar.addMenu("帮助(&H)")
        about_action = QAction("关于(&A)", self)
        about_action.triggered.connect(self._show_about)
        help_menu.addAction(about_action)

    def _setup_tabs(self):
        """Tab 布局"""
        tabs = QTabWidget()
        tabs.setDocumentMode(True)

        # 各 Tab 延迟导入以避免循环依赖
        from .dashboard_tab import DashboardTab
        from .launch_tab import LaunchTab
        from .env_tab import EnvTab
        from .plugins_tab import PluginsTab
        from .skills_tab import SkillsTab
        from .diagnostics_tab import DiagnosticsTab

        self._dashboard = DashboardTab(self)
        self._launch_tab = LaunchTab(self)
        self._env_tab = EnvTab(self)
        self._plugins_tab = PluginsTab(self)
        self._skills_tab = SkillsTab(self)
        self._diagnostics_tab = DiagnosticsTab(self)

        tabs.addTab(self._dashboard, "🏠 仪表盘")
        tabs.addTab(self._launch_tab, "🚀 启动")
        tabs.addTab(self._env_tab, "⚙ 环境变量")
        tabs.addTab(self._plugins_tab, "🧩 插件")
        tabs.addTab(self._skills_tab, "📚 Skills")
        tabs.addTab(self._diagnostics_tab, "🔧 诊断")

        tabs.currentChanged.connect(self._on_tab_changed)
        self.setCentralWidget(tabs)

    def _setup_statusbar(self):
        """状态栏"""
        self._statusbar = QStatusBar()
        self._status_label = QLabel("就绪")
        self._statusbar.addWidget(self._status_label)
        self.setStatusBar(self._statusbar)

    def _refresh_dashboard(self):
        """刷新仪表盘数据"""
        self._dashboard.refresh()
        self._status_label.setText("数据已刷新")

    def _on_tab_changed(self, index):
        """Tab 切换时刷新"""
        pass

    def _show_about(self):
        """关于对话框"""
        QMessageBox.about(
            self, "关于 Claude Code Launcher",
            f"<h3>Claude Code Launcher v{__version__}</h3>"
            f"<p>Claude Code 定制启动器（Python 重写版）</p>"
            f"<p>支持多后端、插件管理、环境配置、一键诊断</p>"
        )

    def set_status(self, text: str):
        self._status_label.setText(text)
