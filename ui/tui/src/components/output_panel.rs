use ratatui::{
    backend::Backend,
    layout::{Constraint, Direction, Layout, Rect},
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::{Block, Borders, List, ListItem, ListState, Paragraph, Wrap},
    Frame,
};
use engine::event::{Event, EventType};
use std::collections::VecDeque;

#[derive(Debug, Clone)]
pub struct OutputPanel {
    pub events: VecDeque<Event>,
    pub max_events: usize,
    pub scroll_offset: usize,
    pub state: ListState,
    pub filter: Option<String>,
    pub show_timestamps: bool,
    pub wrap_text: bool,
}

impl OutputPanel {
    pub fn new() -> Self {
        Self {
            events: VecDeque::with_capacity(10000),
            max_events: 10000,
            scroll_offset: 0,
            state: ListState::default(),
            filter: None,
            show_timestamps: true,
            wrap_text: true,
        }
    }

    pub fn add_event(&mut self, event: Event) {
        if self.events.len() >= self.max_events {
            self.events.pop_front();
        }
        self.events.push_back(event);
        
        // Auto-scroll to bottom
        if self.events.len() > 0 {
            self.state.select(Some(self.events.len() - 1));
            self.scroll_offset = self.events.len().saturating_sub(1);
        }
    }

    pub fn clear(&mut self) {
        self.events.clear();
        self.scroll_offset = 0;
        self.state.select(None);
    }

    pub fn scroll_up(&mut self, amount: usize) {
        self.scroll_offset = self.scroll_offset.saturating_sub(amount);
        if self.events.len() > 0 {
            self.state.select(Some(self.scroll_offset));
        }
    }

    pub fn scroll_down(&mut self, amount: usize) {
        self.scroll_offset = (self.scroll_offset + amount).min(self.events.len().saturating_sub(1));
        if self.events.len() > 0 {
            self.state.select(Some(self.scroll_offset));
        }
    }

    pub fn scroll_to_top(&mut self) {
        self.scroll_offset = 0;
        if self.events.len() > 0 {
            self.state.select(Some(0));
        }
    }

    pub fn scroll_to_bottom(&mut self) {
        self.scroll_offset = self.events.len().saturating_sub(1);
        if self.events.len() > 0 {
            self.state.select(Some(self.scroll_offset));
        }
    }

    pub fn set_filter(&mut self, filter: Option<String>) {
        self.filter = filter;
    }

    pub fn get_filtered_events(&self) -> Vec<&Event> {
        if let Some(filter) = &self.filter {
            self.events
                .iter()
                .filter(|event| {
                    let event_text = format!("{:?}", event.payload);
                    event_text.to_lowercase().contains(&filter.to_lowercase())
                        || event.source.to_lowercase().contains(&filter.to_lowercase())
                })
                .collect()
        } else {
            self.events.iter().collect()
        }
    }

    fn format_event(&self, event: &Event) -> Line {
        let mut spans = Vec::new();

        // Timestamp
        if self.show_timestamps {
            let timestamp = event.timestamp
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap_or_default()
                .as_secs();
            let time_str = std::time::UNIX_EPOCH
                .checked_add(std::time::Duration::from_secs(timestamp))
                .map(|dt| {
                    dt.elapsed()
                        .unwrap_or_default()
                        .as_secs()
                        .to_string()
                })
                .unwrap_or_else(|| "??".to_string());
            
            spans.push(Span::styled(
                format!("[{}] ", time_str),
                Style::default().fg(Color::Rgb(100, 100, 100)),
            ));
        }

        // Source
        spans.push(Span::styled(
            format!("{}: ", event.source),
            Style::default()
                .fg(Color::Rgb(150, 150, 200))
                .add_modifier(Modifier::BOLD),
        ));

        // Event content based on type
        let (content, style) = match &event.event_type {
            EventType::Log => {
                let message = event.payload
                    .get("message")
                    .and_then(|v| v.as_str())
                    .unwrap_or("");
                (message.to_string(), Style::default().fg(Color::Rgb(200, 200, 200)))
            }
            EventType::Error => {
                let error = event.payload
                    .get("error")
                    .and_then(|v| v.as_str())
                    .unwrap_or("");
                (error.to_string(), Style::default().fg(Color::Rgb(255, 100, 100)))
            }
            EventType::Progress => {
                let current = event.payload
                    .get("current")
                    .and_then(|v| v.as_u64())
                    .unwrap_or(0);
                let total = event.payload
                    .get("total")
                    .and_then(|v| v.as_u64())
                    .unwrap_or(0);
                let message = event.payload
                    .get("message")
                    .and_then(|v| v.as_str())
                    .unwrap_or("");
                
                (format!("[{}/{}] {}", current, total, message), 
                 Style::default().fg(Color::Rgb(100, 200, 255)))
            }
            EventType::Result => {
                let result = format!("{:?}", event.payload);
                (result, Style::default().fg(Color::Rgb(100, 255, 100)))
            }
            EventType::Status => {
                let status = event.payload
                    .get("status")
                    .and_then(|v| v.as_str())
                    .unwrap_or("");
                (status.to_string(), Style::default().fg(Color::Rgb(255, 255, 100)))
            }
            EventType::Metric => {
                let name = event.payload
                    .get("name")
                    .and_then(|v| v.as_str())
                    .unwrap_or("");
                let value = event.payload
                    .get("value")
                    .and_then(|v| v.as_f64())
                    .unwrap_or(0.0);
                (format!("{}: {:.2}", name, value), 
                 Style::default().fg(Color::Rgb(255, 200, 100)))
            }
        };

        spans.push(Span::styled(content, style));
        Line::from(spans)
    }

    pub fn render<B: Backend>(&mut self, frame: &mut Frame<B>, area: Rect) {
        let filtered_events = self.get_filtered_events();
        
        let items: Vec<ListItem> = filtered_events
            .iter()
            .map(|event| ListItem::new(self.format_event(event)))
            .collect();

        let list = List::new(items)
            .block(
                Block::default()
                    .borders(Borders::ALL)
                    .border_style(Style::default().fg(Color::Rgb(100, 100, 100)))
                    .title(format!("Output ({})", filtered_events.len()))
            )
            .highlight_style(Style::default().bg(Color::Rgb(60, 60, 60)));

        frame.render_stateful_widget(list, area, &mut self.state);
    }
}

impl Default for OutputPanel {
    fn default() -> Self {
        Self::new()
    }
}
