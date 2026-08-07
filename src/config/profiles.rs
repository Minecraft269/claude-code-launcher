//! 命名配置预设 (Profile) 应用。

use super::schema::{AppConfig, ProfileConfig};

/// 将命名 profile 覆盖到全局配置上。
///
/// 只覆盖 profile 中明确写出的字段, 未写出的继承全局配置。
pub fn apply_profile(mut config: AppConfig, name: &str) -> Result<AppConfig, String> {
    let profile =
        config.profiles.get(name).cloned().ok_or_else(|| format!("未知的 profile: {name}"))?;
    apply_profile_config(&mut config, &profile);
    Ok(config)
}

/// 应用单个 ProfileConfig 的字段覆盖。
pub fn apply_profile_config(config: &mut AppConfig, profile: &ProfileConfig) {
    if let Some(backend) = &profile.backend {
        config.backend.backend = backend.clone();
    }
    if let Some(model) = &profile.model {
        config.backend.models.default = model.clone();
    }
    if let Some(launch) = &profile.launch {
        config.launch = launch.clone();
    }
    for (k, v) in &profile.env {
        config.env.insert(k.clone(), v.clone());
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashMap;

    fn quick_profile(backend: &str, model: Option<&str>) -> ProfileConfig {
        ProfileConfig {
            backend: Some(backend.to_string()),
            model: model.map(|m| m.to_string()),
            launch: None,
            env: HashMap::new(),
        }
    }

    #[test]
    fn apply_overrides_backend_and_model() {
        let mut cfg = AppConfig::default();
        let prof = quick_profile("openai", Some("gpt-4"));
        apply_profile_config(&mut cfg, &prof);
        assert_eq!(cfg.backend.backend, "openai");
        assert_eq!(cfg.backend.models.default, "gpt-4");
    }

    #[test]
    fn apply_unknown_profile_errors() {
        let cfg = AppConfig::default();
        assert!(apply_profile(cfg, "nope").is_err());
    }

    #[test]
    fn apply_keeps_unset_fields() {
        let mut cfg = AppConfig::default();
        let prof = quick_profile("openai", None);
        apply_profile_config(&mut cfg, &prof);
        assert_eq!(cfg.backend.models.default, "deepseek-v4-pro[1m]");
        assert_eq!(cfg.update.max_threads, 8);
    }
}
