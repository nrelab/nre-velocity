use ratatui::{
    backend::Backend,
    layout::{Constraint, Direction, Layout, Rect},
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::{Block, Borders, List, ListItem, ListState, Table, Row},
    Frame,
};
use engine::scheduler::{JobStatus, QueueInfo};
use std::collections::HashMap;
use uuid::Uuid;

#[derive(Debug, Clone)]
pub struct JobInfo {
    pub id: Uuid,
    pub command: String,
    pub status: JobStatus,
    pub start_time: std::time::SystemTime,
    pub progress: Option<f64>,
}

#[derive(Debug, Clone)]
pub struct JobList {
    pub jobs: HashMap<Uuid, JobInfo>,
    pub state: ListState,
    pub selected_job: Option<Uuid>,
    pub show_details: bool,
    pub queue_info: QueueInfo,
}

impl JobList {
    pub fn new() -> Self {
        Self {
            jobs: HashMap::new(),
            state: ListState::default(),
            selected_job: None,
            show_details: false,
            queue_info: QueueInfo {
                pending_count: 0,
                running_count: 0,
                completed_count: 0,
                failed_count: 0,
                max_concurrent: 4,
            },
        }
    }

    pub fn add_job(&mut self, job_info: JobInfo) {
        self.jobs.insert(job_info.id, job_info);
    }

    pub fn update_job_status(&mut self, job_id: Uuid, status: JobStatus) {
        if let Some(job) = self.jobs.get_mut(&job_id) {
            job.status = status;
        }
    }

    pub fn update_job_progress(&mut self, job_id: Uuid, progress: f64) {
        if let Some(job) = self.jobs.get_mut(&job_id) {
            job.progress = Some(progress);
        }
    }

    pub fn remove_job(&mut self, job_id: Uuid) {
        self.jobs.remove(&job_id);
        if self.selected_job == Some(job_id) {
            self.selected_job = None;
        }
    }

    pub fn get_selected_job(&self) -> Option<&JobInfo> {
        self.selected_job.and_then(|id| self.jobs.get(&id))
    }

    pub fn select_next(&mut self) {
        let job_ids: Vec<Uuid> = self.jobs.keys().cloned().collect();
        if let Some(current) = self.selected_job {
            if let Some(pos) = job_ids.iter().position(|&id| id == current) {
                let next_pos = (pos + 1) % job_ids.len();
                self.selected_job = Some(job_ids[next_pos]);
                self.state.select(Some(next_pos));
            }
        } else if !job_ids.is_empty() {
            self.selected_job = Some(job_ids[0]);
            self.state.select(Some(0));
        }
    }

    pub fn select_previous(&mut self) {
        let job_ids: Vec<Uuid> = self.jobs.keys().cloned().collect();
        if let Some(current) = self.selected_job {
            if let Some(pos) = job_ids.iter().position(|&id| id == current) {
                let prev_pos = if pos == 0 { job_ids.len() - 1 } else { pos - 1 };
                self.selected_job = Some(job_ids[prev_pos]);
                self.state.select(Some(prev_pos));
            }
        } else if !job_ids.is_empty() {
            self.selected_job = Some(job_ids[job_ids.len() - 1]);
            self.state.select(Some(job_ids.len() - 1));
        }
    }

    pub fn toggle_details(&mut self) {
        self.show_details = !self.show_details;
    }

    fn format_job_status(&self, status: &JobStatus) -> (String, Style) {
        match status {
            JobStatus::Pending => ("⏳ Pending".to_string(), 
                                 Style::default().fg(Color::Rgb(255, 255, 100))),
            JobStatus::Running => ("▶ Running".to_string(), 
                                  Style::default().fg(Color::Rgb(100, 200, 255))),
            JobStatus::Completed => ("✓ Completed".to_string(), 
                                    Style::default().fg(Color::Rgb(100, 255, 100))),
            JobStatus::Failed => ("✗ Failed".to_string(), 
                                 Style::default().fg(Color::Rgb(255, 100, 100))),
        }
    }

    fn format_job_item(&self, job: &JobInfo) -> Line {
        let mut spans = Vec::new();

        // Status indicator
        let (status_text, status_style) = self.format_job_status(&job.status);
        spans.push(Span::styled(
            format!("{} ", status_text),
            status_style.add_modifier(Modifier::BOLD),
        ));

        // Command (truncated if too long)
        let command = if job.command.len() > 50 {
            format!("{}...", &job.command[..47])
        } else {
            job.command.clone()
        };
        spans.push(Span::styled(
            command,
            Style::default().fg(Color::Rgb(200, 200, 200)),
        ));

        // Progress bar if available
        if let Some(progress) = job.progress {
            let progress_bar = self.create_progress_bar(progress);
            spans.push(Span::styled(
                format!(" {}", progress_bar),
                Style::default().fg(Color::Rgb(100, 150, 200)),
            ));
        }

        Line::from(spans)
    }

    fn create_progress_bar(&self, progress: f64) -> String {
        let width = 10;
        let filled = (progress * width as f64) as usize;
        let empty = width - filled;
        
        format!("[{}{}]", "█".repeat(filled), "░".repeat(empty))
    }

    pub fn render<B: Backend>(&mut self, frame: &mut Frame<B>, area: Rect) {
        let chunks = Layout::default()
            .direction(Direction::Vertical)
            .constraints([Constraint::Min(3), Constraint::Length(3)])
            .split(area);

        // Job list
        let job_ids: Vec<Uuid> = self.jobs.keys().cloned().collect();
        let items: Vec<ListItem> = job_ids
            .iter()
            .filter_map(|id| self.jobs.get(id))
            .map(|job| ListItem::new(self.format_job_item(job)))
            .collect();

        let list = List::new(items)
            .block(
                Block::default()
                    .borders(Borders::ALL)
                    .border_style(Style::default().fg(Color::Rgb(100, 100, 100)))
                    .title(format!("Jobs ({})", self.jobs.len()))
            )
            .highlight_style(Style::default().bg(Color::Rgb(60, 60, 60)));

        frame.render_stateful_widget(list, chunks[0], &mut self.state);

        // Queue info and details
        let info_text = format!(
            "Queue: {} pending, {} running, {} completed, {} failed (max: {})",
            self.queue_info.pending_count,
            self.queue_info.running_count,
            self.queue_info.completed_count,
            self.queue_info.failed_count,
            self.queue_info.max_concurrent
        );

        let info_paragraph = ratatui::widgets::Paragraph::new(info_text)
            .style(Style::default().fg(Color::Rgb(150, 150, 150)))
            .block(
                Block::default()
                    .borders(Borders::ALL)
                    .border_style(Style::default().fg(Color::Rgb(100, 100, 100)))
                    .title("Queue Info")
            );

        frame.render_widget(info_paragraph, chunks[1]);

        // Job details popup
        if self.show_details {
            if let Some(job) = self.get_selected_job() {
                let popup_area = Rect {
                    x: area.x + area.width / 4,
                    y: area.y + area.height / 4,
                    width: area.width / 2,
                    height: area.height / 2,
                };

                let details = vec![
                    Line::from(vec![
                        Span::styled("ID: ", Style::default().fg(Color::Rgb(150, 150, 150))),
                        Span::styled(job.id.to_string(), Style::default().fg(Color::Rgb(200, 200, 200))),
                    ]),
                    Line::from(vec![
                        Span::styled("Command: ", Style::default().fg(Color::Rgb(150, 150, 150))),
                        Span::styled(&job.command, Style::default().fg(Color::Rgb(200, 200, 200))),
                    ]),
                    Line::from(vec![
                        Span::styled("Status: ", Style::default().fg(Color::Rgb(150, 150, 150))),
                    ]).spans.extend(self.format_job_status(&job.status).0.chars().map(|c| 
                        Span::styled(c.to_string(), self.format_job_status(&job.status).1)
                    )),
                    Line::from(vec![
                        Span::styled("Started: ", Style::default().fg(Color::Rgb(150, 150, 150))),
                        Span::styled(
                            format!("{:?}", job.start_time),
                            Style::default().fg(Color::Rgb(200, 200, 200))
                        ),
                    ]),
                ];

                let details_paragraph = ratatui::widgets::Paragraph::new(details)
                    .style(Style::default().bg(Color::Rgb(40, 40, 40)))
                    .block(
                        Block::default()
                            .borders(Borders::ALL)
                            .border_style(Style::default().fg(Color::Rgb(100, 150, 200)))
                            .title("Job Details")
                    );

                frame.render_widget(ratatui::widgets::Clear, popup_area);
                frame.render_widget(details_paragraph, popup_area);
            }
        }
    }
}

impl Default for JobList {
    fn default() -> Self {
        Self::new()
    }
}
