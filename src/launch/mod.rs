//! 启动编排: 子进程管理、启动前检查、完整启动流程。

pub mod execute;
pub mod preflight;
pub mod subprocess;

pub use execute::{LaunchOutcome, build_env, execute_once, launch_cc};
pub use preflight::{PreflightResult, PreflightStatus, check_binary_health, resolve_exe};
pub use subprocess::{SpawnConfig, spawn_cc};
