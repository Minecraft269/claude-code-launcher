//! 认证: API Key 多源查找、Daemon OAuth 绕过、settings.json 注入-清理。

pub mod daemon_bypass;
pub mod injector;
pub mod key_manager;

pub use daemon_bypass::{backend_base_url, compute_daemon_bypass, setup_daemon_bypass};
pub use injector::{ApiKeyInjector, global_restore};
pub use key_manager::{ResolvedKey, resolve_api_key, store_api_key};
