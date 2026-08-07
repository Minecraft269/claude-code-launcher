//! Unix 平台实现 (macOS/Linux): 新终端、进程终止。

use std::process::Command;

/// 在独立终端中运行子进程 (尽力而为)。
pub fn set_new_terminal(cmd: &mut Command) {
    // 通过终端包装器启动; 具体逻辑在 spawn 侧处理,
    // 这里仅为保持接口一致 (Command 已被创建)。
    let _ = cmd;
}

/// 终止所有匹配名称的进程。
pub fn kill_processes(name: &str) {
    let _ = Command::new("pkill")
        .arg("-f")
        .arg(name)
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .status();
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn noop_ok() {
        let mut cmd = Command::new("sh");
        set_new_terminal(&mut cmd);
        drop(cmd);
    }
}
