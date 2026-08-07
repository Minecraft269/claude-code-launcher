//! 配置系统: schema、加载、校验、Profile。
//!
//! 设计目标: 零硬编码, 所有可配置值从 `config/config.toml` 读取,
//! 缺省时使用代码内置默认值。首次运行自动创建全部为注释的模板文件。

pub mod loader;
pub mod profiles;
pub mod schema;

pub use loader::{ConfigError, LoadOptions, load_config, resolve_config_dir, resolve_config_path};
pub use schema::*;
