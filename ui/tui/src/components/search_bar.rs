use ratatui::{
    backend::Backend,
    layout::Rect,
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::{Block, Borders, Clear, Paragraph},
    Frame,
};
use tui_input::{Input, State};

#[derive(Debug, Clone)]
pub struct SearchBar {
    pub input: Input,
    pub state: State,
    pub visible: bool,
    pub cursor_visible: bool,
    pub search_results: usize,
    pub current_result: usize,
}

impl SearchBar {
    pub fn new() -> Self {
        Self {
            input: Input::default(),
            state: State::default(),
            visible: false,
            cursor_visible: true,
            search_results: 0,
            current_result: 0,
        }
    }

    pub fn show(&mut self) {
        self.visible = true;
        self.cursor_visible = true;
    }

    pub fn hide(&mut self) {
        self.visible = false;
        self.input.reset();
        self.search_results = 0;
        self.current_result = 0;
    }

    pub fn toggle(&mut self) {
        if self.visible {
            self.hide();
        } else {
            self.show();
        }
    }

    pub fn handle_key_event(&mut self, key: crossterm::event::KeyEvent) -> bool {
        if !self.visible {
            return false;
        }

        match key.code {
            crossterm::event::KeyCode::Enter => {
                self.hide();
                true
            }
            crossterm::event::KeyCode::Esc => {
                self.hide();
                true
            }
            crossterm::event::KeyCode::Char('/') => {
                // Ignore slash when already in search mode
                false
            }
            _ => {
                self.input.handle_key_event(&key);
                false
            }
        }
    }

    pub fn get_query(&self) -> &str {
        self.input.value()
    }

    pub fn set_results(&mut self, total: usize, current: usize) {
        self.search_results = total;
        self.current_result = current;
    }

    pub fn next_result(&mut self) -> bool {
        if self.search_results > 0 {
            self.current_result = (self.current_result + 1) % self.search_results;
            true
        } else {
            false
        }
    }

    pub fn previous_result(&mut self) -> bool {
        if self.search_results > 0 {
            self.current_result = if self.current_result == 0 {
                self.search_results - 1
            } else {
                self.current_result - 1
            };
            true
        } else {
            false
        }
    }

    pub fn render<B: Backend>(&mut self, frame: &mut Frame<B>, area: Rect) {
        if !self.visible {
            return;
        }

        // Create a popup area at the top
        let popup_area = Rect {
            x: area.x,
            y: area.y,
            width: area.width,
            height: 3.min(area.height),
        };

        let search_style = Style::default()
            .fg(Color::Rgb(200, 200, 200))
            .bg(Color::Rgb(40, 40, 40));

        let mut spans = vec![
            Span::styled(
                "🔍 ",
                Style::default().fg(Color::Rgb(150, 150, 150)),
            ),
            Span::styled(self.input.value(), search_style),
        ];

        // Add result count if we have results
        if self.search_results > 0 {
            spans.push(Span::styled(
                format!(" ({}/{})", self.current_result + 1, self.search_results),
                Style::default().fg(Color::Rgb(100, 150, 200)),
            ));
        }

        let search_paragraph = Paragraph::new(Line::from(spans))
            .style(search_style)
            .block(
                Block::default()
                    .borders(Borders::ALL)
                    .border_style(Style::default().fg(Color::Rgb(100, 150, 200)))
                    .title("Search")
            );

        frame.render_widget(Clear, popup_area);
        frame.render_widget(search_paragraph, popup_area);

        // Set cursor position
        if self.cursor_visible {
            let (x, y) = self.state.cursor(self.input.value());
            frame.set_cursor(popup_area.x + x as u16 + 3, popup_area.y + y as u16 + 1);
        }
    }
}

impl Default for SearchBar {
    fn default() -> Self {
        Self::new()
    }
}
