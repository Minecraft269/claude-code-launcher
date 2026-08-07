//! 回滚系统: 版本清单、原子回滚。

pub mod atomic;
pub mod manifest;

pub use atomic::atomic_swap;
pub use manifest::{VersionEntry, VersionManifest};
