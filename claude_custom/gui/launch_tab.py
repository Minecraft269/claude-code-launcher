"""
启动配置 Tab — 预设管理 + 参数编辑
"""

from PySide6.QtWidgets import (
    QWidget, QVBoxLayout, QHBoxLayout, QLabel, QPushButton,
    QGroupBox, QLineEdit, QComboBox, QCheckBox, QFileDialog,
    QTableWidget, QTableWidgetItem, QHeaderView, QMessageBox,
)
from PySide6.QtCore import Qt

from .. import config
from ..launcher import launch_cc


class LaunchTab(QWidget):
    """启动配置"""

    def __init__(self, main_window):
        super().__init__()
        self._mw = main_window
        self._presets = {}

        layout = QVBoxLayout(self)
        layout.setSpacing(10)

        # ── 预设管理 ──
        preset_group = QGroupBox("启动预设")
        preset_layout = QVBoxLayout(preset_group)
        self._preset_table = QTableWidget(0, 2)
        self._preset_table.setHorizontalHeaderLabels(["预设名称", "详情"])
        self._preset_table.horizontalHeader().setSectionResizeMode(1, QHeaderView.Stretch)
        self._preset_table.itemDoubleClicked.connect(self._load_preset)
        preset_layout.addWidget(self._preset_table)
        layout.addWidget(preset_group)

        # ── 快速启动参数 ──
        quick_group = QGroupBox("快速启动")
        quick_layout = QVBoxLayout(quick_group)

        row1 = QHBoxLayout()
        row1.addWidget(QLabel("模型:"))
        self._cmb_model = QComboBox()
        self._cmb_model.setEditable(True)
        self._cmb_model.setPlaceholderText("留空使用默认模型")
        row1.addWidget(self._cmb_model)
        quick_layout.addLayout(row1)

        row2 = QHBoxLayout()
        row2.addWidget(QLabel("Effort:"))
        self._cmb_effort = QComboBox()
        self._cmb_effort.addItems(["max", "xhigh", "high", "medium", "low"])
        self._cmb_effort.setCurrentText("max")
        row2.addWidget(self._cmb_effort)
        row2.addWidget(QLabel("  语言:"))
        self._cmb_lang = QComboBox()
        self._cmb_lang.addItems(["zh", "en"])
        row2.addWidget(self._cmb_lang)
        quick_layout.addLayout(row2)

        row3 = QHBoxLayout()
        row3.addWidget(QLabel("目录:"))
        self._txt_dir = QLineEdit()
        self._txt_dir.setPlaceholderText("留空=当前目录")
        btn_browse = QPushButton("浏览...")
        btn_browse.clicked.connect(self._browse_dir)
        row3.addWidget(self._txt_dir)
        row3.addWidget(btn_browse)
        quick_layout.addLayout(row3)

        row4 = QHBoxLayout()
        self._chk_skip = QCheckBox("跳过启动前检查")
        self._chk_init = QCheckBox("初始化项目 (--init)")
        row4.addWidget(self._chk_skip)
        row4.addWidget(self._chk_init)
        row4.addStretch()
        quick_layout.addLayout(row4)

        layout.addWidget(quick_group)

        # ── 启动按钮 ──
        btn_row = QHBoxLayout()
        self._btn_launch = QPushButton("🚀 启动 Claude Code")
        self._btn_launch.setStyleSheet("""
            QPushButton {
                background-color: #4CAF50; color: white; border: none;
                padding: 12px 24px; border-radius: 6px; font-size: 14px; font-weight: bold;
            }
            QPushButton:hover { background-color: #43A047; }
        """)
        self._btn_launch.clicked.connect(self._on_launch)
        self._btn_dry = QPushButton("预览模式")
        self._btn_dry.clicked.connect(self._on_dryrun)
        btn_row.addWidget(self._btn_launch)
        btn_row.addWidget(self._btn_dry)
        layout.addLayout(btn_row)

        layout.addStretch()
        self._load_presets()

    def _browse_dir(self):
        d = QFileDialog.getExistingDirectory(self, "选择工作目录")
        if d:
            self._txt_dir.setText(d)

    def _get_params(self) -> dict:
        return {
            "model": self._cmb_model.currentText() or None,
            "effort": self._cmb_effort.currentText() or None,
            "lang": self._cmb_lang.currentText() or None,
            "work_dir": self._txt_dir.text() or None,
            "skip_check": self._chk_skip.isChecked(),
            "init_project": self._chk_init.isChecked(),
        }

    def _on_launch(self):
        p = self._get_params()
        self._mw.set_status("启动中...")
        self._mw.hide()
        try:
            launch_cc(
                model=p["model"], effort=p["effort"], lang=p["lang"],
                work_dir=p["work_dir"], skip_check=p["skip_check"],
                init_project=p["init_project"],
            )
        except Exception as e:
            self._mw.show()
            QMessageBox.critical(self, "启动失败", f"无法启动 Claude Code:\n\n{e}")
            self._mw.set_status(f"启动失败: {e}")
            return
        self._mw.show()
        self._mw.set_status("CC 已退出")

    def _on_dryrun(self):
        """预览模式"""
        from ..credential_manager import get_api_key
        p = self._get_params()
        msg = (
            f"模型: {p['model'] or '默认'}\n"
            f"Effort: {p['effort'] or '默认'}\n"
            f"语言: {p['lang'] or '默认'}\n"
            f"目录: {p['work_dir'] or '当前'}\n"
            f"API Key: {'已设置' if get_api_key() else '未设置'}\n"
            f"跳过检查: {'是' if p['skip_check'] else '否'}\n"
            f"初始化: {'是' if p['init_project'] else '否'}"
        )
        QMessageBox.information(self, "预览模式", msg)

    def _load_presets(self):
        """加载预设到表格"""
        cfg = config.load_user_config()
        preset_data = cfg.get("launch_presets", {})
        self._presets = preset_data
        self._preset_table.setRowCount(len(preset_data))
        for row, (name, data) in enumerate(preset_data.items()):
            self._preset_table.setItem(row, 0, QTableWidgetItem(name))
            detail = f"模型:{data.get('model','默认')} | Effort:{data.get('effort','默认')}"
            self._preset_table.setItem(row, 1, QTableWidgetItem(detail))

    def _load_preset(self, item):
        """双击加载预设"""
        row = item.row()
        name = self._preset_table.item(row, 0).text()
        data = self._presets.get(name, {})
        if data.get("model"):
            self._cmb_model.setCurrentText(data["model"])
        if data.get("effort"):
            self._cmb_effort.setCurrentText(data["effort"])
        if data.get("directory"):
            self._txt_dir.setText(data["directory"])
        if data.get("skip_check"):
            self._chk_skip.setChecked(data["skip_check"])
