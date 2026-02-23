use ratatui::{
    backend::Backend,
    layout::{Constraint, Direction, Layout, Rect},
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::{Block, Borders, Clear, List, ListItem, Paragraph},
    Frame,
};

#[derive(Debug, Clone)]
pub struct HelpPopup {
    pub visible: bool,
    pub current_section: usize,
}

impl HelpPopup {
    pub fn new() -> Self {
        Self {
            visible: false,
            current_section: 0,
        }
    }

    pub fn show(&mut self) {
        self.visible = true;
        self.current_section = 0;
    }

    pub fn hide(&mut self) {
        self.visible = false;
    }

    pub fn toggle(&mut self) {
        if self.visible {
            self.hide();
        } else {
            self.show();
        }
    }

    pub fn next_section(&mut self) {
        self.current_section = (self.current_section + 1) % self.get_sections().len();
    }

    pub fn previous_section(&mut self) {
        self.current_section = if self.current_section == 0 {
            self.get_sections().len() - 1
        } else {
            self.current_section - 1
        };
    }

    fn get_sections(&self) -> Vec<(&'static str, Vec<&'static str>)> {
        vec![
            ("Navigation", vec![
                "↑/↓ - Navigate lists",
                "Tab/Shift+Tab - Navigate UI elements",
                "Page Up/Down - Scroll output",
                "Home/End - Jump to start/end",
            ]),
            ("Commands", vec![
                "Enter - Execute command/select item",
                "Esc - Cancel/close popup",
                "Ctrl+C - Quit application",
                "Ctrl+L - Clear output",
                "Ctrl+S - Save session",
                "Ctrl+O - Load session",
            ]),
            ("Search", vec![
                "/ - Open search bar",
                "n - Next search result",
                "N - Previous search result",
                "Esc - Close search",
            ]),
            ("Job Management", vec![
                "Ctrl+R - Run command",
                "Ctrl+K - Cancel selected job",
                "Ctrl+J - Focus job list",
                "Ctrl+D - Toggle job details",
            ]),
            ("UI Controls", vec![
                "F1 - Toggle this help",
                "F2 - Toggle command palette",
                "F3 - Switch to output tab",
                "F4 - Switch to jobs tab",
                "F5 - Switch to history tab",
                "F6 - Switch to settings tab",
            ]),
            ("Advanced", vec![
                "Ctrl+T - Toggle timestamps",
                "Ctrl+W - Toggle word wrap",
                "Ctrl+F - Toggle filter",
                "Ctrl+H - Toggle auto-scroll",
                "Ctrl+P - Pause/resume output",
            ]),
        ]
    }

    fn get_keybindings_summary(&self) -> Vec<(&'static str, &'static str)> {
        vec![
            ("Ctrl+C", "Quit"),
            ("Ctrl+L", "Clear output"),
            ("Ctrl+S", "Save session"),
            ("/", "Search"),
            ("F1", "Help"),
            ("Esc", "Cancel"),
            ("Enter", "Execute"),
            ("↑/↓", "Navigate"),
        ]
    }

    pub fn render<B: Backend>(&mut self, frame: &mut Frame<B>, area: Rect) {
        if !self.visible {
            return;
        }

        // Create a centered popup
        let popup_area = Rect {
            x: area.x + area.width / 8,
            y: area.y + area.height / 8,
            width: area.width * 3 / 4,
            height: area.height * 3 / 4,
        };

        let chunks = Layout::default()
            .direction(Direction::Vertical)
            .constraints([
                Constraint::Length(3),  // Title
                Constraint::Min(5),      // Content
                Constraint::Length(3),  // Navigation hint
            ])
            .split(popup_area);

        // Title
        let title = Paragraph::new(Line::from(vec![
            Span::styled(
                "📚 ",
                Style::default().fg(Color::Rgb(100, 200, 255)),
            ),
            Span::styled(
                "CLI Accelerator - Help",
                Style::default()
                    .fg(Color::Rgb(200, 200, 200))
                    .add_modifier(Modifier::BOLD),
            ),
        ]))
        .style(Style::default().bg(Color::Rgb(40, 40, 40)))
        .block(
            Block::default()
                .borders(Borders::ALL)
                .border_style(Style::default().fg(Color::Rgb(100, 150, 200)))
        );

        frame.render_widget(title, chunks[0]);

        // Content
        let sections = self.get_sections();
        if let Some((section_name, commands)) = sections.get(self.current_section) {
            let mut items = Vec::new();
            
            // Section header
            items.push(ListItem::new(Line::from(vec![
                Span::styled(
                    *section_name,
                    Style::default()
                        .fg(Color::Rgb(100, 200, 255))
                        .add_modifier(Modifier::BOLD),
                ),
            ])));

            items.push(ListItem::new(Line::from(""))); // Empty line

            // Commands
            for command in commands {
                items.push(ListItem::new(Line::from(vec![
                    Span::styled("  ", Style::default()),
                    Span::styled(
                        *command,
                        Style::default().fg(Color::Rgb(200, 200, 200)),
                    ),
                ])));
            }

            let list = List::new(items)
                .style(Style::default().bg(Color::Rgb(40, 40, 40)))
                .block(Block::default());

            frame.render_widget(list, chunks[1]);
        }

        // Navigation hint
        let nav_text = format!(
            "Section {}/{} | ←/→ - Navigate sections | Esc - Close",
            self.current_section + 1,
            sections.len()
        );

        let nav_paragraph = Paragraph::new(Line::from(vec![
            Span::styled(
                "💡 ",
                Style::default().fg(Color::Rgb(150, 150, 150)),
            ),
            Span::styled(
                nav_text,
                Style::default().fg(Color::Rgb(150, 150, 150)),
            ),
        ]))
        .style(Style::default().bg(Color::Rgb(40, 40, 40)))
        .block(
            Block::default()
                .borders(Borders::ALL)
                .border_style(Style::default().fg(Color::Rgb(100, 150, 200)))
        );

        frame.render_widget(nav_paragraph, chunks[2]);

        // Render the popup
        frame.render_widget(Clear, popup_area);
    }

    pub fn render_quick_help<B: Backend>(&self, frame: &mut Frame<B>, area: Rect) {
        let keybindings = self.get_keybindings_summary();
        
        let chunks = Layout::default()
            .direction(Direction::Horizontal)
            .constraints(
                keybindings
                    .iter()
                    .map(|_| Constraint::Length(15))
                    .collect::<Vec<_>>()
            )
            .split(area);

        for (i, (key, description)) in keybindings.iter().enumerate() {
            if i < chunks.len() {
                let text = Line::from(vec![
                    Span::styled(
                        *key,
                        Style::default()
                            .fg(Color::Rgb(100, 200, 255))
                            .add_modifier(Modifier::BOLD),
                    ),
                    Span::styled(
                        " - ",
                        Style::default().fg(Color::Rgb(100, 100, 100)),
                    ),
                    Span::styled(
                        *description,
                        Style::default().fg(Color::Rgb(150, 150, 150)),
                    ),
                ]);

                let paragraph = Paragraph::new(text);
                frame.render_widget(paragraph, chunks[i]);
            }
        }
    }
}

impl Default for HelpPopup {
    fn default() -> Self {
        Self::new()
    }
}
