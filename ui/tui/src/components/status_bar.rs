use ratatui::{
    backend::Backend,
    layout::{Constraint, Direction, Layout, Rect},
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::{Block, Borders, Paragraph},
    Frame,
};
use std::time::{Duration, Instant};

#[derive(Debug, Clone)]
pub struct StatusBar {
    pub message: String,
    pub start_time: Instant,
    pub active_jobs: usize,
    pub total_jobs: usize,
    pub cpu_usage: f64,
    pub memory_usage: f64,
    pub network_status: NetworkStatus,
}

#[derive(Debug, Clone)]
pub enum NetworkStatus {
    Connected,
    Disconnected,
    Checking,
}

impl StatusBar {
    pub fn new() -> Self {
        Self {
            message: "Ready".to_string(),
            start_time: Instant::now(),
            active_jobs: 0,
            total_jobs: 0,
            cpu_usage: 0.0,
            memory_usage: 0.0,
            network_status: NetworkStatus::Connected,
        }
    }

    pub fn set_message(&mut self, message: String) {
        self.message = message;
    }

    pub fn update_job_stats(&mut self, active: usize, total: usize) {
        self.active_jobs = active;
        self.total_jobs = total;
    }

    pub fn update_system_stats(&mut self, cpu: f64, memory: f64) {
        self.cpu_usage = cpu;
        self.memory_usage = memory;
    }

    pub fn update_network_status(&mut self, status: NetworkStatus) {
        self.network_status = status;
    }

    fn format_uptime(&self) -> String {
        let duration = self.start_time.elapsed();
        let hours = duration.as_secs() / 3600;
        let minutes = (duration.as_secs() % 3600) / 60;
        let seconds = duration.as_secs() % 60;
        
        if hours > 0 {
            format!("{:02}:{:02}:{:02}", hours, minutes, seconds)
        } else {
            format!("{:02}:{:02}", minutes, seconds)
        }
    }

    fn format_network_status(&self) -> (String, Style) {
        match self.network_status {
            NetworkStatus::Connected => ("🌐 Connected".to_string(), 
                                        Style::default().fg(Color::Rgb(100, 255, 100))),
            NetworkStatus::Disconnected => ("📴 Disconnected".to_string(), 
                                           Style::default().fg(Color::Rgb(255, 100, 100))),
            NetworkStatus::Checking => ("🔄 Checking".to_string(), 
                                       Style::default().fg(Color::Rgb(255, 255, 100))),
        }
    }

    fn format_system_stats(&self) -> Vec<Span> {
        let mut spans = Vec::new();

        // CPU usage
        spans.push(Span::styled(
            "CPU: ",
            Style::default().fg(Color::Rgb(150, 150, 150)),
        ));
        
        let cpu_color = if self.cpu_usage < 50.0 {
            Color::Rgb(100, 255, 100)
        } else if self.cpu_usage < 80.0 {
            Color::Rgb(255, 255, 100)
        } else {
            Color::Rgb(255, 100, 100)
        };

        spans.push(Span::styled(
            format!("{:.1}%", self.cpu_usage),
            Style::default().fg(cpu_color),
        ));

        spans.push(Span::styled(
            " | ",
            Style::default().fg(Color::Rgb(100, 100, 100)),
        ));

        // Memory usage
        spans.push(Span::styled(
            "MEM: ",
            Style::default().fg(Color::Rgb(150, 150, 150)),
        ));
        
        let mem_color = if self.memory_usage < 50.0 {
            Color::Rgb(100, 255, 100)
        } else if self.memory_usage < 80.0 {
            Color::Rgb(255, 255, 100)
        } else {
            Color::Rgb(255, 100, 100)
        };

        spans.push(Span::styled(
            format!("{:.1}%", self.memory_usage),
            Style::default().fg(mem_color),
        ));

        spans
    }

    fn format_job_stats(&self) -> Vec<Span> {
        let mut spans = Vec::new();

        spans.push(Span::styled(
            "Jobs: ",
            Style::default().fg(Color::Rgb(150, 150, 150)),
        ));

        let jobs_color = if self.active_jobs == 0 {
            Color::Rgb(100, 255, 100)
        } else if self.active_jobs < 4 {
            Color::Rgb(255, 255, 100)
        } else {
            Color::Rgb(255, 100, 100)
        };

        spans.push(Span::styled(
            format!("{}/{}", self.active_jobs, self.total_jobs),
            Style::default().fg(jobs_color),
        ));

        spans
    }

    pub fn render<B: Backend>(&mut self, frame: &mut Frame<B>, area: Rect) {
        let chunks = Layout::default()
            .direction(Direction::Horizontal)
            .constraints([
                Constraint::Min(20),  // Message
                Constraint::Length(15), // System stats
                Constraint::Length(12), // Job stats
                Constraint::Length(15), // Network status
                Constraint::Length(10), // Uptime
            ])
            .split(area);

        // Status message
        let message_paragraph = Paragraph::new(Line::from(vec![
            Span::styled(
                "🚀 ",
                Style::default().fg(Color::Rgb(100, 200, 255)),
            ),
            Span::styled(
                &self.message,
                Style::default().fg(Color::Rgb(200, 200, 200)),
            ),
        ]))
        .block(Block::default().borders(Borders::ALL & !Borders::RIGHT));

        frame.render_widget(message_paragraph, chunks[0]);

        // System stats
        let system_stats = self.format_system_stats();
        let system_paragraph = Paragraph::new(Line::from(system_stats))
            .style(Style::default().fg(Color::Rgb(200, 200, 200)))
            .block(Block::default().borders(Borders::ALL & !Borders::RIGHT));

        frame.render_widget(system_paragraph, chunks[1]);

        // Job stats
        let job_stats = self.format_job_stats();
        let job_paragraph = Paragraph::new(Line::from(job_stats))
            .style(Style::default().fg(Color::Rgb(200, 200, 200)))
            .block(Block::default().borders(Borders::ALL & !Borders::RIGHT));

        frame.render_widget(job_paragraph, chunks[2]);

        // Network status
        let (network_text, network_style) = self.format_network_status();
        let network_paragraph = Paragraph::new(Line::from(vec![
            Span::styled(network_text, network_style),
        ]))
        .block(Block::default().borders(Borders::ALL & !Borders::RIGHT));

        frame.render_widget(network_paragraph, chunks[3]);

        // Uptime
        let uptime_paragraph = Paragraph::new(Line::from(vec![
            Span::styled(
                "⏱ ",
                Style::default().fg(Color::Rgb(150, 150, 150)),
            ),
            Span::styled(
                self.format_uptime(),
                Style::default().fg(Color::Rgb(200, 200, 200)),
            ),
        ]))
        .block(Block::default().borders(Borders::ALL));

        frame.render_widget(uptime_paragraph, chunks[4]);
    }
}

impl Default for StatusBar {
    fn default() -> Self {
        Self::new()
    }
}
