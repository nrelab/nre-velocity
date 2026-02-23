use ratatui::{
    backend::Backend,
    layout::{Constraint, Direction, Layout, Rect},
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::{Block, Borders, Clear},
    Frame,
};
use crate::components::*;
use crate::events::{AppEvent, Tab};

pub struct Ui {
    pub command_input: CommandInput,
    pub output_panel: OutputPanel,
    pub job_list: JobList,
    pub status_bar: StatusBar,
    pub search_bar: SearchBar,
    pub help_popup: HelpPopup,
    pub current_tab: Tab,
    pub show_command_palette: bool,
}

impl Ui {
    pub fn new() -> Self {
        Self {
            command_input: CommandInput::new(),
            output_panel: OutputPanel::new(),
            job_list: JobList::new(),
            status_bar: StatusBar::new(),
            search_bar: SearchBar::new(),
            help_popup: HelpPopup::new(),
            current_tab: Tab::Output,
            show_command_palette: false,
        }
    }

    pub fn handle_app_event(&mut self, event: AppEvent) -> Option<AppEvent> {
        match event {
            AppEvent::SwitchTab(tab) => {
                self.current_tab = tab;
                None
            }
            AppEvent::ToggleSearch => {
                self.search_bar.toggle();
                None
            }
            AppEvent::SearchQuery(query) => {
                self.search_bar.input = tui_input::Input::from(query);
                self.output_panel.set_filter(Some(query));
                None
            }
            AppEvent::ClearOutput => {
                self.output_panel.clear();
                None
            }
            AppEvent::ShowHelp => {
                self.help_popup.toggle();
                None
            }
            AppEvent::ShowCommandPalette => {
                self.show_command_palette = !self.show_command_palette;
                None
            }
            AppEvent::RunCommand(_) | AppEvent::CancelJob(_) | AppEvent::SaveSession | AppEvent::LoadSession => {
                // These events are handled by the main app
                Some(event)
            }
        }
    }

    pub fn render<B: Backend>(&mut self, frame: &mut Frame<B>) {
        let main_area = frame.size();

        // Main layout
        let chunks = Layout::default()
            .direction(Direction::Vertical)
            .constraints([
                Constraint::Min(5),  // Main content
                Constraint::Length(3),  // Command input
                Constraint::Length(1),  // Status bar
            ])
            .split(main_area);

        let content_chunks = Layout::default()
            .direction(Direction::Horizontal)
            .constraints([
                Constraint::Percentage(70),  // Main panel
                Constraint::Percentage(30),  // Job list
            ])
            .split(chunks[0]);

        // Render based on current tab
        match self.current_tab {
            Tab::Output => {
                self.output_panel.render(frame, content_chunks[0]);
            }
            Tab::Jobs => {
                self.job_list.render(frame, content_chunks[0]);
            }
            Tab::History => {
                self.render_history_tab(frame, content_chunks[0]);
            }
            Tab::Settings => {
                self.render_settings_tab(frame, content_chunks[0]);
            }
        }

        // Always render job list on the right
        self.job_list.render(frame, content_chunks[1]);

        // Render command input
        self.command_input.render(frame, chunks[1]);

        // Render status bar
        self.status_bar.render(frame, chunks[2]);

        // Render overlays
        if self.search_bar.visible {
            self.search_bar.render(frame, main_area);
        }

        if self.help_popup.visible {
            self.help_popup.render(frame, main_area);
        }

        if self.show_command_palette {
            self.render_command_palette(frame, main_area);
        }
    }

    fn render_history_tab<B: Backend>(&self, frame: &mut Frame<B>, area: Rect) {
        let history_text = vec![
            Line::from("Command History"),
            Line::from(""),
            Line::from("• git status"),
            Line::from("• docker build -t app ."),
            Line::from("• cargo build"),
            Line::from("• nmap -sS 192.168.1.1"),
            Line::from(""),
            Line::from("Press Enter to execute a command from history"),
        ];

        let paragraph = ratatui::widgets::Paragraph::new(history_text)
            .style(Style::default().fg(Color::Rgb(200, 200, 200)))
            .block(
                Block::default()
                    .borders(Borders::ALL)
                    .border_style(Style::default().fg(Color::Rgb(100, 100, 100)))
                    .title("History")
            );

        frame.render_widget(paragraph, area);
    }

    fn render_settings_tab<B: Backend>(&self, frame: &mut Frame<B>, area: Rect) {
        let settings_text = vec![
            Line::from("Settings"),
            Line::from(""),
            Line::from("• Max concurrent jobs: 4"),
            Line::from("• Default timeout: 30s"),
            Line::from("• Show timestamps: ✓"),
            Line::from("• Word wrap: ✓"),
            Line::from("• Auto-scroll: ✓"),
            Line::from("• Theme: Dark"),
            Line::from(""),
            Line::from("Press Enter to modify settings"),
        ];

        let paragraph = ratatui::widgets::Paragraph::new(settings_text)
            .style(Style::default().fg(Color::Rgb(200, 200, 200)))
            .block(
                Block::default()
                    .borders(Borders::ALL)
                    .border_style(Style::default().fg(Color::Rgb(100, 100, 100)))
                    .title("Settings")
            );

        frame.render_widget(paragraph, area);
    }

    fn render_command_palette<B: Backend>(&self, frame: &mut Frame<B>, area: Rect) {
        let popup_area = Rect {
            x: area.x + area.width / 4,
            y: area.y + area.height / 4,
            width: area.width / 2,
            height: area.height / 2,
        };

        let commands = vec![
            "git status",
            "git add .",
            "git commit -m \"\"",
            "git push",
            "docker build -t .",
            "docker run -it",
            "cargo build",
            "cargo run",
            "cargo test",
            "nmap -sS",
            "ls -la",
            "ps aux",
        ];

        let items: Vec<ratatui::widgets::ListItem> = commands
            .iter()
            .enumerate()
            .map(|(i, cmd)| {
                let style = if i == 0 {
                    Style::default()
                        .fg(Color::Black)
                        .bg(Color::Rgb(100, 150, 200))
                } else {
                    Style::default()
                        .fg(Color::Rgb(200, 200, 200))
                        .bg(Color::Rgb(40, 40, 40))
                };

                ratatui::widgets::ListItem::new(Line::from(vec![
                    Span::styled(format!("{} ", i + 1), Style::default().fg(Color::Rgb(100, 100, 100))),
                    Span::styled(*cmd, style),
                ]))
            })
            .collect();

        let list = ratatui::widgets::List::new(items)
            .style(Style::default().bg(Color::Rgb(40, 40, 40)))
            .block(
                Block::default()
                    .borders(Borders::ALL)
                    .border_style(Style::default().fg(Color::Rgb(100, 150, 200)))
                    .title("Command Palette")
            );

        frame.render_widget(Clear, popup_area);
        frame.render_widget(list, popup_area);
    }

    pub fn get_tab_indicator(&self) -> Vec<Span> {
        let tabs = vec![
            ("Output", Tab::Output),
            ("Jobs", Tab::Jobs),
            ("History", Tab::History),
            ("Settings", Tab::Settings),
        ];

        tabs.into_iter()
            .map(|(name, tab)| {
                let style = if self.current_tab == tab {
                    Style::default()
                        .fg(Color::Black)
                        .bg(Color::Rgb(100, 150, 200))
                        .add_modifier(Modifier::BOLD)
                } else {
                    Style::default()
                        .fg(Color::Rgb(150, 150, 150))
                        .bg(Color::Rgb(40, 40, 40))
                };

                Span::styled(name, style)
            })
            .collect()
    }
}

impl Default for Ui {
    fn default() -> Self {
        Self::new()
    }
}
