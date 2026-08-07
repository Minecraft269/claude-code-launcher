//! 平台抽象: 跨平台差异 (进程标志、新窗口、进程终止)。

use crate::config::schema::Platform;
use std::process::Command;

#[cfg(unix)]
mod unix;
#[cfg(windows)]
mod windows;

/// 当前平台。
pub fn current() -> Platform {
    Platform::current()
}

/// 为子进程设置"新控制台/新窗口"标志 (若平台支持)。
pub fn configure_new_console(cmd: &mut Command, separate: bool) {
    if !separate {
        return;
    }
    #[cfg(windows)]
    windows::set_new_console_flag(cmd);
    #[cfg(unix)]
    unix::set_new_terminal(cmd);
}

/// 平台可用的进程终止信号 (用于停止运行中的 CC)。
pub fn terminate_processes(name: &str) {
    #[cfg(windows)]
    windows::kill_processes(name);
    #[cfg(unix)]
    unix::kill_processes(name);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn current_platform_detected() {
        let _ = current();
    }
}
