//! cc-launcher GUI 可执行入口。
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

fn main() {
    cc_launcher_gui::run()
}
