"""
诊断 Tab — 日志查看、缓存清理、路径检查、依赖检测
"""

from PySide6.QtWidgets import (
    QWidget, QVBoxLayout, QHBoxLayout, QLabel, QPushButton,
    QTextEdit, QGroupBox, QMessageBox,
)
from PySide6.QtCore import Qt

from .. import config
from ..dependency_checker import check_all, print_dependency_report
from pathlib import Path


class DiagnosticsTab(QWidget):
    """诊断工具"""

    def __init__(self, main_window):
        super().__init__()
        self._mw = main_window

        layout = QVBoxLayout(self)
        layout.setSpacing(8)

        # ── 路径检查 ──
        path_group = QGroupBox("配置路径")
        path_layout = QVBoxLayout(path_group)
        self._txt_paths = QTextEdit()
        self._txt_paths.setReadOnly(True)
        self._txt_paths.setMaximumHeight(250)
        path_layout.addWidget(self._txt_paths)
        btn_path = QPushButton("🔄 刷新路径")
        btn_path.clicked.connect(self._refresh_paths)
        path_layout.addWidget(btn_path)
        layout.addWidget(path_group)

        # ── 依赖 ──
        dep_group = QGroupBox("依赖检测")
        dep_layout = QVBoxLayout(dep_group)
        self._txt_deps = QTextEdit()
        self._txt_deps.setReadOnly(True)
        self._txt_deps.setMaximumHeight(200)
        dep_layout.addWidget(self._txt_deps)
        btn_dep = QPushButton("🔍 检查依赖")
        btn_dep.clicked.connect(self._check_deps)
        dep_layout.addWidget(btn_dep)
        layout.addWidget(dep_group)

        # ── 清理 ──
        clean_group = QGroupBox("缓存清理")
        clean_layout = QVBoxLayout(clean_group)
        clean_layout.addWidget(QLabel("清理 Claude Code 的缓存、会话和历史数据。"))
        btn_clean = QPushButton("🗑 清理缓存和会话")
        btn_clean.clicked.connect(self._on_clean)
        clean_layout.addWidget(btn_clean)
        layout.addWidget(clean_group)

        layout.addStretch()

        # 首次加载
        self._refresh_paths()
        self._check_deps()

    def _refresh_paths(self):
        lines = []
        items = [
            ("根目录", config.ROOT_DIR),
            ("主目录", config.MAIN_DIR),
            ("配置目录", config.CONFIG_DIR),
            ("settings.json", config.SETTINGS_JSON),
            ("可执行文件", str(config.resolve_exe_path() or "未找到")),
            ("插件目录", config.PLUGINS_DIR),
            ("Skills 目录", config.SKILLS_DIR),
            ("用户配置", config.USER_CONFIG_FILE),
        ]
        for name, path_entry in items:
            p = Path(path_entry)
            ok = "✅" if p.exists() else "❌"
            lines.append(f"{ok} {name}: {p}")
        self._txt_paths.setText("\n".join(lines))

    def _check_deps(self):
        results = check_all()
        lines = []
        for name, info in results.items():
            status = "✅" if info["available"] else "❌"
            lines.append(f"{status} {name}: {info['version'] or '未安装'}")
        self._txt_deps.setText("\n".join(lines))

    def _on_clean(self):
        reply = QMessageBox.warning(
            self, "确认清理", "将清理 CC 的缓存和会话数据。\n确定继续？",
            QMessageBox.Yes | QMessageBox.No, QMessageBox.No
        )
        if reply == QMessageBox.Yes:
            from ..diagnostics import reset_cc
            reset_cc(force=True)
            QMessageBox.information(self, "完成", "清理完成")
