"""
插件管理 Tab
"""

from PySide6.QtWidgets import (
    QWidget, QVBoxLayout, QHBoxLayout, QLabel, QPushButton,
    QTableWidget, QTableWidgetItem, QHeaderView, QMessageBox,
    QFileDialog,
)
from PySide6.QtCore import Qt

from ..plugin_manager import list_plugins, export_plugins, import_plugins
from ..updater import check_plugin_updates, update_plugins


class PluginsTab(QWidget):
    """插件管理"""

    def __init__(self, main_window):
        super().__init__()
        self._mw = main_window

        layout = QVBoxLayout(self)
        layout.setSpacing(8)

        layout.addWidget(QLabel("已安装的 Claude Code 插件。"))

        self._table = QTableWidget(0, 4)
        self._table.setHorizontalHeaderLabels(["名称", "版本", "来源", "路径"])
        self._table.horizontalHeader().setSectionResizeMode(1, QHeaderView.Stretch)
        self._table.horizontalHeader().setSectionResizeMode(3, QHeaderView.Stretch)
        self._table.setEditTriggers(QTableWidget.NoEditTriggers)
        layout.addWidget(self._table)

        btn_row = QHBoxLayout()
        self._btn_refresh = QPushButton("🔄 刷新")
        self._btn_refresh.clicked.connect(self._refresh)
        self._btn_check = QPushButton("🔍 检查更新")
        self._btn_check.clicked.connect(self._on_check_updates)
        self._btn_update = QPushButton("⬆ 更新全部")
        self._btn_update.clicked.connect(self._on_update)
        self._btn_export = QPushButton("📤 导出")
        self._btn_export.clicked.connect(self._on_export)
        self._btn_import = QPushButton("📥 导入")
        self._btn_import.clicked.connect(self._on_import)
        btn_row.addWidget(self._btn_refresh)
        btn_row.addWidget(self._btn_check)
        btn_row.addWidget(self._btn_update)
        btn_row.addWidget(self._btn_export)
        btn_row.addWidget(self._btn_import)
        btn_row.addStretch()
        layout.addLayout(btn_row)

        self._refresh()

    def _refresh(self):
        plugins = list_plugins()
        self._table.setRowCount(len(plugins))
        for row, p in enumerate(plugins):
            self._table.setItem(row, 0, QTableWidgetItem(p["name"]))
            self._table.setItem(row, 1, QTableWidgetItem(p["version"]))
            self._table.setItem(row, 2, QTableWidgetItem(p["source"]))
            self._table.setItem(row, 3, QTableWidgetItem(p.get("path", "")))

    def _on_check_updates(self):
        self._mw.set_status("正在检查插件更新...")
        try:
            updates = check_plugin_updates()
            if updates:
                names = "\n".join(u["key"] for u in updates)
                QMessageBox.information(self, "插件更新", f"发现 {len(updates)} 个更新:\n{names}")
            else:
                QMessageBox.information(self, "插件更新", "所有插件已是最新")
        except Exception as e:
            QMessageBox.warning(self, "检查失败", str(e))
        self._mw.set_status("检查完成")

    def _on_update(self):
        self._mw.set_status("正在更新插件...")
        try:
            update_plugins()
        except Exception as e:
            QMessageBox.warning(self, "更新失败", str(e))
        self._refresh()
        self._mw.set_status("更新完成")

    def _on_export(self):
        path, _ = QFileDialog.getSaveFileName(self, "导出插件列表", "plugins_export.json", "JSON (*.json)")
        if path:
            export_plugins(path)

    def _on_import(self):
        path, _ = QFileDialog.getOpenFileName(self, "导入插件列表", "", "JSON (*.json)")
        if path:
            import_plugins(path)
            self._refresh()
