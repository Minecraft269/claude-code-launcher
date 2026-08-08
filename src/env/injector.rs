//! 环境变量注入: 优先级链 (CLI 参数 > 配置文件 > 系统环境 > 内置默认)。

use super::templates::expand_map;
use crate::cli::LaunchArgs;
use crate::config::AppConfig;
use std::collections::HashMap;

/// CC 相关环境变量的来源标记。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EnvSource {
    Cli,
    Config,
    System,
    Default,
}

/// 环境变量管理器: 应用配置、计算最终注入集、记录来源。
#[derive(Debug)]
pub struct EnvManager {
    /// 所有待注入变量的最终值 (展开后)。
    vars: HashMap<String, String>,
    /// 来源标记 (用于显示)。
    sources: HashMap<String, EnvSource>,
}

impl EnvManager {
    /// 从配置 + CLI 覆盖计算最终环境注入集。
    ///
    /// 优先级: CLI 覆盖 > 配置 env 块 > 配置后端默认 (模型/URL) > 系统环境。
    pub fn from_config(config: &AppConfig, cli: &LaunchArgs) -> Self {
        let mut vars: HashMap<String, String> = HashMap::new();
        let mut sources: HashMap<String, EnvSource> = HashMap::new();

        // 1. 配置文件 env 块 (优先级较低, 会被 CLI 覆盖)
        for (k, v) in expand_map(&config.env) {
            vars.insert(k.clone(), v);
            sources.insert(k, EnvSource::Config);
        }

        // 2. 后端模型 (全部从 config.backend.models 读取, 可配置; 仅固定环境变量名映射)
        //     config.env 中用户显式设置的变量优先, 不被默认覆盖
        let models = &config.backend.models;
        let model_tiers: [(&str, &String); 5] = [
            ("ANTHROPIC_MODEL", &models.default),
            ("ANTHROPIC_DEFAULT_OPUS_MODEL", &models.opus),
            ("ANTHROPIC_DEFAULT_SONNET_MODEL", &models.sonnet),
            ("ANTHROPIC_DEFAULT_HAIKU_MODEL", &models.haiku),
            ("CLAUDE_CODE_SUBAGENT_MODEL", &models.subagent),
        ];
        for (env_key, config_value) in model_tiers {
            if !config_value.is_empty() && !vars.contains_key(env_key) {
                vars.insert(env_key.to_string(), config_value.clone());
                sources.insert(env_key.to_string(), EnvSource::Default);
            }
        }

        // 3. CLI 覆盖 (最高优先级)
        if let Some(m) = &cli.model {
            vars.insert("ANTHROPIC_MODEL".to_string(), m.clone());
            sources.insert("ANTHROPIC_MODEL".to_string(), EnvSource::Cli);
        }
        if let Some(e) = &cli.effort {
            vars.insert("CLAUDE_CODE_EFFORT_LEVEL".to_string(), e.clone());
            sources.insert("CLAUDE_CODE_EFFORT_LEVEL".to_string(), EnvSource::Cli);
        }
        if let Some(k) = &cli.api_key {
            vars.insert("ANTHROPIC_API_KEY".to_string(), k.clone());
            sources.insert("ANTHROPIC_API_KEY".to_string(), EnvSource::Cli);
        }

        Self { vars, sources }
    }

    /// 应用配置到当前进程环境 (会覆盖进程已有值)。
    pub fn apply(&self) {
        for (k, v) in &self.vars {
            unsafe { std::env::set_var(k, v) };
        }
    }

    /// 待注入变量的完整映射 (key -> 已展开 value)。
    pub fn vars(&self) -> &HashMap<String, String> {
        &self.vars
    }

    /// 单个变量的值。
    pub fn get(&self, key: &str) -> Option<&String> {
        self.vars.get(key)
    }

    /// 变量来源标记。
    pub fn source(&self, key: &str) -> Option<EnvSource> {
        self.sources.get(key).copied()
    }

    /// 构建一个子进程使用的完整环境 (继承当前进程 + 注入集)。
    pub fn for_subprocess(&self) -> HashMap<String, String> {
        let mut env: HashMap<String, String> = std::env::vars().collect();
        for (k, v) in &self.vars {
            env.insert(k.clone(), v.clone());
        }
        env
    }
}

/// 将 CLI 启动参数中的覆盖应用到已计算的环境映射上。
pub fn apply_env_overrides(env: &mut HashMap<String, String>, cli: &LaunchArgs) {
    if let Some(m) = &cli.model {
        env.insert("ANTHROPIC_MODEL".to_string(), m.clone());
    }
    if let Some(e) = &cli.effort {
        env.insert("CLAUDE_CODE_EFFORT_LEVEL".to_string(), e.clone());
    }
    if let Some(k) = &cli.api_key {
        env.insert("ANTHROPIC_API_KEY".to_string(), k.clone());
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn test_config() -> AppConfig {
        AppConfig::default()
    }

    fn default_launch() -> LaunchArgs {
        LaunchArgs::default()
    }

    #[test]
    fn default_model_injected() {
        let m = EnvManager::from_config(&test_config(), &default_launch());
        assert!(m.get("ANTHROPIC_MODEL").is_some());
        assert_eq!(m.source("ANTHROPIC_MODEL"), Some(EnvSource::Default));
    }

    #[test]
    fn cli_model_overrides() {
        let mut cli = default_launch();
        cli.model = Some("gpt-4".to_string());
        let m = EnvManager::from_config(&test_config(), &cli);
        assert_eq!(m.get("ANTHROPIC_MODEL").unwrap(), "gpt-4");
        assert_eq!(m.source("ANTHROPIC_MODEL"), Some(EnvSource::Cli));
    }

    #[test]
    fn config_env_applied() {
        let mut cfg = test_config();
        cfg.env.insert("MY_VAR".to_string(), "${APP_ROOT}/x".to_string());
        let m = EnvManager::from_config(&cfg, &default_launch());
        assert!(m.get("MY_VAR").unwrap().ends_with("/x"));
        assert_eq!(m.source("MY_VAR"), Some(EnvSource::Config));
    }

    #[test]
    fn for_subprocess_contains_injected() {
        let m = EnvManager::from_config(&test_config(), &default_launch());
        let sub = m.for_subprocess();
        assert!(sub.contains_key("ANTHROPIC_MODEL"));
    }
}
