//! 翻译加载: 将 TOML 翻译文件拍平为 `section.key -> text` 映射,
//! 提供占位符替换 (`{var}`) 的查询接口。

use std::collections::HashMap;

/// 当前语言代码。支持 zh-CN / en-US。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Language {
    ZhCn,
    EnUs,
}

impl Language {
    /// 语言代码字符串。
    pub fn code(self) -> &'static str {
        match self {
            Language::ZhCn => "zh-CN",
            Language::EnUs => "en-US",
        }
    }
}

/// 国际化实例: 持有当前语言的字符串表。
#[derive(Debug, Clone)]
pub struct I18n {
    lang: Language,
    table: HashMap<String, String>,
}

impl I18n {
    /// 加载指定语言。语言文件缺失或解析失败时降级 en-US。
    pub fn load(lang: Language) -> Self {
        let (table, resolved) = match lang {
            Language::ZhCn => {
                let parsed = parse_bundled(include_str!("../../i18n/zh-CN.toml"));
                match parsed {
                    Ok(t) => (t, Language::ZhCn),
                    Err(_) => (
                        parse_bundled(include_str!("../../i18n/en-US.toml")).unwrap_or_default(),
                        Language::EnUs,
                    ),
                }
            }
            Language::EnUs => (
                parse_bundled(include_str!("../../i18n/en-US.toml")).unwrap_or_default(),
                Language::EnUs,
            ),
        };
        Self { lang: resolved, table }
    }

    /// 当前生效的语言代码。
    pub fn lang(&self) -> Language {
        self.lang
    }

    /// 按 `section.key` 取翻译文本。缺失 key 时返回原始 key (便于发现问题)。
    pub fn t(&self, key: &str) -> String {
        self.table.get(key).cloned().unwrap_or_else(|| key.to_string())
    }

    /// 取翻译并替换 `{var}` 占位符。
    pub fn tr(&self, key: &str, vars: &[(&str, &str)]) -> String {
        let mut out = self.t(key);
        if vars.is_empty() {
            return out;
        }
        for (k, v) in vars {
            out = out.replace(&format!("{{{k}}}"), v);
        }
        out
    }
}

/// 解析 TOML 翻译内容为拍平映射。
fn parse_bundled(content: &str) -> Result<HashMap<String, String>, toml::de::Error> {
    let value: toml::Value = toml::from_str(content)?;
    let mut map = HashMap::new();
    flatten("", &value, &mut map);
    Ok(map)
}

/// 递归拍平嵌套 table 为 `section.key` 形式。
fn flatten(prefix: &str, value: &toml::Value, out: &mut HashMap<String, String>) {
    match value {
        toml::Value::Table(t) => {
            for (k, v) in t {
                let key = if prefix.is_empty() { k.clone() } else { format!("{prefix}.{k}") };
                flatten(&key, v, out);
            }
        }
        toml::Value::String(s) => {
            out.insert(prefix.to_string(), s.clone());
        }
        other => {
            out.insert(prefix.to_string(), other.to_string());
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn zh_loaded() {
        let i18n = I18n::load(Language::ZhCn);
        assert_eq!(i18n.lang(), Language::ZhCn);
        assert_eq!(i18n.t("general.ok"), "正常");
    }

    #[test]
    fn en_loaded() {
        let i18n = I18n::load(Language::EnUs);
        assert_eq!(i18n.lang(), Language::EnUs);
        assert_eq!(i18n.t("general.ok"), "OK");
    }

    #[test]
    fn missing_key_returns_key() {
        let i18n = I18n::load(Language::EnUs);
        assert_eq!(i18n.t("no.such.key"), "no.such.key");
    }

    #[test]
    fn placeholder_substitution() {
        let i18n = I18n::load(Language::ZhCn);
        let out = i18n.tr("launch.update_prompt", &[("current", "2.1.1"), ("latest", "2.1.2")]);
        assert!(out.contains("2.1.1"));
        assert!(out.contains("2.1.2"));
    }

    #[test]
    fn all_keys_identical_between_langs() {
        let zh = I18n::load(Language::ZhCn);
        let en = I18n::load(Language::EnUs);
        let mut zh_keys: Vec<_> = zh.table.keys().cloned().collect();
        let mut en_keys: Vec<_> = en.table.keys().cloned().collect();
        zh_keys.sort();
        en_keys.sort();
        assert_eq!(zh_keys, en_keys, "zh-CN 与 en-US 的 key 集合必须完全一致");
    }

    #[test]
    fn zh_and_en_have_expected_sections() {
        for i18n in [I18n::load(Language::ZhCn), I18n::load(Language::EnUs)] {
            assert!(!i18n.t("launch.starting").is_empty());
            assert!(!i18n.t("update.checking").is_empty());
            assert!(!i18n.t("repair.repairing").is_empty());
            assert!(!i18n.t("tui.tab_overview").is_empty());
        }
    }
}
