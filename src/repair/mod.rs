//! 修复系统: 崩溃检测、指数退避、熔断器。

pub mod circuit;
pub mod detector;

pub use circuit::{CircuitBreaker, RepairState};
pub use detector::{is_crash, record_crash, should_repair};
