//! 环境变量快照: 启动前保存当前状态, 失败/退出时恢复。

use std::collections::HashMap;

/// 环境变量快照: 记录每个变量的原始值 (None = 原本未设置)。
#[derive(Debug, Clone, Default)]
pub struct EnvSnapshot {
    saved: HashMap<String, Option<String>>,
}

impl EnvSnapshot {
    /// 记录当前进程环境变量中指定键的原始值。
    pub fn capture(&mut self, keys: &[&str]) {
        for &k in keys {
            self.saved.insert(k.to_string(), std::env::var(k).ok());
        }
    }

    /// 记录所有以指定前缀开头的环境变量。
    pub fn capture_prefix(&mut self, prefix: &str) {
        for (k, _) in std::env::vars() {
            if k.starts_with(prefix) && !self.saved.contains_key(&k) {
                self.saved.insert(k.clone(), std::env::var(&k).ok());
            }
        }
    }

    /// 恢复所有已捕获变量的原始值 (移除原本未设置的, 还原原本已设置的)。
    pub fn restore(&self) {
        for (k, original) in &self.saved {
            match original {
                Some(v) => unsafe { std::env::set_var(k, v) },
                None => unsafe { std::env::remove_var(k) },
            }
        }
    }

    /// 已捕获的键数量。
    pub fn len(&self) -> usize {
        self.saved.len()
    }

    /// 是否为空快照。
    pub fn is_empty(&self) -> bool {
        self.saved.is_empty()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serial_test::serial;

    #[test]
    #[serial(env)]
    fn capture_and_restore() {
        let mut snap = EnvSnapshot::default();
        let test_key = "CCL_TEST_SNAP_VAR";
        unsafe { std::env::remove_var(test_key) };
        snap.capture(&[test_key]);
        unsafe { std::env::set_var(test_key, "new-value") };
        assert_eq!(std::env::var(test_key).unwrap(), "new-value");
        snap.restore();
        assert!(std::env::var(test_key).is_err(), "restore should remove originally-unset var");
        unsafe { std::env::remove_var(test_key) };
    }

    #[test]
    #[serial(env)]
    fn restore_existing_value() {
        let mut snap = EnvSnapshot::default();
        let test_key = "CCL_TEST_SNAP_VAR2";
        unsafe { std::env::set_var(test_key, "orig") };
        snap.capture(&[test_key]);
        unsafe { std::env::set_var(test_key, "changed") };
        snap.restore();
        assert_eq!(std::env::var(test_key).unwrap(), "orig");
        unsafe { std::env::remove_var(test_key) };
    }
}
