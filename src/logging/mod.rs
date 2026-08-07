//! 日志系统: tracing 初始化、文件+控制台输出、按天数轮转。

pub mod init;
pub mod rotation;

pub use init::{LoggingOptions, init_logging};
