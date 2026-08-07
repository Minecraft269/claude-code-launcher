//! 版本号解析与比较 (Semver 子集: `X.Y.Z`)。

use std::cmp::Ordering;
use std::fmt;

/// 语义化版本 `X.Y.Z`。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Version {
    pub major: u64,
    pub minor: u64,
    pub patch: u64,
}

impl Version {
    /// 从字符串解析版本号。接受 `X.Y.Z`、`vX.Y.Z`、`^X.Y.Z`、`~X.Y.Z` 前缀。
    pub fn parse(input: &str) -> Option<Self> {
        let trimmed = input.trim().trim_start_matches(['v', '^', '~', '=']);
        let mut parts = trimmed.split('.');
        let major = parts.next()?.trim().parse().ok()?;
        let minor = parts.next()?.trim().parse().ok()?;
        let patch = parts.next()?.trim().parse().ok()?;
        Some(Self { major, minor, patch })
    }

    /// 从版本字符串列表/输出中提取第一个版本号。
    pub fn extract(input: &str) -> Option<Self> {
        Self::parse(input).or_else(|| {
            let re = regex::Regex::new(r"(\d+)\.(\d+)\.(\d+)").expect("static version regex");
            let caps = re.captures(input)?;
            Some(Self {
                major: caps[1].parse().ok()?,
                minor: caps[2].parse().ok()?,
                patch: caps[3].parse().ok()?,
            })
        })
    }
}

impl PartialOrd for Version {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for Version {
    fn cmp(&self, other: &Self) -> Ordering {
        (self.major, self.minor, self.patch).cmp(&(other.major, other.minor, other.patch))
    }
}

impl fmt::Display for Version {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}.{}.{}", self.major, self.minor, self.patch)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_plain() {
        assert_eq!(Version::parse("2.1.220"), Some(Version { major: 2, minor: 1, patch: 220 }));
    }

    #[test]
    fn parse_with_prefix() {
        assert_eq!(Version::parse("v2.1.220"), Some(Version { major: 2, minor: 1, patch: 220 }));
        assert_eq!(Version::parse("^2.1.220"), Some(Version { major: 2, minor: 1, patch: 220 }));
        assert_eq!(Version::parse("~2.1.220"), Some(Version { major: 2, minor: 1, patch: 220 }));
    }

    #[test]
    fn parse_invalid_returns_none() {
        assert_eq!(Version::parse("abc"), None);
        assert_eq!(Version::parse("2.1"), None);
        assert_eq!(Version::parse(""), None);
    }

    #[test]
    fn extract_from_text() {
        assert_eq!(
            Version::extract("v2.1.220 (latest)"),
            Some(Version { major: 2, minor: 1, patch: 220 })
        );
        assert_eq!(Version::extract("no version here"), None);
    }

    #[test]
    fn ordering() {
        let a = Version::parse("2.1.200").unwrap();
        let b = Version::parse("2.1.220").unwrap();
        let c = Version::parse("2.2.0").unwrap();
        assert!(a < b);
        assert!(b < c);
        assert!(c > a);
    }

    #[test]
    fn display() {
        assert_eq!(Version::parse("1.2.3").unwrap().to_string(), "1.2.3");
    }
}
