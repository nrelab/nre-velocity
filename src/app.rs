use crate::config::Config;
use crate::core::{EventBus, StateManager, Cache};
use crate::engine::{Runner, Scheduler, ParserRegistry};
use crate::adapters::AdapterRegistry;
use engine::event::Event;
use engine::scheduler::{SchedulerConfig, JobPriority};
use engine::runner::ProcessConfig;
use std::sync::Arc;
use tokio::sync::mpsc;
use tracing::{error, info, warn};

pub struct App {
    config: Config,
    event_bus: EventBus,
    state_manager: StateManager,
    cache: Cache,
    runner: Arc<Runner>,
    scheduler: Arc<Scheduler>,
    parser_registry: ParserRegistry,
    adapter_registry: AdapterRegistry,
    event_sender: mpsc::UnboundedSender<Event>,
}

impl App {
    pub async fn new(config: Config) -> Result<Self, Box<dyn std::error::Error>> {
        // Ensure directories exist
        config.ensure_directories()?;

        // Initialize core components
        let event_bus = EventBus::new(core::event_bus::EventBusConfig::default());
        let state_manager = StateManager::new(core::state_manager::StateConfig::default());
        let cache = Cache::new(core::cache::CacheConfig::default());

        // Create event channel
        let (event_sender, event_receiver) = mpsc::unbounded_channel();

        // Initialize engine components
        let runner = Arc::new(Runner::new(event_sender.clone()));
        let scheduler = Arc::new(Scheduler::new(
            SchedulerConfig::from(&config.engine),
            Arc::clone(&runner),
            event_sender.clone(),
        ));

        // Initialize registries
        let parser_registry = ParserRegistry::new();
        let adapter_registry = AdapterRegistry::new();

        let mut app = Self {
            config,
            event_bus,
            state_manager,
            cache,
            runner,
            scheduler,
            parser_registry,
            adapter_registry,
            event_sender,
        };

        // Setup event handlers
        app.setup_event_handlers(event_receiver).await?;

        // Start background tasks
        app.start_background_tasks().await;

        info!("Application initialized successfully");

        Ok(app)
    }

    async fn setup_event_handlers(&mut self, mut event_receiver: mpsc::UnboundedReceiver<Event>) -> Result<(), Box<dyn std::error::Error>> {
        let event_bus = self.event_bus.clone();
        let state_manager = self.state_manager.clone();
        let cache = self.cache.clone();

        // Process events from the engine
        tokio::spawn(async move {
            while let Some(event) = event_receiver.recv().await {
                // Publish to event bus
                if let Err(e) = event_bus.publish(event.clone()).await {
                    warn!("Failed to publish event to bus: {}", e);
                }

                // Update state based on event type
                match event.event_type {
                    engine::event::EventType::Log => {
                        if let Ok(message) = serde_json::from_value::<serde_json::Value>(event.payload) {
                            let _ = state_manager.set(
                                format!("log:{}", event.id),
                                message,
                                event.source,
                            ).await;
                        }
                    }
                    engine::event::EventType::Progress => {
                        let _ = state_manager.set(
                            format!("progress:{}", event.source),
                            event.payload,
                            event.source,
                        ).await;
                    }
                    engine::event::EventType::Status => {
                        let _ = state_manager.set(
                            format!("status:{}", event.source),
                            event.payload,
                            event.source,
                        ).await;
                    }
                    engine::event::EventType::Result => {
                        let _ = state_manager.set(
                            format!("result:{}", event.source),
                            event.payload,
                            event.source,
                        ).await;
                        
                        // Cache successful results
                        let _ = cache.set(
                            format!("result:{}", event.source),
                            event.payload,
                        ).await;
                    }
                    _ => {}
                }
            }
        });

        // Setup event bus handlers
        self.setup_event_bus_handlers().await;

        Ok(())
    }

    async fn setup_event_bus_handlers(&self) {
        let event_bus = self.event_bus.clone();
        let state_manager = self.state_manager.clone();

        // Handle system events
        event_bus.add_handler(
            "system".to_string(),
            move |event| {
                let state_manager = state_manager.clone();
                tokio::spawn(async move {
                    match event.event_type {
                        engine::event::EventType::Status => {
                            let _ = state_manager.set(
                                "system:status".to_string(),
                                event.payload,
                                event.source,
                            ).await;
                        }
                        engine::event::EventType::Metric => {
                            let _ = state_manager.set(
                                format!("system:metric:{}", event.id),
                                event.payload,
                                event.source,
                            ).await;
                        }
                        _ => {}
                    }
                });
            },
            None,
        ).await;
    }

    async fn start_background_tasks(&self) {
        // Start scheduler
        let scheduler = Arc::clone(&self.scheduler);
        tokio::spawn(async move {
            if let Err(e) = scheduler.start().await {
                error!("Failed to start scheduler: {}", e);
            }
        });

        // Start cache cleanup task
        let cache = self.cache.clone();
        tokio::spawn(async move {
            cache.start_cleanup_task().await;
        });

        // Start event bus cleanup task
        let event_bus = self.event_bus.clone();
        tokio::spawn(async move {
            let mut interval = tokio::time::interval(std::time::Duration::from_secs(300)); // 5 minutes
            
            loop {
                interval.tick().await;
                event_bus.cleanup_inactive_subscribers(std::time::Duration::from_secs(3600)).await;
            }
        });

        // Start metrics collection
        self.start_metrics_collection().await;
    }

    async fn start_metrics_collection(&self) {
        let event_bus = self.event_bus.clone();
        let state_manager = self.state_manager.clone();
        
        tokio::spawn(async move {
            let mut interval = tokio::time::interval(std::time::Duration::from_secs(30)); // 30 seconds
            
            loop {
                interval.tick().await;
                
                // Collect event bus metrics
                let event_metrics = event_bus.get_metrics().await;
                let _ = state_manager.set(
                    "metrics:event_bus".to_string(),
                    serde_json::to_value(event_metrics).unwrap_or_default(),
                    "metrics_collector".to_string(),
                ).await;

                // Collect state manager metrics
                let state_metrics = state_manager.get_metrics().await;
                let _ = state_manager.set(
                    "metrics:state_manager".to_string(),
                    serde_json::to_value(state_metrics).unwrap_or_default(),
                    "metrics_collector".to_string(),
                ).await;

                // Collect cache metrics
                let cache_metrics = cache.get_metrics().await;
                let _ = state_manager.set(
                    "metrics:cache".to_string(),
                    serde_json::to_value(cache_metrics).unwrap_or_default(),
                    "metrics_collector".to_string(),
                ).await;
            }
        });
    }

    pub async fn run_command(
        &self,
        command: String,
        args: Vec<String>,
        working_dir: Option<String>,
        priority: JobPriority,
    ) -> Result<String, Box<dyn std::error::Error>> {
        // Detect appropriate adapter
        let adapter = self.adapter_registry.detect_adapter(&command)
            .ok_or("No suitable adapter found")?;

        // Validate and prepare command
        let config = ProcessConfig {
            command: command.clone(),
            args: args.clone(),
            working_dir,
            env: std::collections::HashMap::new(),
            use_pty: false,
        };

        let prepared_config = adapter.prepare_command(&config).await?;

        // Submit to scheduler
        let job_id = self.scheduler.submit_job(prepared_config, priority).await?;

        // Log command execution
        let _ = self.event_sender.send(Event::log(
            "app".to_string(),
            format!("Command submitted: {} {} (job: {})", command, args.join(" "), job_id),
        ));

        info!("Command submitted: {} (job: {})", command, job_id);

        Ok(job_id.to_string())
    }

    pub async fn cancel_job(&self, job_id: &str) -> Result<(), Box<dyn std::error::Error>> {
        let uuid = uuid::Uuid::parse_str(job_id)?;
        self.runner.cancel(uuid).await?;

        let _ = self.event_sender.send(Event::log(
            "app".to_string(),
            format!("Job cancelled: {}", job_id),
        ));

        info!("Job cancelled: {}", job_id);

        Ok(())
    }

    pub async fn get_job_status(&self, job_id: &str) -> Result<engine::scheduler::JobStatus, Box<dyn std::error::Error>> {
        let uuid = uuid::Uuid::parse_str(job_id)?;
        self.scheduler.get_job_status(uuid).await
            .ok_or_else(|| "Job not found".into())
    }

    pub async fn get_queue_info(&self) -> Result<engine::scheduler::QueueInfo, Box<dyn std::error::Error>> {
        Ok(self.scheduler.get_queue_info().await)
    }

    pub async fn get_command_suggestions(&self, query: &str) -> Result<Vec<String>, Box<dyn std::error::Error>> {
        // Check cache first
        let cache_key = format!("suggestions:{}", query);
        if let Some(cached) = self.cache.get(&cache_key).await {
            if let Ok(suggestions) = serde_json::from_value::<Vec<String>>(cached) {
                return Ok(suggestions);
            }
        }

        // Get suggestions from adapters
        let mut all_suggestions = Vec::new();
        
        for adapter in self.adapter_registry.list_adapters() {
            let adapter_suggestions = self.adapter_registry.get_adapter(adapter)
                .map(|a| a.get_suggested_commands())
                .unwrap_or_default();
            
            all_suggestions.extend(adapter_suggestions);
        }

        // Filter by query
        let filtered_suggestions: Vec<String> = all_suggestions
            .into_iter()
            .filter(|cmd| cmd.contains(query))
            .take(10) // Limit results
            .collect();

        // Cache results
        let _ = self.cache.set_with_ttl(
            cache_key,
            serde_json::to_value(&filtered_suggestions)?,
            Some(std::time::Duration::from_secs(300)), // 5 minutes
        ).await;

        Ok(filtered_suggestions)
    }

    pub async fn get_system_info(&self) -> Result<std::collections::HashMap<String, String>, Box<dyn std::error::Error>> {
        let mut info = std::collections::HashMap::new();
        
        // Basic system info
        info.insert("os".to_string(), std::env::consts::OS.to_string());
        info.insert("arch".to_string(), std::env::consts::ARCH.to_string());
        info.insert("version".to_string(), self.config.app.version.clone());
        
        // CPU info
        info.insert("cpu_cores".to_string(), num_cpus::get().to_string());
        
        // Memory info
        if let Ok(memory) = sys_info::mem_info() {
            info.insert("total_memory".to_string(), memory.total.to_string());
            info.insert("free_memory".to_string(), memory.free.to_string());
        }

        // Application metrics
        let queue_info = self.get_queue_info().await?;
        info.insert("active_jobs".to_string(), queue_info.running_count.to_string());
        info.insert("pending_jobs".to_string(), queue_info.pending_count.to_string());

        Ok(info)
    }

    pub async fn subscribe_events(&self) -> Result<core::event_bus::EventBusHandle, Box<dyn std::error::Error>> {
        self.event_bus.subscribe().await
    }

    pub async fn get_state(&self, key: &str) -> Option<serde_json::Value> {
        self.state_manager.get(key).await
    }

    pub async fn set_state(&self, key: String, value: serde_json::Value) -> Result<(), Box<dyn std::error::Error>> {
        self.state_manager.set(key, value, "user".to_string()).await
    }

    pub async fn get_metrics(&self) -> Result<AppMetrics, Box<dyn std::error::Error>> {
        Ok(AppMetrics {
            event_bus: self.event_bus.get_metrics().await,
            state_manager: self.state_manager.get_metrics().await,
            cache: self.cache.get_metrics().await,
            queue: self.get_queue_info().await?,
        })
    }

    pub async fn shutdown(&self) -> Result<(), Box<dyn std::error::Error>> {
        info!("Shutting down application");

        // Shutdown components
        self.event_bus.shutdown().await;
        self.state_manager.cleanup().await;

        info!("Application shutdown complete");

        Ok(())
    }
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct AppMetrics {
    pub event_bus: core::event_bus::EventBusMetrics,
    pub state_manager: core::state_manager::StateMetrics,
    pub cache: core::cache::CacheMetrics,
    pub queue: engine::scheduler::QueueInfo,
}

impl From<&crate::config::EngineConfig> for engine::scheduler::SchedulerConfig {
    fn from(config: &crate::config::EngineConfig) -> Self {
        Self {
            max_concurrent_jobs: config.max_concurrent_jobs,
            default_max_retries: config.max_retries,
        }
    }
}
