//! cc-launcher 库入口: 声明所有模块。
//!
//! 核心库代码被 CLI、TUI、GUI 共享。

pub mod auth;
pub mod cli;
pub mod config;
pub mod env;
pub mod i18n;
pub mod launch;
pub mod logging;
pub mod platform;
pub mod repair;
pub mod rollback;
pub mod tui;
pub mod update;
pub mod util;

/// 应用版本常量 (与 Cargo.toml 保持一致)。
pub const VERSION: &str = env!("CARGO_PKG_VERSION");
