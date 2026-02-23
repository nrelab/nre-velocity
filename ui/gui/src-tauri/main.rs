#![cfg_attr(
    all(not(debug_assertions), target_os = "windows"),
    windows_subsystem = "windows"
)]

use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::sync::mpsc;
use std::thread;
use tauri::{Manager, State};
use tokio::sync::Mutex;

use engine::event::Event;
use engine::runner::{ProcessConfig, Runner};
use engine::scheduler::{Scheduler, SchedulerConfig, JobPriority};

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct CommandRequest {
    pub command: String,
    pub args: Vec<String>,
    pub working_dir: Option<String>,
    pub env: HashMap<String, String>,
    pub use_pty: bool,
    pub priority: String,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct JobStatus {
    pub id: String,
    pub command: String,
    pub status: String,
    pub progress: Option<f64>,
    pub start_time: String,
    pub output: Vec<String>,
}

pub struct AppState {
    pub runner: Mutex<Runner>,
    pub scheduler: Mutex<Scheduler>,
    pub job_status: Mutex<HashMap<String, JobStatus>>,
    pub event_sender: mpsc::Sender<Event>,
}

#[tauri::command]
async fn execute_command(
    request: CommandRequest,
    state: State<'_, AppState>,
) -> Result<String, String> {
    let process_config = ProcessConfig {
        command: request.command.clone(),
        args: request.args,
        working_dir: request.working_dir,
        env: request.env,
        use_pty: request.use_pty,
    };

    let priority = match request.priority.as_str() {
        "low" => JobPriority::Low,
        "medium" => JobPriority::Medium,
        "high" => JobPriority::High,
        "critical" => JobPriority::Critical,
        _ => JobPriority::Medium,
    };

    let scheduler = state.scheduler.lock().await;
    let job_id = scheduler
        .submit_job(process_config, priority)
        .await
        .map_err(|e| e.to_string())?;

    // Initialize job status
    let mut job_status = state.job_status.lock().await;
    job_status.insert(
        job_id.to_string(),
        JobStatus {
            id: job_id.to_string(),
            command: request.command,
            status: "pending".to_string(),
            progress: None,
            start_time: chrono::Utc::now().to_rfc3339(),
            output: Vec::new(),
        },
    );

    Ok(job_id.to_string())
}

#[tauri::command]
async fn cancel_job(
    job_id: String,
    state: State<'_, AppState>,
) -> Result<(), String> {
    let uuid = uuid::Uuid::parse_str(&job_id)
        .map_err(|e| format!("Invalid job ID: {}", e))?;

    let runner = state.runner.lock().await;
    runner.cancel(uuid).await.map_err(|e| e.to_string())?;

    // Update job status
    let mut job_status = state.job_status.lock().await;
    if let Some(status) = job_status.get_mut(&job_id) {
        status.status = "cancelled".to_string();
    }

    Ok(())
}

#[tauri::command]
async fn get_job_status(
    job_id: String,
    state: State<'_, AppState>,
) -> Result<JobStatus, String> {
    let job_status = state.job_status.lock().await;
    job_status
        .get(&job_id)
        .cloned()
        .ok_or_else(|| "Job not found".to_string())
}

#[tauri::command]
async fn list_jobs(state: State<'_, AppState>) -> Result<Vec<JobStatus>, String> {
    let job_status = state.job_status.lock().await;
    Ok(job_status.values().cloned().collect())
}

#[tauri::command]
async fn get_system_info() -> Result<HashMap<String, String>, String> {
    let mut info = HashMap::new();
    
    // Get basic system info
    info.insert("os".to_string(), std::env::consts::OS.to_string());
    info.insert("arch".to_string(), std::env::consts::ARCH.to_string());
    info.insert("version".to_string(), "0.1.0".to_string());
    
    // Get CPU info (simplified)
    info.insert("cpu_cores".to_string(), num_cpus::get().to_string());
    
    // Get memory info (simplified)
    if let Ok(memory) = sys_info::mem_info() {
        info.insert("total_memory".to_string(), memory.total.to_string());
        info.insert("free_memory".to_string(), memory.free.to_string());
    }

    Ok(info)
}

#[tauri::command]
async fn get_command_suggestions(query: String) -> Result<Vec<String>, String> {
    // Simple suggestion logic - in real implementation, this would be more sophisticated
    let common_commands = vec![
        "git status".to_string(),
        "git add .".to_string(),
        "git commit -m \"\"".to_string(),
        "git push origin main".to_string(),
        "docker build -t .".to_string(),
        "docker run -it".to_string(),
        "docker ps".to_string(),
        "cargo build".to_string(),
        "cargo run".to_string(),
        "cargo test".to_string(),
        "nmap -sS".to_string(),
        "ls -la".to_string(),
        "ps aux".to_string(),
        "curl -I https://example.com".to_string(),
    ];

    let suggestions = common_commands
        .into_iter()
        .filter(|cmd| cmd.contains(&query))
        .collect();

    Ok(suggestions)
}

fn spawn_event_processor(
    event_receiver: mpsc::Receiver<Event>,
    app_handle: tauri::AppHandle,
    job_status: tauri::State<Mutex<HashMap<String, JobStatus>>>,
) {
    thread::spawn(move || {
        while let Ok(event) = event_receiver.recv() {
            // Process events and update job status
            let job_id = event.source.clone();
            
            // Update job status based on event type
            match event.event_type {
                engine::event::EventType::Log => {
                    if let Ok(message) = serde_json::from_value::<serde_json::Value>(event.payload) {
                        if let Some(text) = message.get("message").and_then(|v| v.as_str()) {
                            if let Ok(mut status_map) = job_status.lock() {
                                if let Some(status) = status_map.get_mut(&job_id) {
                                    status.output.push(text.to_string());
                                    
                                    // Limit output size
                                    if status.output.len() > 1000 {
                                        status.output.remove(0);
                                    }
                                }
                            }
                        }
                    }
                }
                engine::event::EventType::Progress => {
                    if let Ok(progress_data) = serde_json::from_value::<serde_json::Value>(event.payload) {
                        if let (Some(current), Some(total)) = (
                            progress_data.get("current").and_then(|v| v.as_u64()),
                            progress_data.get("total").and_then(|v| v.as_u64()),
                        ) {
                            let progress = current as f64 / total as f64 * 100.0;
                            if let Ok(mut status_map) = job_status.lock() {
                                if let Some(status) = status_map.get_mut(&job_id) {
                                    status.progress = Some(progress);
                                }
                            }
                        }
                    }
                }
                engine::event::EventType::Status => {
                    if let Ok(status_data) = serde_json::from_value::<serde_json::Value>(event.payload) {
                        if let Some(status_text) = status_data.get("status").and_then(|v| v.as_str()) {
                            if let Ok(mut status_map) = job_status.lock() {
                                if let Some(status) = status_map.get_mut(&job_id) {
                                    status.status = status_text.to_string();
                                }
                            }
                        }
                    }
                }
                _ => {}
            }

            // Emit event to frontend
            let _ = app_handle.emit_all("cli-event", &event);
        }
    });
}

fn main() {
    // Initialize logging
    tracing_subscriber::fmt::init();

    // Create event channel
    let (event_sender, event_receiver) = mpsc::channel();

    // Create core components
    let runner = Runner::new(event_sender.clone());
    let scheduler = Scheduler::new(
        SchedulerConfig::default(),
        std::sync::Arc::new(runner.clone()),
        event_sender.clone(),
    );

    tauri::Builder::default()
        .manage(AppState {
            runner: Mutex::new(runner),
            scheduler: Mutex::new(scheduler),
            job_status: Mutex::new(HashMap::new()),
            event_sender,
        })
        .invoke_handler(tauri::generate_handler![
            execute_command,
            cancel_job,
            get_job_status,
            list_jobs,
            get_system_info,
            get_command_suggestions
        ])
        .setup(|app| {
            // Start event processor
            let app_handle = app.handle().clone();
            let job_status = app.state::<Mutex<HashMap<String, JobStatus>>>();
            spawn_event_processor(event_receiver, app_handle, job_status);

            // Start scheduler
            let state = app.state::<AppState>();
            tauri::async_runtime::spawn(async move {
                let scheduler = state.scheduler.lock().await;
                if let Err(e) = scheduler.start().await {
                    eprintln!("Failed to start scheduler: {}", e);
                }
            });

            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
