//! NRE Velocity CLI - Primary Command Entry Point
//! 
//! The main CLI interface for NRE Velocity.
//! Provides unified access to all NRE Velocity functionality.

use clap::{Parser, Subcommand};
use nre_velocity::{App, CommandConfig};
use tracing::{error, info, warn};
use tracing_subscriber;

#[derive(Parser)]
#[command(name = "nre")]
#[command(about = "NRE Velocity - High-speed execution layer for any CLI")]
#[command(version = env!("CARGO_PKG_VERSION"))]
#[command(author = "NRE LAB")]
struct Cli {
    #[command(subcommand)]
    command: Commands,
    
    #[arg(short, long)]
    verbose: bool,
    
    #[arg(short, long)]
    quiet: bool,
}

#[derive(Subcommand)]
enum Commands {
    /// Execute a command with NRE Velocity
    Run {
        /// Command to execute
        command: String,
        
        /// Command arguments
        #[arg(trailing_var_arg = true)]
        args: Vec<String>,
        
        /// Use specific adapter
        #[arg(short, long)]
        adapter: Option<String>,
        
        /// Run in background
        #[arg(short, long)]
        background: bool,
        
        /// Job priority
        #[arg(short, long, default_value = "normal")]
        priority: String,
        
        /// Working directory
        #[arg(short, long)]
        workdir: Option<String>,
        
        /// Environment variables (KEY=VALUE)
        #[arg(short, long)]
        env: Vec<String>,
    },
    
    /// List and manage jobs
    Jobs {
        #[command(subcommand)]
        action: JobAction,
    },
    
    /// Cache management
    Cache {
        #[command(subcommand)]
        action: CacheAction,
    },
    
    /// AI-powered assistance
    Ai {
        #[command(subcommand)]
        action: AiAction,
    },
    
    /// Session management
    Session {
        #[command(subcommand)]
        action: SessionAction,
    },
    
    /// Plugin management
    Plugin {
        #[command(subcommand)]
        action: PluginAction,
    },
    
    /// Configuration management
    Config {
        #[command(subcommand)]
        action: ConfigAction,
    },
    
    /// Performance metrics
    Metrics {
        #[command(subcommand)]
        action: MetricsAction,
    },
    
    /// Launch TUI interface
    Tui,
    
    /// Launch GUI interface
    Gui,
    
    /// Show version information
    Version,
    
    /// Show help
    Help,
}

#[derive(Subcommand)]
enum JobAction {
    /// List all jobs
    List,
    
    /// Show job details
    Show {
        /// Job ID
        job_id: String,
    },
    
    /// Cancel a running job
    Cancel {
        /// Job ID
        job_id: String,
    },
    
    /// Show job logs
    Logs {
        /// Job ID
        job_id: String,
        
        /// Number of lines to show
        #[arg(short, long, default_value = "100")]
        lines: usize,
        
        /// Follow log output
        #[arg(short, long)]
        follow: bool,
    },
    
    /// Retry a failed job
    Retry {
        /// Job ID
        job_id: String,
    },
}

#[derive(Subcommand)]
enum CacheAction {
    /// Show cache statistics
    Stats,
    
    /// Clear cache
    Clear {
        /// Cache type to clear (all|memory|disk)
        #[arg(default_value = "all")]
        cache_type: String,
    },
    
    /// List cached entries
    List {
        /// Filter by pattern
        #[arg(short, long)]
        pattern: Option<String>,
    },
}

#[derive(Subcommand)]
enum AiAction {
    /// Get command suggestions
    Suggest {
        /// Partial command or context
        context: String,
        
        /// Number of suggestions
        #[arg(short, long, default_value = "5")]
        count: usize,
    },
    
    /// Summarize text or output
    Summarize {
        /// Text to summarize
        text: String,
        
        /// Maximum summary length
        #[arg(short, long, default_value = "200")]
        max_length: usize,
    },
    
    /// Diagnose errors
    Diagnose {
        /// Error message
        error: String,
        
        /// Command that caused the error
        #[arg(short, long)]
        command: Option<String>,
    },
    
    /// Explain a command
    Explain {
        /// Command to explain
        command: String,
    },
}

#[derive(Subcommand)]
enum SessionAction {
    /// Save current session
    Save {
        /// Session name
        name: String,
    },
    
    /// Load a saved session
    Load {
        /// Session name
        name: String,
    },
    
    /// List saved sessions
    List,
    
    /// Delete a session
    Delete {
        /// Session name
        name: String,
    },
    
    /// Share session with team
    Share {
        /// Session ID
        session_id: String,
    },
}

#[derive(Subcommand)]
enum PluginAction {
    /// List installed plugins
    List,
    
    /// Install a plugin
    Install {
        /// Plugin name or URL
        plugin: String,
    },
    
    /// Uninstall a plugin
    Uninstall {
        /// Plugin name
        name: String,
    },
    
    /// Show plugin details
    Info {
        /// Plugin name
        name: String,
    },
    
    /// Search for plugins
    Search {
        /// Search term
        term: String,
    },
    
    /// Create a new plugin
    Create {
        /// Plugin name
        name: String,
        
        /// Plugin type
        #[arg(short, long, default_value = "adapter")]
        plugin_type: String,
    },
}

#[derive(Subcommand)]
enum ConfigAction {
    /// Show current configuration
    Show,
    
    /// Set a configuration value
    Set {
        /// Configuration key
        key: String,
        
        /// Configuration value
        value: String,
    },
    
    /// Get a configuration value
    Get {
        /// Configuration key
        key: String,
    },
    
    /// Reset configuration to defaults
    Reset {
        /// Configuration section to reset
        #[arg(short, long)]
        section: Option<String>,
    },
    
    /// Export configuration
    Export {
        /// Output file
        #[arg(short, long, default_value = "config.toml")]
        file: String,
    },
    
    /// Import configuration
    Import {
        /// Input file
        file: String,
    },
}

#[derive(Subcommand)]
enum MetricsAction {
    /// Show real-time metrics
    Realtime,
    
    /// Export metrics
    Export {
        /// Export format (json|prometheus|csv)
        #[arg(short, long, default_value = "json")]
        format: String,
        
        /// Output file
        #[arg(short, long)]
        output: Option<String>,
    },
    
    /// Show performance summary
    Summary,
    
    /// Profile a command
    Profile {
        /// Command to profile
        command: String,
        
        /// Output file
        #[arg(short, long)]
        output: Option<String>,
    },
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let cli = Cli::parse();
    
    // Initialize logging
    let log_level = if cli.verbose {
        tracing::Level::DEBUG
    } else if cli.quiet {
        tracing::Level::ERROR
    } else {
        tracing::Level::INFO
    };
    
    tracing_subscriber::fmt()
        .with_max_level(log_level)
        .init();
    
    // Initialize NRE Velocity app
    let mut app = App::new().await?;
    
    // Execute command
    match cli.command {
        Commands::Run { command, args, adapter, background, priority, workdir, env } => {
            info!("Executing command: {} {}", command, args.join(" "));
            
            let mut config = CommandConfig {
                job_id: uuid::Uuid::new_v4().to_string(),
                command,
                args,
                working_dir: workdir,
                env: parse_env_vars(env),
                use_pty: false,
                timeout_seconds: Some(300),
            };
            
            if let Some(adapter_name) = adapter {
                config = app.prepare_with_adapter(config, &adapter_name).await?;
            }
            
            let job_id = app.execute_command(config).await?;
            
            if background {
                println!("Job started in background: {}", job_id);
            } else {
                // Wait for completion and show output
                let result = app.wait_for_job(&job_id).await?;
                println!("{}", result.output);
                
                if !result.success {
                    std::process::exit(1);
                }
            }
        }
        
        Commands::Jobs { action } => {
            handle_jobs_action(&app, action).await?;
        }
        
        Commands::Cache { action } => {
            handle_cache_action(&app, action).await?;
        }
        
        Commands::Ai { action } => {
            handle_ai_action(&app, action).await?;
        }
        
        Commands::Session { action } => {
            handle_session_action(&app, action).await?;
        }
        
        Commands::Plugin { action } => {
            handle_plugin_action(&app, action).await?;
        }
        
        Commands::Config { action } => {
            handle_config_action(&app, action).await?;
        }
        
        Commands::Metrics { action } => {
            handle_metrics_action(&app, action).await?;
        }
        
        Commands::Tui => {
            info!("Launching NRE Velocity TUI");
            app.launch_tui().await?;
        }
        
        Commands::Gui => {
            info!("Launching NRE Velocity Desktop GUI");
            app.launch_gui().await?;
        }
        
        Commands::Version => {
            println!("NRE Velocity {}", env!("CARGO_PKG_VERSION"));
            println!("Built with Rust async execution engine");
        }
        
        Commands::Help => {
            println!("NRE Velocity - High-speed execution layer for any CLI");
            println!("\nUse 'nre --help' for detailed usage information.");
            println!("\nQuick start:");
            println!("  nre run 'git status'           # Execute command");
            println!("  nre jobs list                  # List jobs");
            println!("  nre ai suggest 'docker'        # Get AI suggestions");
            println!("  nre tui                        # Launch TUI");
            println!("  nre gui                        # Launch GUI");
        }
    }
    
    Ok(())
}

async fn handle_jobs_action(app: &App, action: JobAction) -> Result<(), Box<dyn std::error::Error>> {
    match action {
        JobAction::List => {
            let jobs = app.list_jobs().await?;
            if jobs.is_empty() {
                println!("No jobs found.");
            } else {
                println!("Jobs:");
                for job in jobs {
                    println!("  {} {} ({})", 
                        job.id, 
                        job.command, 
                        job.status
                    );
                }
            }
        }
        
        JobAction::Show { job_id } => {
            let job = app.get_job(&job_id).await?;
            println!("Job: {}", job.id);
            println!("Command: {}", job.command);
            println!("Status: {}", job.status);
            println!("Created: {:?}", job.created_at);
            if let Some(duration) = job.duration {
                println!("Duration: {:?}", duration);
            }
        }
        
        JobAction::Cancel { job_id } => {
            app.cancel_job(&job_id).await?;
            println!("Job {} cancelled.", job_id);
        }
        
        JobAction::Logs { job_id, lines, follow } => {
            let logs = app.get_job_logs(&job_id, lines, follow).await?;
            for log in logs {
                println!("{}", log);
            }
        }
        
        JobAction::Retry { job_id } => {
            let new_job_id = app.retry_job(&job_id).await?;
            println!("Job retried as: {}", new_job_id);
        }
    }
    Ok(())
}

async fn handle_cache_action(app: &App, action: CacheAction) -> Result<(), Box<dyn std::error::Error>> {
    match action {
        CacheAction::Stats => {
            let stats = app.get_cache_stats().await?;
            println!("Cache Statistics:");
            println!("  Entries: {}", stats.entries);
            println!("  Size: {} MB", stats.size_mb);
            println!("  Hit rate: {:.2}%", stats.hit_rate * 100.0);
        }
        
        CacheAction::Clear { cache_type } => {
            app.clear_cache(&cache_type).await?;
            println!("Cache cleared: {}", cache_type);
        }
        
        CacheAction::List { pattern } => {
            let entries = app.list_cache_entries(pattern.as_deref()).await?;
            for entry in entries {
                println!("  {} ({})", entry.key, entry.size);
            }
        }
    }
    Ok(())
}

async fn handle_ai_action(app: &App, action: AiAction) -> Result<(), Box<dyn std::error::Error>> {
    match action {
        AiAction::Suggest { context, count } => {
            let suggestions = app.get_ai_suggestions(&context, count).await?;
            println!("AI Suggestions:");
            for (i, suggestion) in suggestions.iter().enumerate() {
                println!("  {}. {} - {}", i + 1, suggestion.command, suggestion.description);
            }
        }
        
        AiAction::Summarize { text, max_length } => {
            let summary = app.summarize_text(&text, max_length).await?;
            println!("Summary: {}", summary);
        }
        
        AiAction::Diagnose { error, command } => {
            let diagnosis = app.diagnose_error(&error, command.as_deref()).await?;
            println!("Error Diagnosis:");
            println!("  Likely cause: {}", diagnosis.likely_cause);
            println!("  Suggested fixes:");
            for fix in diagnosis.suggested_fixes {
                println!("    - {}", fix);
            }
        }
        
        AiAction::Explain { command } => {
            let explanation = app.explain_command(&command).await?;
            println!("Explanation: {}", explanation);
        }
    }
    Ok(())
}

async fn handle_session_action(app: &App, action: SessionAction) -> Result<(), Box<dyn std::error::Error>> {
    match action {
        SessionAction::Save { name } => {
            app.save_session(&name).await?;
            println!("Session saved: {}", name);
        }
        
        SessionAction::Load { name } => {
            app.load_session(&name).await?;
            println!("Session loaded: {}", name);
        }
        
        SessionAction::List => {
            let sessions = app.list_sessions().await?;
            println!("Sessions:");
            for session in sessions {
                println!("  {} ({})", session.name, session.created_at);
            }
        }
        
        SessionAction::Delete { name } => {
            app.delete_session(&name).await?;
            println!("Session deleted: {}", name);
        }
        
        SessionAction::Share { session_id } => {
            let share_url = app.share_session(&session_id).await?;
            println!("Session shared: {}", share_url);
        }
    }
    Ok(())
}

async fn handle_plugin_action(app: &App, action: PluginAction) -> Result<(), Box<dyn std::error::Error>> {
    match action {
        PluginAction::List => {
            let plugins = app.list_plugins().await?;
            println!("Plugins:");
            for plugin in plugins {
                println!("  {} v{} - {}", plugin.name, plugin.version, plugin.description);
            }
        }
        
        PluginAction::Install { plugin } => {
            app.install_plugin(&plugin).await?;
            println!("Plugin installed: {}", plugin);
        }
        
        PluginAction::Uninstall { name } => {
            app.uninstall_plugin(&name).await?;
            println!("Plugin uninstalled: {}", name);
        }
        
        PluginAction::Info { name } => {
            let info = app.get_plugin_info(&name).await?;
            println!("Plugin: {}", info.name);
            println!("Version: {}", info.version);
            println!("Author: {}", info.author);
            println!("Description: {}", info.description);
        }
        
        PluginAction::Search { term } => {
            let results = app.search_plugins(&term).await?;
            println!("Search results for '{}':", term);
            for result in results {
                println!("  {} - {}", result.name, result.description);
            }
        }
        
        PluginAction::Create { name, plugin_type } => {
            app.create_plugin(&name, &plugin_type).await?;
            println!("Plugin created: {} (type: {})", name, plugin_type);
        }
    }
    Ok(())
}

async fn handle_config_action(app: &App, action: ConfigAction) -> Result<(), Box<dyn std::error::Error>> {
    match action {
        ConfigAction::Show => {
            let config = app.get_config().await?;
            println!("{}", toml::to_string_pretty(&config)?);
        }
        
        ConfigAction::Set { key, value } => {
            app.set_config(&key, &value).await?;
            println!("Configuration set: {} = {}", key, value);
        }
        
        ConfigAction::Get { key } => {
            let value = app.get_config_value(&key).await?;
            println!("{} = {}", key, value);
        }
        
        ConfigAction::Reset { section } => {
            app.reset_config(section.as_deref()).await?;
            if let Some(sec) = section {
                println!("Configuration section reset: {}", sec);
            } else {
                println!("Configuration reset to defaults.");
            }
        }
        
        ConfigAction::Export { file } => {
            app.export_config(&file).await?;
            println!("Configuration exported: {}", file);
        }
        
        ConfigAction::Import { file } => {
            app.import_config(&file).await?;
            println!("Configuration imported: {}", file);
        }
    }
    Ok(())
}

async fn handle_metrics_action(app: &App, action: MetricsAction) -> Result<(), Box<dyn std::error::Error>> {
    match action {
        MetricsAction::Realtime => {
            app.show_realtime_metrics().await?;
        }
        
        MetricsAction::Export { format, output } => {
            app.export_metrics(&format, output.as_deref()).await?;
            if let Some(out) = output {
                println!("Metrics exported: {} ({})", out, format);
            } else {
                println!("Metrics exported ({})", format);
            }
        }
        
        MetricsAction::Summary => {
            let summary = app.get_metrics_summary().await?;
            println!("Performance Summary:");
            println!("  Total jobs: {}", summary.total_jobs);
            println!("  Success rate: {:.2}%", summary.success_rate * 100.0);
            println!("  Average duration: {:?}", summary.avg_duration);
            println!("  Peak memory: {} MB", summary.peak_memory_mb);
        }
        
        MetricsAction::Profile { command, output } => {
            let profile = app.profile_command(&command).await?;
            if let Some(out) = output {
                std::fs::write(out, serde_json::to_string_pretty(&profile)?)?;
                println!("Profile saved: {}", out);
            } else {
                println!("{}", serde_json::to_string_pretty(&profile)?);
            }
        }
    }
    Ok(())
}

fn parse_env_vars(env_vars: Vec<String>) -> std::collections::HashMap<String, String> {
    let mut env = std::collections::HashMap::new();
    
    for var in env_vars {
        if let Some((key, value)) = var.split_once('=') {
            env.insert(key.to_string(), value.to_string());
        } else {
            warn!("Invalid environment variable format: {}", var);
        }
    }
    
    env
}
