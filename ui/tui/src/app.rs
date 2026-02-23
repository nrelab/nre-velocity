use ratatui::{
    backend::{Backend, CrosstermBackend},
    Terminal,
};
use std::io;
use std::time::Duration;
use tokio::time::sleep;
use tracing::{error, info};

use crate::events::{AppEvent, TuiEvent};
use crate::ui::Ui;
use engine::event::Event;

pub struct TuiApp {
    pub ui: Ui,
    pub should_quit: bool,
}

impl TuiApp {
    pub fn new() -> Self {
        Self {
            ui: Ui::new(),
            should_quit: false,
        }
    }

    pub async fn run<B: Backend>(&mut self, terminal: &mut Terminal<B>) -> Result<(), Box<dyn std::error::Error>> {
        let mut event_handler = crate::events::EventHandler::new();
        event_handler.run().await?;

        // Initialize terminal
        terminal.clear()?;
        terminal.hide_cursor()?;

        info!("TUI application started");

        while !self.should_quit {
            // Draw UI
            terminal.draw(|f| {
                self.ui.render(f);
            })?;

            // Handle events
            if let Some(event) = event_handler.next().await {
                self.handle_tui_event(event).await?;
            }

            // Small delay to prevent high CPU usage
            sleep(Duration::from_millis(10)).await;
        }

        // Cleanup
        terminal.show_cursor()?;
        terminal.clear()?;

        info!("TUI application stopped");
        Ok(())
    }

    async fn handle_tui_event(&mut self, event: TuiEvent) -> Result<(), Box<dyn std::error::Error>> {
        match event {
            TuiEvent::Key(key) => {
                // Handle search mode first
                if self.ui.search_bar.visible {
                    let should_hide = self.ui.search_bar.handle_key_event(key);
                    if should_hide {
                        self.ui.search_bar.hide();
                    }
                    return Ok(());
                }

                // Handle help popup
                if self.ui.help_popup.visible {
                    match key.code {
                        crossterm::event::KeyCode::Esc => {
                            self.ui.help_popup.hide();
                        }
                        crossterm::event::KeyCode::Left => {
                            self.ui.help_popup.previous_section();
                        }
                        crossterm::event::KeyCode::Right => {
                            self.ui.help_popup.next_section();
                        }
                        _ => {}
                    }
                    return Ok(());
                }

                // Handle command palette
                if self.ui.show_command_palette {
                    match key.code {
                        crossterm::event::KeyCode::Esc => {
                            self.ui.show_command_palette = false;
                        }
                        crossterm::event::KeyCode::Enter => {
                            // Execute selected command
                            self.ui.show_command_palette = false;
                        }
                        crossterm::event::KeyCode::Up => {
                            // Navigate palette up
                        }
                        crossterm::event::KeyCode::Down => {
                            // Navigate palette down
                        }
                        _ => {}
                    }
                    return Ok(());
                }

                // Global keybindings
                match key.code {
                    crossterm::event::KeyCode::Char('c') if key.modifiers.contains(crossterm::event::KeyModifiers::CONTROL) => {
                        self.should_quit = true;
                    }
                    crossterm::event::KeyCode::Char('l') if key.modifiers.contains(crossterm::event::KeyModifiers::Control) => {
                        self.ui.output_panel.clear();
                        self.ui.status_bar.set_message("Output cleared".to_string());
                    }
                    crossterm::event::KeyCode::Char('s') if key.modifiers.contains(crossterm::event::KeyModifiers::Control) => {
                        // Save session
                        self.ui.status_bar.set_message("Session saved".to_string());
                    }
                    crossterm::event::KeyCode::Char('o') if key.modifiers.contains(crossterm::event::KeyModifiers::Control) => {
                        // Load session
                        self.ui.status_bar.set_message("Session loaded".to_string());
                    }
                    crossterm::event::KeyCode::Char('/') => {
                        self.ui.search_bar.show();
                    }
                    crossterm::event::KeyCode::F1 => {
                        self.ui.help_popup.toggle();
                    }
                    crossterm::event::KeyCode::F2 => {
                        self.ui.show_command_palette = !self.ui.show_command_palette;
                    }
                    crossterm::event::KeyCode::F3 => {
                        self.ui.current_tab = crate::events::Tab::Output;
                    }
                    crossterm::event::KeyCode::F4 => {
                        self.ui.current_tab = crate::events::Tab::Jobs;
                    }
                    crossterm::event::KeyCode::F5 => {
                        self.ui.current_tab = crate::events::Tab::History;
                    }
                    crossterm::event::KeyCode::F6 => {
                        self.ui.current_tab = crate::events::Tab::Settings;
                    }
                    crossterm::event::KeyCode::Tab => {
                        // Cycle through tabs
                        self.ui.current_tab = match self.ui.current_tab {
                            crate::events::Tab::Output => crate::events::Tab::Jobs,
                            crate::events::Tab::Jobs => crate::events::Tab::History,
                            crate::events::Tab::History => crate::events::Tab::Settings,
                            crate::events::Tab::Settings => crate::events::Tab::Output,
                        };
                    }
                    _ => {
                        // Handle command input
                        if let Some(app_event) = self.ui.command_input.handle_key_event(key) {
                            self.handle_app_event(app_event).await?;
                        }
                    }
                }
            }
            TuiEvent::Resize(width, height) => {
                // Terminal resize is handled automatically by ratatui
                self.ui.status_bar.set_message(format!("Terminal resized: {}x{}", width, height));
            }
            TuiEvent::Quit => {
                self.should_quit = true;
            }
            TuiEvent::AppEvent(app_event) => {
                self.handle_app_event(app_event).await?;
            }
            _ => {}
        }

        Ok(())
    }

    async fn handle_app_event(&mut self, event: AppEvent) -> Result<(), Box<dyn std::error::Error>> {
        match event {
            AppEvent::RunCommand(command) => {
                self.ui.status_bar.set_message(format!("Running: {}", command));
                
                // Add command to output
                let command_event = Event::log("user".to_string(), format!("$ {}", command));
                self.ui.output_panel.add_event(command_event);
                
                // Here you would actually execute the command
                // For now, just simulate it
                let start_event = Event::status("system".to_string(), "Command started".to_string());
                self.ui.output_panel.add_event(start_event);
                
                // Update job list
                use engine::scheduler::JobInfo;
                use std::time::SystemTime;
                use uuid::Uuid;
                
                let job_info = JobInfo {
                    id: Uuid::new_v4(),
                    command: command.clone(),
                    status: engine::scheduler::JobStatus::Running,
                    start_time: SystemTime::now(),
                    progress: None,
                };
                
                self.ui.job_list.add_job(job_info);
                self.ui.status_bar.update_job_stats(1, 1);
            }
            AppEvent::CancelJob(job_id) => {
                self.ui.status_bar.set_message(format!("Cancelling job: {}", job_id));
                // Here you would actually cancel the job
            }
            AppEvent::ClearOutput => {
                self.ui.output_panel.clear();
                self.ui.status_bar.set_message("Output cleared".to_string());
            }
            AppEvent::SaveSession => {
                self.ui.status_bar.set_message("Session saved".to_string());
            }
            AppEvent::LoadSession => {
                self.ui.status_bar.set_message("Session loaded".to_string());
            }
            _ => {}
        }

        // Handle UI-specific events
        if let Some(result_event) = self.ui.handle_app_event(event) {
            // Handle any events that need to be processed by the main app
            match result_event {
                AppEvent::RunCommand(_) => {
                    // Already handled above
                }
                AppEvent::CancelJob(_) => {
                    // Already handled above
                }
                _ => {}
            }
        }

        Ok(())
    }

    pub fn add_event(&mut self, event: Event) {
        self.ui.output_panel.add_event(event);
    }
}

impl Default for TuiApp {
    fn default() -> Self {
        Self::new()
    }
}

pub async fn run_tui() -> Result<(), Box<dyn std::error::Error>> {
    // Initialize crossterm
    crossterm::terminal::enable_raw_mode()?;
    crossterm::execute!(
        io::stdout(),
        crossterm::terminal::EnterAlternateScreen,
        crossterm::event::EnableMouseCapture
    )?;

    let mut terminal = Terminal::new(CrosstermBackend::new(io::stdout()))?;
    let mut app = TuiApp::new();

    // Run the application
    let result = app.run(&mut terminal).await;

    // Restore terminal
    crossterm::execute!(
        io::stdout(),
        crossterm::event::DisableMouseCapture,
        crossterm::terminal::LeaveAlternateScreen
    )?;
    crossterm::terminal::disable_raw_mode()?;

    result
}
