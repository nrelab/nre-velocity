use ratatui::{
    backend::Backend,
    layout::{Constraint, Direction, Layout, Rect},
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::{Block, Borders, Clear, Paragraph},
    Frame,
};
use tui_input::{Input, State};
use crate::events::{AppEvent, TuiEvent};

#[derive(Debug, Clone)]
pub struct CommandInput {
    pub input: Input,
    pub state: State,
    pub cursor_visible: bool,
    pub suggestions: Vec<String>,
    pub selected_suggestion: usize,
    pub show_suggestions: bool,
}

impl CommandInput {
    pub fn new() -> Self {
        Self {
            input: Input::default(),
            state: State::default(),
            cursor_visible: true,
            suggestions: Vec::new(),
            selected_suggestion: 0,
            show_suggestions: false,
        }
    }

    pub fn handle_key_event(&mut self, key: crossterm::event::KeyEvent) -> Option<AppEvent> {
        match key.code {
            crossterm::event::KeyCode::Enter => {
                if self.show_suggestions && self.selected_suggestion < self.suggestions.len() {
                    self.input = Input::from(self.suggestions[self.selected_suggestion].clone());
                    self.show_suggestions = false;
                    None
                } else if !self.input.value().is_empty() {
                    let command = self.input.value().to_string();
                    self.input.reset();
                    self.show_suggestions = false;
                    Some(AppEvent::RunCommand(command))
                } else {
                    None
                }
            }
            crossterm::event::KeyCode::Tab => {
                if self.show_suggestions {
                    self.selected_suggestion = (self.selected_suggestion + 1) % self.suggestions.len();
                    None
                } else {
                    None
                }
            }
            crossterm::event::KeyCode::BackTab => {
                if self.show_suggestions && self.suggestions.len() > 0 {
                    self.selected_suggestion = if self.selected_suggestion == 0 {
                        self.suggestions.len() - 1
                    } else {
                        self.selected_suggestion - 1
                    };
                }
                None
            }
            crossterm::event::KeyCode::Esc => {
                self.show_suggestions = false;
                None
            }
            crossterm::event::KeyCode::Char(c) => {
                self.input.handle_key_event(&key);
                self.update_suggestions();
                None
            }
            crossterm::event::KeyCode::Backspace => {
                self.input.handle_key_event(&key);
                self.update_suggestions();
                None
            }
            crossterm::event::KeyCode::Delete => {
                self.input.handle_key_event(&key);
                None
            }
            crossterm::event::KeyCode::Left => {
                self.input.handle_key_event(&key);
                None
            }
            crossterm::event::KeyCode::Right => {
                self.input.handle_key_event(&key);
                None
            }
            crossterm::event::KeyCode::Home => {
                self.input.handle_key_event(&key);
                None
            }
            crossterm::event::KeyCode::End => {
                self.input.handle_key_event(&key);
                None
            }
            _ => {
                self.input.handle_key_event(&key);
                None
            }
        }
    }

    pub fn update_suggestions(&mut self) {
        let current_input = self.input.value();
        
        if current_input.len() >= 2 {
            // Simple suggestion logic - in real implementation, this would be more sophisticated
            let common_commands = vec![
                "git status", "git add .", "git commit -m \"\"", "git push",
                "docker build -t .", "docker run -it", "docker ps",
                "cargo build", "cargo run", "cargo test",
                "nmap -sS", "ls -la", "ps aux", "curl -I",
            ];
            
            self.suggestions = common_commands
                .into_iter()
                .filter(|cmd| cmd.contains(current_input))
                .collect();
            
            self.show_suggestions = !self.suggestions.is_empty();
            self.selected_suggestion = 0;
        } else {
            self.suggestions.clear();
            self.show_suggestions = false;
        }
    }

    pub fn render<B: Backend>(&mut self, frame: &mut Frame<B>, area: Rect) {
        let chunks = Layout::default()
            .direction(Direction::Vertical)
            .constraints([Constraint::Min(3), Constraint::Length(0)])
            .split(area);

        // Command input
        let input_style = Style::default()
            .fg(Color::Rgb(200, 200, 200))
            .bg(Color::Rgb(40, 40, 40));

        let input_paragraph = Paragraph::new(self.input.value())
            .style(input_style)
            .block(
                Block::default()
                    .borders(Borders::ALL)
                    .border_style(Style::default().fg(Color::Rgb(100, 100, 100)))
                    .title("Command")
            );

        frame.render_widget(input_paragraph, chunks[0]);

        // Suggestions popup
        if self.show_suggestions && !self.suggestions.is_empty() {
            let popup_area = Rect {
                x: chunks[0].x,
                y: chunks[0].y + chunks[0].height,
                width: chunks[0].width,
                height: (self.suggestions.len() as u16 + 2).min(10),
            };

            let suggestion_lines: Vec<Line> = self.suggestions
                .iter()
                .enumerate()
                .map(|(i, suggestion)| {
                    let style = if i == self.selected_suggestion {
                        Style::default()
                            .fg(Color::Black)
                            .bg(Color::Rgb(100, 150, 200))
                    } else {
                        Style::default()
                            .fg(Color::Rgb(200, 200, 200))
                            .bg(Color::Rgb(40, 40, 40))
                    };

                    Line::from(vec![Span::styled(suggestion.clone(), style)])
                })
                .collect();

            let suggestions_paragraph = Paragraph::new(suggestion_lines)
                .style(Style::default().bg(Color::Rgb(40, 40, 40)))
                .block(
                    Block::default()
                        .borders(Borders::ALL)
                        .border_style(Style::default().fg(Color::Rgb(100, 150, 200)))
                );

            frame.render_widget(Clear, popup_area);
            frame.render_widget(suggestions_paragraph, popup_area);
        }

        // Set cursor position
        if self.cursor_visible {
            let (x, y) = self.state.cursor(self.input.value());
            frame.set_cursor(chunks[0].x + x as u16 + 1, chunks[0].y + y as u16 + 1);
        }
    }
}

impl Default for CommandInput {
    fn default() -> Self {
        Self::new()
    }
}
