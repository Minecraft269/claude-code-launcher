//! TUI 仪表盘: 概览 / 下载更新 / 诊断 / 日志 (4 个 Tab)。

use crate::config::AppConfig;
use crate::i18n::I18n;
use anyhow::Context;
use crossterm::event::{self, Event, KeyCode, KeyEventKind};
use crossterm::execute;
use crossterm::terminal::{
    EnterAlternateScreen, LeaveAlternateScreen, disable_raw_mode, enable_raw_mode,
};
use ratatui::Frame;
use ratatui::Terminal;
use ratatui::backend::CrosstermBackend;
use ratatui::layout::{Constraint, Direction, Layout, Rect};
use ratatui::style::{Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, Borders, List, ListItem, Paragraph, Tabs};

/// TUI Tab 枚举。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Tab {
    Overview,
    Download,
    Diagnostics,
    Logs,
}

impl Tab {
    fn all() -> [Tab; 4] {
        [Tab::Overview, Tab::Download, Tab::Diagnostics, Tab::Logs]
    }
    fn index(self) -> usize {
        match self {
            Tab::Overview => 0,
            Tab::Download => 1,
            Tab::Diagnostics => 2,
            Tab::Logs => 3,
        }
    }
}

/// 运行 TUI 仪表盘。`initial` 指定初始面板。
pub fn run_tui(config: &AppConfig, i18n: &I18n, initial: &str) -> anyhow::Result<u8> {
    let initial_tab = match initial {
        "download" => Tab::Download,
        "diagnostics" => Tab::Diagnostics,
        "logs" => Tab::Logs,
        _ => Tab::Overview,
    };
    let mut app = App::new(config, i18n, initial_tab);
    app.run()
}

/// TUI 应用状态。
struct App<'a> {
    config: &'a AppConfig,
    i18n: &'a I18n,
    current_tab: Tab,
    log_lines: Vec<String>,
}

impl<'a> App<'a> {
    fn new(config: &'a AppConfig, i18n: &'a I18n, tab: Tab) -> Self {
        Self { config, i18n, current_tab: tab, log_lines: Vec::new() }
    }

    fn run(&mut self) -> anyhow::Result<u8> {
        enable_raw_mode().context("启用 raw mode")?;
        let mut stdout = std::io::stdout();
        execute!(stdout, EnterAlternateScreen).context("进入备用屏幕")?;

        let backend = CrosstermBackend::new(stdout);
        let mut terminal = Terminal::new(backend).context("创建终端")?;
        let res = self.event_loop(&mut terminal);

        disable_raw_mode().ok();
        execute!(terminal.backend_mut(), LeaveAlternateScreen).ok();
        terminal.show_cursor().ok();

        res
    }

    fn event_loop(
        &mut self,
        terminal: &mut Terminal<CrosstermBackend<std::io::Stdout>>,
    ) -> anyhow::Result<u8> {
        loop {
            terminal.draw(|f| self.draw(f))?;
            match event::read()? {
                Event::Key(key) if key.kind == KeyEventKind::Press => match key.code {
                    KeyCode::Char('q') | KeyCode::Esc => return Ok(0),
                    KeyCode::Char('1') => self.current_tab = Tab::Overview,
                    KeyCode::Char('2') => self.current_tab = Tab::Download,
                    KeyCode::Char('3') => self.current_tab = Tab::Diagnostics,
                    KeyCode::Char('4') => self.current_tab = Tab::Logs,
                    KeyCode::Tab => {
                        let tabs = Tab::all();
                        let next = (self.current_tab.index() + 1) % tabs.len();
                        self.current_tab = tabs[next];
                    }
                    KeyCode::Char('r') => self.refresh(),
                    _ => {}
                },
                Event::Resize(_, _) => {}
                _ => {}
            }
        }
    }

    fn refresh(&mut self) {
        let dir = crate::util::paths::logs_dir();
        if let Ok(rd) = std::fs::read_dir(&dir) {
            let mut logs: Vec<_> = rd
                .flatten()
                .map(|e| e.path())
                .filter(|p| {
                    p.file_name()
                        .and_then(|n| n.to_str())
                        .map(|n| n.starts_with("cc-launcher-") && n.ends_with(".log"))
                        .unwrap_or(false)
                })
                .collect();
            logs.sort();
            if let Some(latest) = logs.last()
                && let Ok(content) = std::fs::read_to_string(latest)
            {
                self.log_lines = content.lines().rev().take(100).map(String::from).collect();
                self.log_lines.reverse();
            }
        }
    }

    fn draw(&self, f: &mut Frame) {
        let chunks = Layout::default()
            .direction(Direction::Vertical)
            .margin(1)
            .constraints([Constraint::Length(3), Constraint::Min(0)].as_ref())
            .split(f.area());

        self.draw_tabs(f, chunks[0]);
        match self.current_tab {
            Tab::Overview => self.draw_overview(f, chunks[1]),
            Tab::Download => self.draw_download(f, chunks[1]),
            Tab::Diagnostics => self.draw_diagnostics(f, chunks[1]),
            Tab::Logs => self.draw_logs(f, chunks[1]),
        }
    }

    fn tab_titles(&self) -> Vec<Line<'static>> {
        let names = [
            self.i18n.t("tui.tab_overview"),
            self.i18n.t("tui.tab_download"),
            self.i18n.t("tui.tab_diagnostics"),
            self.i18n.t("tui.tab_logs"),
        ];
        names
            .into_iter()
            .map(|n| Line::from(Span::styled(n, Style::default().add_modifier(Modifier::BOLD))))
            .collect()
    }

    fn draw_tabs(&self, f: &mut Frame, area: Rect) {
        let tabs = Tabs::new(self.tab_titles())
            .select(self.current_tab.index())
            .block(Block::default().borders(Borders::ALL).title("cc-launcher"));
        f.render_widget(tabs, area);
    }

    fn draw_overview(&self, f: &mut Frame, area: Rect) {
        let mut lines = vec![
            Line::from(format!("Version: {}", crate::VERSION)),
            Line::from(format!("Backend: {}", self.config.backend.backend)),
            Line::from(format!("Model: {}", self.config.backend.models.default)),
            Line::from(""),
        ];
        for (k, v) in &self.config.env {
            lines.push(Line::from(format!("{k} = {v}")));
        }
        let para = Paragraph::new(lines).block(Block::default().borders(Borders::ALL));
        f.render_widget(para, area);
    }

    fn draw_download(&self, f: &mut Frame, area: Rect) {
        let channels = crate::update::geo_rank_channels(self.config);
        let items: Vec<ListItem> = channels
            .iter()
            .enumerate()
            .map(|(i, ch)| {
                let url = if ch.url.is_empty() { "direct".to_string() } else { ch.url.clone() };
                ListItem::new(format!("[{i}] {url} (prio {})", ch.priority))
            })
            .collect();
        let list = List::new(items).block(Block::default().borders(Borders::ALL).title("channels"));
        f.render_widget(list, area);
    }

    fn draw_diagnostics(&self, f: &mut Frame, area: Rect) {
        let exe = crate::launch::resolve_exe(self.config);
        let status = crate::launch::check_binary_health(&exe);
        let status_str = match status {
            crate::launch::PreflightStatus::Ok => "OK",
            crate::launch::PreflightStatus::Missing => "MISSING",
            crate::launch::PreflightStatus::TooSmall => "TOO SMALL",
            crate::launch::PreflightStatus::Unhealthy => "UNHEALTHY",
        };
        let mut items = vec![
            ListItem::new(format!("Executable: {}", exe.display())),
            ListItem::new(format!("Binary status: {status_str}")),
            ListItem::new(format!(
                "Config dir: {}",
                crate::config::resolve_config_dir(self.config).display()
            )),
            ListItem::new(format!("Logs dir: {}", crate::util::paths::logs_dir().display())),
        ];
        if let Some(v) = crate::launch::preflight::get_version(&exe) {
            items.push(ListItem::new(format!("CC version: {v}")));
        }
        let list =
            List::new(items).block(Block::default().borders(Borders::ALL).title("diagnostics"));
        f.render_widget(list, area);
    }

    fn draw_logs(&self, f: &mut Frame, area: Rect) {
        let items: Vec<ListItem> =
            self.log_lines.iter().map(|l| ListItem::new(l.clone())).collect();
        let list = List::new(items)
            .block(Block::default().borders(Borders::ALL).title("logs (r to refresh)"));
        f.render_widget(list, area);
    }
}
