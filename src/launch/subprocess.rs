//! 子进程管理: 启动 CC 并透传 stdio。

use crate::config::AppConfig;
use crate::platform;
use std::collections::HashMap;
use std::process::Stdio;

/// CC 子进程配置。
#[derive(Debug, Clone)]
pub struct SpawnConfig {
    pub exe: std::path::PathBuf,
    pub args: Vec<String>,
    pub env: HashMap<String, String>,
    pub work_dir: Option<std::path::PathBuf>,
    pub separate_window: bool,
    pub passthru: Vec<String>,
}

/// 启动 CC 进程 (透传 stdio)。返回子进程句柄。
pub fn spawn_cc(config: &AppConfig, spawn: &SpawnConfig) -> anyhow::Result<std::process::Child> {
    let mut cmd = std::process::Command::new(&spawn.exe);

    // 参数: 透传参数在前, 其余 args 在后
    let mut all_args: Vec<String> = Vec::new();
    all_args.extend(spawn.passthru.clone());
    all_args.extend(spawn.args.clone());
    cmd.args(&all_args);

    // 工作目录
    if let Some(dir) = &spawn.work_dir {
        cmd.current_dir(dir);
    }

    // 环境: 继承当前 + 注入集
    let mut env = std::env::vars().collect::<HashMap<_, _>>();
    for (k, v) in &spawn.env {
        env.insert(k.clone(), v.clone());
    }
    cmd.envs(&env);

    // stdio 透传
    cmd.stdin(Stdio::inherit()).stdout(Stdio::inherit()).stderr(Stdio::inherit());

    // 新窗口
    platform::configure_new_console(&mut cmd, spawn.separate_window);

    let _ = config;
    cmd.spawn().map_err(|e| anyhow::anyhow!("启动 CC 失败 | spawn CC failed: {e}"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn spawn_config_is_constructible() {
        let s = SpawnConfig {
            exe: std::path::PathBuf::from("x"),
            args: vec![],
            env: HashMap::new(),
            work_dir: None,
            separate_window: false,
            passthru: vec![],
        };
        assert_eq!(s.exe.as_os_str(), "x");
    }
}
