//! 环境变量模板替换: `${VAR}` 展开。

use crate::util::paths;
use std::collections::HashMap;

/// 展开字符串中的 `${VAR}` 模板。
///
/// 支持的内置变量: `${EXE_DIR}` `${APP_ROOT}` `${HOME}`。
/// 其余 `${X}` 从当前进程环境变量读取; 缺失时保留原样。
pub fn expand(template: &str) -> String {
    paths::expand_template(template)
}

/// 展开一个环境变量映射的所有值 (key 不做展开)。
pub fn expand_map(map: &HashMap<String, String>) -> HashMap<String, String> {
    map.iter().map(|(k, v)| (k.clone(), expand(v))).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn expand_known() {
        assert!(!expand("${EXE_DIR}/x").is_empty());
        assert!(!expand("${APP_ROOT}/y").is_empty());
    }

    #[test]
    fn expand_missing_preserved() {
        assert_eq!(expand("${NOPE_XYZ}"), "${NOPE_XYZ}");
    }

    #[test]
    fn expand_map_values() {
        let mut m = HashMap::new();
        m.insert("A".to_string(), "${EXE_DIR}/bin".to_string());
        let out = expand_map(&m);
        assert!(out["A"].ends_with("/bin"));
    }
}
