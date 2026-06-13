"""
环境变量编辑器 Tab
"""

from PySide6.QtWidgets import (
    QWidget, QVBoxLayout, QHBoxLayout, QLabel, QPushButton,
    QTableWidget, QTableWidgetItem, QHeaderView, QMessageBox,
    QLineEdit, QDialog, QDialogButtonBox, QFormLayout,
)
from PySide6.QtCore import Qt
from PySide6.QtGui import QColor, QBrush

from ..env_manager import get_env_manager, ENV_VAR_SPECS


class EnvTab(QWidget):
    """环境变量编辑器"""

    def __init__(self, main_window):
        super().__init__()
        self._mw = main_window
        self._env = get_env_manager()

        layout = QVBoxLayout(self)
        layout.setSpacing(8)

        # ── 说明 ──
        layout.addWidget(QLabel("修改 CC 环境变量。绿色=已修改，白色=原始值。"))

        # ── 表格 ──
        self._table = QTableWidget(0, 5)  # 变量名 | 当前值 | 原始值 | 分组 | 说明
        self._table.setHorizontalHeaderLabels(["变量名", "当前值", "原始值", "分组", "说明"])
        self._table.horizontalHeader().setSectionResizeMode(1, QHeaderView.Stretch)
        self._table.horizontalHeader().setSectionResizeMode(2, QHeaderView.Stretch)
        self._table.setEditTriggers(QTableWidget.NoEditTriggers)
        self._table.doubleClicked.connect(self._edit_cell)
        layout.addWidget(self._table)

        # ── 按钮 ──
        btn_row = QHBoxLayout()
        self._btn_edit = QPushButton("✏ 编辑选中")
        self._btn_edit.clicked.connect(self._edit_selected)
        self._btn_reset = QPushButton("↩ 重置为原始值")
        self._btn_reset.clicked.connect(self._reset_selected)
        self._btn_default = QPushButton("🔁 重置为默认值")
        self._btn_default.clicked.connect(self._reset_to_default)
        btn_row.addWidget(self._btn_edit)
        btn_row.addWidget(self._btn_reset)
        btn_row.addWidget(self._btn_default)
        btn_row.addStretch()
        layout.addLayout(btn_row)

        self._refresh_table()

    def _refresh_table(self):
        """刷新表格"""
        states = self._env.get_all()
        self._table.setRowCount(len(states))
        for row, s in enumerate(states):
            spec = s.spec

            # 变量名
            self._table.setItem(row, 0, QTableWidgetItem(spec.key))

            # 当前值
            cur_val = s.current_value or ""
            if spec.sensitive and cur_val:
                cur_val = "***"
            cur_item = QTableWidgetItem(cur_val)
            if s.is_modified:
                cur_item.setBackground(QBrush(QColor("#E8F5E9")))
            self._table.setItem(row, 1, cur_item)

            # 原始值
            orig_val = s.original_value or ""
            if spec.sensitive and orig_val:
                orig_val = "***"
            self._table.setItem(row, 2, QTableWidgetItem(orig_val or "(未设置)"))

            # 分组
            self._table.setItem(row, 3, QTableWidgetItem(spec.group))

            # 说明
            self._table.setItem(row, 4, QTableWidgetItem(spec.description))

    def _edit_cell(self, index):
        self._edit_selected()

    def _edit_selected(self):
        row = self._table.currentRow()
        if row < 0:
            QMessageBox.information(self, "提示", "请先选中一行")
            return

        key = self._table.item(row, 0).text()
        state = self._env.get(key)
        if not state:
            return

        dialog = EnvEditDialog(key, state.spec.description,
                               state.current_value or "",
                               state.original_value or "",
                               state.spec.default,
                               state.spec.sensitive,
                               self)
        if dialog.exec():
            new_val = dialog.value()
            self._env.set(key, new_val)
            self._refresh_table()

    def _reset_selected(self):
        row = self._table.currentRow()
        if row < 0:
            return
        key = self._table.item(row, 0).text()
        self._env.reset(key)
        self._refresh_table()

    def _reset_to_default(self):
        row = self._table.currentRow()
        if row < 0:
            return
        key = self._table.item(row, 0).text()
        self._env.reset_to_default(key)
        self._refresh_table()


class EnvEditDialog(QDialog):
    """环境变量编辑对话框"""

    def __init__(self, key: str, desc: str, current: str,
                 original: str, default: str, sensitive: bool, parent=None):
        super().__init__(parent)
        self.setWindowTitle(f"编辑 {key}")
        self._sensitive = sensitive

        layout = QFormLayout(self)
        layout.addRow("说明:", QLabel(desc))
        layout.addRow("原始值:", QLabel(original or "(未设置)"))

        self._txt_value = QLineEdit()
        if sensitive:
            self._txt_value.setEchoMode(QLineEdit.Password)
        self._txt_value.setText(current)
        self._txt_value.setPlaceholderText(default or "留空则不设置")
        layout.addRow("新值:", self._txt_value)

        btn_box = QDialogButtonBox(QDialogButtonBox.Ok | QDialogButtonBox.Cancel)
        btn_box.accepted.connect(self.accept)
        btn_box.rejected.connect(self.reject)
        layout.addRow(btn_box)

    def value(self) -> str:
        return self._txt_value.text()
