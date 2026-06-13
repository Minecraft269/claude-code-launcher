"""
仪表盘 Tab — 版本、状态概览、一键操作
"""

from PySide6.QtWidgets import (
    QWidget, QVBoxLayout, QHBoxLayout, QLabel, QPushButton,
    QGroupBox, QGridLayout, QFrame, QScrollArea, QMessageBox,
)
from PySide6.QtCore import Qt

from .. import config
from ..updater import get_cc_version, check_binary_health, check_cc_update, check_plugin_updates
from ..skill_manager import check_skills


class DashboardTab(QWidget):
    """仪表盘主页"""

    def __init__(self, main_window):
        super().__init__()
        self._mw = main_window

        scroll = QScrollArea()
        scroll.setWidgetResizable(True)
        scroll.setFrameShape(QFrame.NoFrame)

        container = QWidget()
        layout = QVBoxLayout(container)
        layout.setSpacing(12)

        # ── 版本状态 ──
        ver_group = QGroupBox("版本状态")
        ver_layout = QGridLayout(ver_group)
        self._lbl_version = QLabel("--")
        self._lbl_status = QLabel("--")
        self._lbl_backend = QLabel("--")
        self._lbl_exe = QLabel("--")
        ver_layout.addWidget(QLabel("CC 版本:"), 0, 0)
        ver_layout.addWidget(self._lbl_version, 0, 1)
        ver_layout.addWidget(QLabel("二进制状态:"), 1, 0)
        ver_layout.addWidget(self._lbl_status, 1, 1)
        ver_layout.addWidget(QLabel("后端:"), 2, 0)
        ver_layout.addWidget(self._lbl_backend, 2, 1)
        ver_layout.addWidget(QLabel("可执行文件:"), 3, 0)
        ver_layout.addWidget(self._lbl_exe, 3, 1)
        layout.addWidget(ver_group)

        # ── 快速操作 ──
        action_group = QGroupBox("快速操作")
        action_layout = QVBoxLayout(action_group)
        row1 = QHBoxLayout()
        self._btn_check = QPushButton("🔍 全面检查")
        self._btn_check.clicked.connect(self._on_check)
        self._btn_fix = QPushButton("🔧 修复二进制")
        self._btn_fix.clicked.connect(self._on_fix)
        self._btn_upgrade = QPushButton("⬆ 一键更新")
        self._btn_upgrade.clicked.connect(self._on_upgrade)
        row1.addWidget(self._btn_check)
        row1.addWidget(self._btn_fix)
        row1.addWidget(self._btn_upgrade)
        action_layout.addLayout(row1)
        layout.addWidget(action_group)

        # ── 统计 ──
        stats_group = QGroupBox("统计")
        stats_layout = QGridLayout(stats_group)
        self._lbl_plugin_count = QLabel("--")
        self._lbl_skill_count = QLabel("--")
        self._lbl_update_count = QLabel("--")
        stats_layout.addWidget(QLabel("已安装插件:"), 0, 0)
        stats_layout.addWidget(self._lbl_plugin_count, 0, 1)
        stats_layout.addWidget(QLabel("已安装 Skills:"), 1, 0)
        stats_layout.addWidget(self._lbl_skill_count, 1, 1)
        stats_layout.addWidget(QLabel("待更新:"), 2, 0)
        stats_layout.addWidget(self._lbl_update_count, 2, 1)
        layout.addWidget(stats_group)

        layout.addStretch()
        scroll.setWidget(container)

        main_layout = QVBoxLayout(self)
        main_layout.addWidget(scroll)

    def refresh(self):
        """刷新所有数据显示"""
        cfg = config.load_user_config()

        # 版本
        v = get_cc_version()
        self._lbl_version.setText(f"v{v}")

        # 二进制
        ok = check_binary_health()
        self._lbl_status.setText("✅ 正常" if ok else "❌ 异常")
        self._lbl_status.setStyleSheet("color: green;" if ok else "color: red;")

        # 后端
        self._lbl_backend.setText(cfg.get("backend", "deepseek"))

        # 可执行文件
        exe = config.resolve_exe_path()
        self._lbl_exe.setText(str(exe) if exe else "未找到")
        self._lbl_exe.setStyleSheet("color: red;" if not exe else "")

        # 插件数
        from ..plugin_manager import list_plugins
        plugins = list_plugins()
        self._lbl_plugin_count.setText(str(len(plugins)))

        # Skills
        skills = check_skills()
        self._lbl_skill_count.setText(str(skills["total"]))

        # 更新
        try:
            updates = check_plugin_updates()
            self._lbl_update_count.setText(f"{len(updates)} 个可用")
        except Exception:
            self._lbl_update_count.setText("检查失败")

    def _on_check(self):
        from ..diagnostics import do_check
        self._mw.set_status("正在执行全面检查...")
        do_check()
        self._mw.set_status("全面检查完成")
        self.refresh()

    def _on_fix(self):
        from ..updater import fix_binary
        self._mw.set_status("正在修复二进制...")
        try:
            fix_binary(mirror=True)
            self._mw.set_status("修复完成")
        except Exception as e:
            QMessageBox.critical(self, "修复失败", str(e))
            self._mw.set_status(f"修复失败: {e}")
        self.refresh()

    def _on_upgrade(self):
        from ..diagnostics import upgrade_all
        self._mw.set_status("正在一键更新...")
        try:
            upgrade_all(mirror=True)
            self._mw.set_status("一键更新完成")
        except Exception as e:
            QMessageBox.critical(self, "更新失败", str(e))
            self._mw.set_status(f"更新失败: {e}")
        self.refresh()
