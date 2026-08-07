//! Windows 平台实现: 新控制台标志、进程终止。

use std::process::Command;

/// 设置 CREATE_NEW_CONSOLE 标志, 让子进程在独立窗口运行。
pub fn set_new_console_flag(cmd: &mut Command) {
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        const CREATE_NEW_CONSOLE: u32 = 0x0000_0010;
        cmd.creation_flags(CREATE_NEW_CONSOLE);
    }
}

/// 终止所有匹配名称的进程 (如 `claude`)。
pub fn kill_processes(name: &str) {
    let _ = Command::new("taskkill")
        .args(["/F", "/IM", &format!("{name}.exe")])
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .status();
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn new_console_flag_is_noop() {
        let mut cmd = Command::new("cmd");
        set_new_console_flag(&mut cmd);
        drop(cmd);
    }
}
