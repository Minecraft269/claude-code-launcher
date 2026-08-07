//! 更新系统: 多源更新 (CC 自更新 / GitHub Releases / 加速通道)、
//! 分段下载、SHA-256 校验、安装替换。

pub mod channels;
pub mod download;
pub mod install;
pub mod source;
pub mod verify;

pub use channels::{Channel, geo_rank_channels};
pub use download::DownloadProgress;
pub use source::{UpdateSource, fetch_latest_version, resolve_update_sources};
pub use verify::{fetch_expected_hash, verify_sha256};
