//! 环境变量管理: 注入、快照、回滚、模板替换。

pub mod injector;
pub mod snapshot;
pub mod templates;

pub use injector::{EnvManager, apply_env_overrides};
pub use snapshot::EnvSnapshot;
