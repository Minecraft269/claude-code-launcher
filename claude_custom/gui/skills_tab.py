"""
Skills 管理 Tab
"""

from PySide6.QtWidgets import (
    QWidget, QVBoxLayout, QHBoxLayout, QLabel, QPushButton,
    QTableWidget, QTableWidgetItem, QHeaderView, QMessageBox,
)
from PySide6.QtCore import Qt

from ..skill_manager import list_skills, check_skills


class SkillsTab(QWidget):
    """Skills 管理"""

    def __init__(self, main_window):
        super().__init__()
        self._mw = main_window

        layout = QVBoxLayout(self)
        layout.setSpacing(8)

        layout.addWidget(QLabel("已安装的 Skills 列表。检测 SKILL.md 和 README.md 完整性。"))

        self._table = QTableWidget(0, 4)
        self._table.setHorizontalHeaderLabels(["名称", "路径", "SKILL.md", "README.md"])
        self._table.horizontalHeader().setSectionResizeMode(1, QHeaderView.Stretch)
        self._table.setEditTriggers(QTableWidget.NoEditTriggers)
        layout.addWidget(self._table)

        btn_row = QHBoxLayout()
        self._btn_refresh = QPushButton("🔄 刷新")
        self._btn_refresh.clicked.connect(self._refresh)
        self._btn_check = QPushButton("🔍 完整性检查")
        self._btn_check.clicked.connect(self._on_check)
        btn_row.addWidget(self._btn_refresh)
        btn_row.addWidget(self._btn_check)
        btn_row.addStretch()
        layout.addLayout(btn_row)

        self._refresh()

    def _refresh(self):
        try:
            skills = list_skills()
        except Exception as e:
            QMessageBox.warning(self, "Skills 加载失败", str(e))
            skills = []
        self._table.setRowCount(len(skills))
        for row, s in enumerate(skills):
            self._table.setItem(row, 0, QTableWidgetItem(s["name"]))
            self._table.setItem(row, 1, QTableWidgetItem(s["path"]))
            sk_md = QTableWidgetItem("OK" if s["has_skill"] else "X")
            sk_md.setTextAlignment(Qt.AlignCenter)
            self._table.setItem(row, 2, sk_md)
            rd_md = QTableWidgetItem("OK" if s["has_readme"] else "--")
            rd_md.setTextAlignment(Qt.AlignCenter)
            self._table.setItem(row, 3, rd_md)

    def _on_check(self):
        try:
            result = check_skills()
            QMessageBox.information(
                self, "Skills 完整性检查",
                f"总计 {result['total']} 个，SKILL.md: {result['has_skill']}，README.md: {result['has_readme']}"
            )
        except Exception as e:
            QMessageBox.warning(self, "检查失败", str(e))
        self._refresh()
