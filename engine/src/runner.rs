use crate::event::Event;
use async_process::{Command, Stdio};
use futures::io::{AsyncBufReadExt, BufReader};
use portable_pty::{native_pty_system, CommandBuilder, PtySize, PtySystem};
use std::collections::HashMap;
use std::sync::Arc;
use tokio::sync::{mpsc, RwLock};
use tracing::{error, info, warn};
use uuid::Uuid;

#[derive(Debug, Clone)]
pub struct ProcessConfig {
    pub command: String,
    pub args: Vec<String>,
    pub working_dir: Option<String>,
    pub env: HashMap<String, String>,
    pub use_pty: bool,
}

#[derive(Debug)]
pub struct ProcessHandle {
    pub id: Uuid,
    pub config: ProcessConfig,
    pub status: ProcessStatus,
    pub start_time: std::time::SystemTime,
    pub event_sender: mpsc::UnboundedSender<Event>,
}

#[derive(Debug, Clone)]
pub enum ProcessStatus {
    Pending,
    Running,
    Completed,
    Failed(String),
    Cancelled,
}

pub struct Runner {
    processes: Arc<RwLock<HashMap<Uuid, ProcessHandle>>>,
    event_sender: mpsc::UnboundedSender<Event>,
    pty_system: Box<dyn PtySystem>,
}

impl Runner {
    pub fn new(event_sender: mpsc::UnboundedSender<Event>) -> Self {
        Self {
            processes: Arc::new(RwLock::new(HashMap::new())),
            event_sender,
            pty_system: native_pty_system(),
        }
    }

    pub async fn execute(&self, config: ProcessConfig) -> Result<Uuid, Box<dyn std::error::Error>> {
        let process_id = Uuid::new_v4();
        let event_sender = self.event_sender.clone();

        let handle = ProcessHandle {
            id: process_id,
            config: config.clone(),
            status: ProcessStatus::Pending,
            start_time: std::time::SystemTime::now(),
            event_sender: event_sender.clone(),
        };

        // Store the process handle
        {
            let mut processes = self.processes.write().await;
            processes.insert(process_id, handle);
        }

        // Send initial status event
        let _ = event_sender.send(Event::status(
            config.command.clone(),
            "started".to_string(),
        ));

        // Spawn the execution task
        let processes_clone = self.processes.clone();
        tokio::spawn(async move {
            let result = if config.use_pty {
                Self::execute_with_pty(&config, &event_sender).await
            } else {
                Self::execute_without_pty(&config, &event_sender).await
            };

            // Update process status
            {
                let mut processes = processes_clone.write().await;
                if let Some(handle) = processes.get_mut(&process_id) {
                    handle.status = match result {
                        Ok(_) => ProcessStatus::Completed,
                        Err(e) => ProcessStatus::Failed(e.to_string()),
                    };
                }
            }

            // Send completion event
            let status = match result {
                Ok(_) => "completed",
                Err(e) => {
                    error!("Process failed: {}", e);
                    "failed"
                }
            };
            
            let _ = event_sender.send(Event::status(config.command, status.to_string()));
        });

        Ok(process_id)
    }

    async fn execute_without_pty(
        config: &ProcessConfig,
        event_sender: &mpsc::UnboundedSender<Event>,
    ) -> Result<(), Box<dyn std::error::Error>> {
        let mut cmd = Command::new(&config.command);
        cmd.args(&config.args);
        cmd.stdout(Stdio::piped());
        cmd.stderr(Stdio::piped());

        if let Some(dir) = &config.working_dir {
            cmd.current_dir(dir);
        }

        for (key, value) in &config.env {
            cmd.env(key, value);
        }

        let mut child = cmd.spawn()?;
        let stdout = child.stdout.take().ok_or("No stdout")?;
        let stderr = child.stderr.take().ok_or("No stderr")?;

        // Process stdout
        let stdout_sender = event_sender.clone();
        let stdout_task = tokio::spawn(async move {
            let mut reader = BufReader::new(stdout);
            let mut line = String::new();
            while reader.read_line(&mut line).await? > 0 {
                let _ = stdout_sender.send(Event::log(
                    config.command.clone(),
                    line.trim().to_string(),
                ));
                line.clear();
            }
            Ok::<(), Box<dyn std::error::Error>>(())
        });

        // Process stderr
        let stderr_sender = event_sender.clone();
        let stderr_task = tokio::spawn(async move {
            let mut reader = BufReader::new(stderr);
            let mut line = String::new();
            while reader.read_line(&mut line).await? > 0 {
                let _ = stderr_sender.send(Event::error(
                    config.command.clone(),
                    line.trim().to_string(),
                ));
                line.clear();
            }
            Ok::<(), Box<dyn std::error::Error>>(())
        });

        // Wait for completion
        let status = child.status().await?;
        
        // Wait for output processing to complete
        let (stdout_result, stderr_result) = tokio::join!(stdout_task, stderr_task);
        stdout_result??;
        stderr_result??;

        if status.success() {
            Ok(())
        } else {
            Err(format!("Process exited with status: {}", status).into())
        }
    }

    async fn execute_with_pty(
        config: &ProcessConfig,
        event_sender: &mpsc::UnboundedSender<Event>,
    ) -> Result<(), Box<dyn std::error::Error>> {
        let pair = self.pty_system.openpty(PtySize {
            rows: 24,
            cols: 80,
            pixel_width: 0,
            pixel_height: 0,
        })?;

        let mut cmd = CommandBuilder::new(&config.command);
        cmd.args(&config.args);

        if let Some(dir) = &config.working_dir {
            cmd.current_dir(dir);
        }

        for (key, value) in &config.env {
            cmd.env(key, value);
        }

        let mut child = pair.slave.spawn_command(cmd)?;
        let mut reader = pair.master.try_clone_reader()?;

        let event_sender = event_sender.clone();
        let command = config.command.clone();

        // Read PTY output
        tokio::spawn(async move {
            let mut buffer = [0u8; 1024];
            loop {
                match reader.read(&mut buffer).await {
                    Ok(0) => break, // EOF
                    Ok(n) => {
                        let output = String::from_utf8_lossy(&buffer[..n]);
                        let _ = event_sender.send(Event::log(command.clone(), output.to_string()));
                    }
                    Err(e) => {
                        error!("PTY read error: {}", e);
                        break;
                    }
                }
            }
        });

        // Wait for process completion
        let status = child.wait()?;
        drop(pair.master);

        if status.success() {
            Ok(())
        } else {
            Err(format!("Process exited with status: {}", status).into())
        }
    }

    pub async fn cancel(&self, process_id: Uuid) -> Result<(), Box<dyn std::error::Error>> {
        let mut processes = self.processes.write().await;
        if let Some(handle) = processes.get_mut(&process_id) {
            handle.status = ProcessStatus::Cancelled;
            let _ = handle.event_sender.send(Event::status(
                handle.config.command.clone(),
                "cancelled".to_string(),
            ));
        }
        Ok(())
    }

    pub async fn get_status(&self, process_id: Uuid) -> Option<ProcessStatus> {
        let processes = self.processes.read().await;
        processes.get(&process_id).map(|h| h.status.clone())
    }

    pub async fn list_processes(&self) -> Vec<(Uuid, ProcessStatus, String)> {
        let processes = self.processes.read().await;
        processes
            .iter()
            .map(|(id, handle)| (*id, handle.status.clone(), handle.config.command.clone()))
            .collect()
    }
}
