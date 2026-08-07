//! 语言解析: 跟随系统 locale, 支持显式覆盖。

use super::loader::Language;

/// 解析最终语言。
///
/// 优先级: 显式 lang (来自 `-L/--lang` 或配置) > 系统 locale > en-US 降级。
pub fn resolve_lang(config_lang: Option<&str>) -> Language {
    if let Some(lang) = config_lang
        && !lang.is_empty()
        && lang != "auto"
    {
        return parse_lang(lang);
    }
    detect_system_lang()
}

/// 将语言代码字符串解析为 Language。未知代码返回 en-US。
pub fn parse_lang(code: &str) -> Language {
    match code.trim().to_ascii_lowercase().as_str() {
        "zh-cn" | "zh" | "zh_cn" | "chinese" => Language::ZhCn,
        _ => Language::EnUs,
    }
}

/// 检测系统语言。读取常见环境变量; Windows 下读取用户默认区域。
fn detect_system_lang() -> Language {
    for var in ["LC_ALL", "LC_MESSAGES", "LANG"] {
        if let Ok(v) = std::env::var(var) {
            if v.to_ascii_lowercase().starts_with("zh") {
                return Language::ZhCn;
            }
            if !v.is_empty() {
                return Language::EnUs;
            }
        }
    }
    #[cfg(target_os = "windows")]
    {
        if let Some(lang) = windows_locale() {
            return lang;
        }
    }
    Language::EnUs
}

/// Windows 系统区域: 读取用户默认 UI 文化。
#[cfg(target_os = "windows")]
fn windows_locale() -> Option<Language> {
    use std::os::windows::process::CommandExt;
    use std::process::Command;
    let out = Command::new("powershell")
        .args([
            "-NoProfile",
            "-Command",
            "[System.Globalization.CultureInfo]::CurrentUICulture.Name",
        ])
        .creation_flags(0x08000000) // CREATE_NO_WINDOW
        .output()
        .ok()?;
    let s = String::from_utf8_lossy(&out.stdout).trim().to_ascii_lowercase();
    if s.starts_with("zh") { Some(Language::ZhCn) } else { Some(Language::EnUs) }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_known_codes() {
        assert_eq!(parse_lang("zh-CN"), Language::ZhCn);
        assert_eq!(parse_lang("zh"), Language::ZhCn);
        assert_eq!(parse_lang("zh_CN"), Language::ZhCn);
        assert_eq!(parse_lang("en-US"), Language::EnUs);
        assert_eq!(parse_lang("en"), Language::EnUs);
    }

    #[test]
    fn parse_unknown_falls_back_en() {
        assert_eq!(parse_lang("fr-FR"), Language::EnUs);
        assert_eq!(parse_lang("ja-JP"), Language::EnUs);
    }

    #[test]
    fn explicit_overrides_auto() {
        assert_eq!(resolve_lang(Some("zh-CN")), Language::ZhCn);
        assert_eq!(resolve_lang(Some("en-US")), Language::EnUs);
    }

    #[test]
    fn auto_uses_system() {
        let _ = resolve_lang(Some("auto"));
        let _ = resolve_lang(None);
    }
}
