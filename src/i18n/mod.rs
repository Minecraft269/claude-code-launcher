//! 国际化: 加载翻译文件, 按系统 locale 自动选择语言, 支持降级。

pub mod loader;
pub mod resolver;

pub use loader::I18n;
pub use resolver::resolve_lang;
