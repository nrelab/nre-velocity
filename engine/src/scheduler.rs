use crate::event::Event;
use crate::runner::{ProcessConfig, Runner};
use std::collections::HashMap;
use std::sync::Arc;
use tokio::sync::{mpsc, RwLock};
use tracing::{debug, info, warn};
use uuid::Uuid;

#[derive(Debug, Clone)]
pub struct Job {
    pub id: Uuid,
    pub config: ProcessConfig,
    pub priority: JobPriority,
    pub dependencies: Vec<Uuid>,
    pub retry_count: u32,
    pub max_retries: u32,
}

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub enum JobPriority {
    Low = 0,
    Medium = 1,
    High = 2,
    Critical = 3,
}

#[derive(Debug, Clone)]
pub struct SchedulerConfig {
    pub max_concurrent_jobs: usize,
    pub default_max_retries: u32,
}

impl Default for SchedulerConfig {
    fn default() -> Self {
        Self {
            max_concurrent_jobs: 4,
            default_max_retries: 3,
        }
    }
}

pub struct Scheduler {
    config: SchedulerConfig,
    runner: Arc<Runner>,
    pending_jobs: Arc<RwLock<Vec<Job>>>,
    running_jobs: Arc<RwLock<HashMap<Uuid, Job>>>,
    completed_jobs: Arc<RwLock<HashMap<Uuid, Job>>>,
    failed_jobs: Arc<RwLock<HashMap<Uuid, Job>>>,
    job_dependencies: Arc<RwLock<HashMap<Uuid, Vec<Uuid>>>>,
    event_sender: mpsc::UnboundedSender<Event>,
    job_receiver: Arc<RwLock<mpsc::UnboundedReceiver<Job>>>,
}

impl Scheduler {
    pub fn new(
        config: SchedulerConfig,
        runner: Arc<Runner>,
        event_sender: mpsc::UnboundedSender<Event>,
    ) -> Self {
        let (job_sender, job_receiver) = mpsc::unbounded_channel();
        
        Self {
            config,
            runner,
            pending_jobs: Arc::new(RwLock::new(Vec::new())),
            running_jobs: Arc::new(RwLock::new(HashMap::new())),
            completed_jobs: Arc::new(RwLock::new(HashMap::new())),
            failed_jobs: Arc::new(RwLock::new(HashMap::new())),
            job_dependencies: Arc::new(RwLock::new(HashMap::new())),
            event_sender,
            job_receiver: Arc::new(RwLock::new(job_receiver)),
        }
    }

    pub async fn start(&self) -> Result<(), Box<dyn std::error::Error>> {
        info!("Starting job scheduler with max_concurrent_jobs: {}", self.config.max_concurrent_jobs);
        
        let scheduler = self.clone();
        tokio::spawn(async move {
            scheduler.run_scheduler_loop().await;
        });

        Ok(())
    }

    pub async fn submit_job(&self, config: ProcessConfig, priority: JobPriority) -> Result<Uuid, Box<dyn std::error::Error>> {
        let job = Job {
            id: Uuid::new_v4(),
            config,
            priority,
            dependencies: Vec::new(),
            retry_count: 0,
            max_retries: self.config.default_max_retries,
        };

        {
            let mut pending = self.pending_jobs.write().await;
            pending.push(job.clone());
        }

        info!("Submitted job {} with priority {:?}", job.id, job.priority);
        let _ = self.event_sender.send(Event::log(
            "scheduler".to_string(),
            format!("Job {} submitted", job.id),
        ));

        Ok(job.id)
    }

    pub async fn submit_job_with_dependencies(
        &self,
        config: ProcessConfig,
        priority: JobPriority,
        dependencies: Vec<Uuid>,
    ) -> Result<Uuid, Box<dyn std::error::Error>> {
        let job = Job {
            id: Uuid::new_v4(),
            config,
            priority,
            dependencies: dependencies.clone(),
            retry_count: 0,
            max_retries: self.config.default_max_retries,
        };

        {
            let mut pending = self.pending_jobs.write().await;
            pending.push(job.clone());
            
            let mut deps = self.job_dependencies.write().await;
            deps.insert(job.id, dependencies);
        }

        info!("Submitted job {} with {} dependencies", job.id, job.dependencies.len());
        Ok(job.id)
    }

    async fn run_scheduler_loop(&self) {
        loop {
            if let Err(e) = self.process_pending_jobs().await {
                warn!("Error processing pending jobs: {}", e);
            }
            tokio::time::sleep(tokio::time::Duration::from_millis(100)).await;
        }
    }

    async fn process_pending_jobs(&self) -> Result<(), Box<dyn std::error::Error>> {
        let running_count = {
            let running = self.running_jobs.read().await;
            running.len()
        };

        if running_count >= self.config.max_concurrent_jobs {
            return Ok(());
        }

        let available_slots = self.config.max_concurrent_jobs - running_count;
        debug!("Available job slots: {}", available_slots);

        let mut jobs_to_run = Vec::new();
        
        {
            let mut pending = self.pending_jobs.write().await;
            let completed = self.completed_jobs.read().await;
            let failed = self.failed_jobs.read().await;
            let deps = self.job_dependencies.read().await;

            // Sort by priority (highest first)
            pending.sort_by(|a, b| b.priority.cmp(&a.priority));

            pending.retain(|job| {
                // Check if dependencies are satisfied
                let deps_satisfied = job.dependencies.iter().all(|dep_id| {
                    completed.contains_key(dep_id)
                });

                if deps_satisfied && jobs_to_run.len() < available_slots {
                    jobs_to_run.push(job.clone());
                    false // Remove from pending
                } else {
                    true // Keep in pending
                }
            });
        }

        // Execute the jobs
        for job in jobs_to_run {
            self.execute_job(job).await?;
        }

        Ok(())
    }

    async fn execute_job(&self, job: Job) -> Result<(), Box<dyn std::error::Error>> {
        info!("Executing job {} ({})", job.id, job.config.command);

        {
            let mut running = self.running_jobs.write().await;
            running.insert(job.id, job.clone());
        }

        let runner = Arc::clone(&self.runner);
        let scheduler = self.clone();
        let job_id = job.id;

        tokio::spawn(async move {
            let result = runner.execute(job.config.clone()).await;

            match result {
                Ok(process_id) => {
                    info!("Job {} started with process {}", job_id, process_id);
                    
                    // Monitor the process
                    let runner_clone = Arc::clone(&runner);
                    let scheduler_clone = scheduler.clone();
                    tokio::spawn(async move {
                        loop {
                            match runner_clone.get_status(process_id).await {
                                Some(crate::runner::ProcessStatus::Completed) => {
                                    scheduler_clone.mark_job_completed(job_id).await;
                                    break;
                                }
                                Some(crate::runner::ProcessStatus::Failed(error)) => {
                                    scheduler_clone.mark_job_failed(job_id, error).await;
                                    break;
                                }
                                Some(crate::runner::ProcessStatus::Cancelled) => {
                                    scheduler_clone.mark_job_cancelled(job_id).await;
                                    break;
                                }
                                _ => {
                                    // Still running, continue monitoring
                                    tokio::time::sleep(tokio::time::Duration::from_millis(500)).await;
                                }
                            }
                        }
                    });
                }
                Err(e) => {
                    warn!("Failed to start job {}: {}", job_id, e);
                    scheduler.mark_job_failed(job_id, e.to_string()).await;
                }
            }
        });

        Ok(())
    }

    async fn mark_job_completed(&self, job_id: Uuid) {
        let mut running = self.running_jobs.write().await;
        let mut completed = self.completed_jobs.write().await;
        
        if let Some(job) = running.remove(&job_id) {
            completed.insert(job_id, job);
            info!("Job {} completed successfully", job_id);
            
            let _ = self.event_sender.send(Event::log(
                "scheduler".to_string(),
                format!("Job {} completed", job_id),
            ));
        }
    }

    async fn mark_job_failed(&self, job_id: Uuid, error: String) {
        let mut running = self.running_jobs.write().await;
        let mut failed = self.failed_jobs.write().await;
        
        if let Some(mut job) = running.remove(&job_id) {
            job.retry_count += 1;
            
            if job.retry_count <= job.max_retries {
                // Retry the job
                warn!("Retrying job {} (attempt {}/{})", job_id, job.retry_count, job.max_retries);
                let mut pending = self.pending_jobs.write().await;
                pending.push(job);
            } else {
                // Mark as failed permanently
                failed.insert(job_id, job);
                warn!("Job {} failed permanently: {}", job_id, error);
                
                let _ = self.event_sender.send(Event::error(
                    "scheduler".to_string(),
                    format!("Job {} failed: {}", job_id, error),
                ));
            }
        }
    }

    async fn mark_job_cancelled(&self, job_id: Uuid) {
        let mut running = self.running_jobs.write().await;
        
        if let Some(job) = running.remove(&job_id) {
            info!("Job {} was cancelled", job_id);
            
            let _ = self.event_sender.send(Event::log(
                "scheduler".to_string(),
                format!("Job {} cancelled", job_id),
            ));
        }
    }

    pub async fn get_job_status(&self, job_id: Uuid) -> Option<JobStatus> {
        let running = self.running_jobs.read().await;
        let completed = self.completed_jobs.read().await;
        let failed = self.failed_jobs.read().await;

        if running.contains_key(&job_id) {
            Some(JobStatus::Running)
        } else if completed.contains_key(&job_id) {
            Some(JobStatus::Completed)
        } else if failed.contains_key(&job_id) {
            Some(JobStatus::Failed)
        } else {
            // Check if it's in pending
            let pending = self.pending_jobs.read().await;
            if pending.iter().any(|job| job.id == job_id) {
                Some(JobStatus::Pending)
            } else {
                None
            }
        }
    }

    pub async fn get_queue_info(&self) -> QueueInfo {
        let pending = self.pending_jobs.read().await;
        let running = self.running_jobs.read().await;
        let completed = self.completed_jobs.read().await;
        let failed = self.failed_jobs.read().await;

        QueueInfo {
            pending_count: pending.len(),
            running_count: running.len(),
            completed_count: completed.len(),
            failed_count: failed.len(),
            max_concurrent: self.config.max_concurrent_jobs,
        }
    }
}

#[derive(Debug, Clone)]
pub enum JobStatus {
    Pending,
    Running,
    Completed,
    Failed,
}

#[derive(Debug, Clone)]
pub struct QueueInfo {
    pub pending_count: usize,
    pub running_count: usize,
    pub completed_count: usize,
    pub failed_count: usize,
    pub max_concurrent: usize,
}

impl Clone for Scheduler {
    fn clone(&self) -> Self {
        Self {
            config: self.config.clone(),
            runner: Arc::clone(&self.runner),
            pending_jobs: Arc::clone(&self.pending_jobs),
            running_jobs: Arc::clone(&self.running_jobs),
            completed_jobs: Arc::clone(&self.completed_jobs),
            failed_jobs: Arc::clone(&self.failed_jobs),
            job_dependencies: Arc::clone(&self.job_dependencies),
            event_sender: self.event_sender.clone(),
            job_receiver: Arc::clone(&self.job_receiver),
        }
    }
}
