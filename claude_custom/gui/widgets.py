"""
公共 GUI 组件
"""

from PySide6.QtWidgets import (
    QWidget, QVBoxLayout, QHBoxLayout, QLabel, QPushButton, QFrame
)
from PySide6.QtCore import Qt
from PySide6.QtGui import QFont, QColor


class StatusIndicator(QWidget):
    """状态指示灯（绿/黄/红）"""

    def __init__(self, parent=None):
        super().__init__(parent)
        self.setFixedSize(12, 12)
        self._color = QColor("#4CAF50")  # 绿色默认

    def set_status(self, ok: bool):
        self._color = QColor("#4CAF50") if ok else QColor("#F44336")
        self.update()

    def paintEvent(self, event):
        from PySide6.QtGui import QPainter, QBrush
        painter = QPainter(self)
        painter.setRenderHint(QPainter.Antialiasing)
        painter.setBrush(QBrush(self._color))
        painter.setPen(Qt.NoPen)
        painter.drawEllipse(2, 2, 8, 8)


class SectionHeader(QLabel):
    """分区标题"""

    def __init__(self, text: str, parent=None):
        super().__init__(text, parent)
        font = QFont()
        font.setBold(True)
        font.setPointSize(11)
        self.setFont(font)


class ActionButton(QPushButton):
    """统一样式的操作按钮"""

    def __init__(self, text: str, color: str = "#2196F3", parent=None):
        super().__init__(text, parent)
        self.setStyleSheet(f"""
            QPushButton {{
                background-color: {color};
                color: white;
                border: none;
                padding: 8px 16px;
                border-radius: 4px;
                font-weight: bold;
            }}
            QPushButton:hover {{
                opacity: 0.9;
            }}
            QPushButton:pressed {{
                background-color: {self._darken(color)};
            }}
        """)

    @staticmethod
    def _darken(hex_color: str) -> str:
        """简单变暗"""
        r = int(hex_color[1:3], 16)
        g = int(hex_color[3:5], 16)
        b = int(hex_color[5:7], 16)
        factor = 0.8
        return f"#{int(r*factor):02X}{int(g*factor):02X}{int(b*factor):02X}"
