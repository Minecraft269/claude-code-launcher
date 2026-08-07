//! cc-launcher GUI 库: 注册 Tauri 命令并启动窗口。

pub mod commands;

/// 启动 Tauri 应用。
pub fn run() {
    tauri::Builder::default()
        .invoke_handler(tauri::generate_handler![
            commands::get_version,
            commands::get_status,
            commands::get_env_vars,
            commands::get_config,
            commands::check_binary,
            commands::load_logs,
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
