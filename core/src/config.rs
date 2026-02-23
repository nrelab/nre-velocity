use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::path::PathBuf;
use tokio::fs;
use tracing::{debug, error, info, warn};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Config {
    pub app: AppConfig,
    pub engine: EngineConfig,
    pub ui: UiConfig,
    pub adapters: AdapterConfig,
    pub performance: PerformanceConfig,
    pub logging: LoggingConfig,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AppConfig {
    pub name: String,
    pub version: String,
    pub data_dir: PathBuf,
    pub max_sessions: usize,
    pub auto_save: bool,
    pub session_timeout: u64, // in seconds
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EngineConfig {
    pub max_concurrent_jobs: usize,
    pub default_timeout: u64, // in milliseconds
    pub max_retries: u32,
    pub job_history_size: usize,
    pub enable_metrics: bool,
    pub process_pool_size: usize,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UiConfig {
    pub theme: String,
    pub font_size: u16,
    pub window_width: u16,
    pub window_height: u16,
    pub enable_animations: bool,
    pub max_output_lines: usize,
    pub auto_scroll: bool,
    pub show_timestamps: bool,
    pub word_wrap: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AdapterConfig {
    pub enabled_adapters: Vec<String>,
    pub custom_adapters: HashMap<String, CustomAdapterConfig>,
    pub default_timeout: u64,
    pub enable_caching: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CustomAdapterConfig {
    pub name: String,
    pub command: String,
    pub args: Vec<String>,
    pub working_dir: Option<String>,
    pub env: HashMap<String, String>,
    pub parser: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PerformanceConfig {
    pub enable_caching: bool,
    pub cache_size: usize,
    pub cache_ttl: u64, // in seconds
    pub enable_parallel_processing: bool,
    pub max_parallel_tasks: usize,
    pub memory_limit: u64, // in MB
    pub cpu_limit: u8, // percentage
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LoggingConfig {
    pub level: String,
    pub file_path: Option<PathBuf>,
    pub max_file_size: u64, // in bytes
    pub max_files: usize,
    pub enable_console: bool,
    pub enable_file: bool,
    pub format: String, // "json" or "text"
}

impl Default for Config {
    fn default() -> Self {
        Self {
            app: AppConfig::default(),
            engine: EngineConfig::default(),
            ui: UiConfig::default(),
            adapters: AdapterConfig::default(),
            performance: PerformanceConfig::default(),
            logging: LoggingConfig::default(),
        }
    }
}

impl Default for AppConfig {
    fn default() -> Self {
        Self {
            name: "CLI Accelerator".to_string(),
            version: "0.1.0".to_string(),
            data_dir: dirs::data_dir()
                .unwrap_or_else(|| PathBuf::from("."))
                .join("cli-accelerator"),
            max_sessions: 10,
            auto_save: true,
            session_timeout: 3600, // 1 hour
        }
    }
}

impl Default for EngineConfig {
    fn default() -> Self {
        Self {
            max_concurrent_jobs: 4,
            default_timeout: 30000, // 30 seconds
            max_retries: 3,
            job_history_size: 1000,
            enable_metrics: true,
            process_pool_size: 8,
        }
    }
}

impl Default for UiConfig {
    fn default() -> Self {
        Self {
            theme: "dark".to_string(),
            font_size: 14,
            window_width: 1200,
            window_height: 800,
            enable_animations: true,
            max_output_lines: 10000,
            auto_scroll: true,
            show_timestamps: true,
            word_wrap: true,
        }
    }
}

impl Default for AdapterConfig {
    fn default() -> Self {
        Self {
            enabled_adapters: vec![
                "git".to_string(),
                "docker".to_string(),
                "cargo".to_string(),
                "nmap".to_string(),
                "custom".to_string(),
            ],
            custom_adapters: HashMap::new(),
            default_timeout: 30000,
            enable_caching: true,
        }
    }
}

impl Default for PerformanceConfig {
    fn default() -> Self {
        Self {
            enable_caching: true,
            cache_size: 1000,
            cache_ttl: 3600, // 1 hour
            enable_parallel_processing: true,
            max_parallel_tasks: 8,
            memory_limit: 1024, // 1GB
            cpu_limit: 80,
        }
    }
}

impl Default for LoggingConfig {
    fn default() -> Self {
        Self {
            level: "info".to_string(),
            file_path: None,
            max_file_size: 10 * 1024 * 1024, // 10MB
            max_files: 5,
            enable_console: true,
            enable_file: false,
            format: "text".to_string(),
        }
    }
}

impl Config {
    pub async fn load() -> Result<Self, Box<dyn std::error::Error>> {
        let config_path = Self::get_config_path();
        
        if config_path.exists() {
            info!("Loading config from: {:?}", config_path);
            let content = fs::read_to_string(&config_path).await?;
            let config: Config = toml::from_str(&content)?;
            
            // Validate config
            config.validate()?;
            
            Ok(config)
        } else {
            warn!("Config file not found, using defaults");
            let config = Config::default();
            config.save().await?;
            Ok(config)
        }
    }

    pub async fn save(&self) -> Result<(), Box<dyn std::error::Error>> {
        let config_path = Self::get_config_path();
        
        // Create config directory if it doesn't exist
        if let Some(parent) = config_path.parent() {
            fs::create_dir_all(parent).await?;
        }

        let content = toml::to_string_pretty(self)?;
        fs::write(&config_path, content).await?;
        
        info!("Config saved to: {:?}", config_path);
        Ok(())
    }

    fn get_config_path() -> PathBuf {
        dirs::config_dir()
            .unwrap_or_else(|| PathBuf::from("."))
            .join("cli-accelerator")
            .join("config.toml")
    }

    fn validate(&self) -> Result<(), Box<dyn std::error::Error>> {
        // Validate app config
        if self.app.name.is_empty() {
            return Err("App name cannot be empty".into());
        }
        
        if self.app.max_sessions == 0 {
            return Err("Max sessions must be greater than 0".into());
        }

        // Validate engine config
        if self.engine.max_concurrent_jobs == 0 {
            return Err("Max concurrent jobs must be greater than 0".into());
        }
        
        if self.engine.default_timeout == 0 {
            return Err("Default timeout must be greater than 0".into());
        }

        // Validate UI config
        if self.ui.window_width == 0 || self.ui.window_height == 0 {
            return Err("Window dimensions must be greater than 0".into());
        }
        
        if self.ui.font_size == 0 {
            return Err("Font size must be greater than 0".into());
        }

        // Validate performance config
        if self.performance.cache_size == 0 {
            return Err("Cache size must be greater than 0".into());
        }
        
        if self.performance.memory_limit == 0 {
            return Err("Memory limit must be greater than 0".into());
        }
        
        if self.performance.cpu_limit == 0 || self.performance.cpu_limit > 100 {
            return Err("CPU limit must be between 1 and 100".into());
        }

        // Validate logging config
        let valid_levels = vec!["trace", "debug", "info", "warn", "error"];
        if !valid_levels.contains(&self.logging.level.as_str()) {
            return Err("Invalid log level".into());
        }
        
        let valid_formats = vec!["json", "text"];
        if !valid_formats.contains(&self.logging.format.as_str()) {
            return Err("Invalid log format".into());
        }

        Ok(())
    }

    pub async fn update_app_config<F>(&mut self, updater: F) -> Result<(), Box<dyn std::error::Error>>
    where
        F: FnOnce(&mut AppConfig),
    {
        updater(&mut self.app);
        self.validate()?;
        self.save().await?;
        Ok(())
    }

    pub async fn update_engine_config<F>(&mut self, updater: F) -> Result<(), Box<dyn std::error::Error>>
    where
        F: FnOnce(&mut EngineConfig),
    {
        updater(&mut self.engine);
        self.validate()?;
        self.save().await?;
        Ok(())
    }

    pub async fn update_ui_config<F>(&mut self, updater: F) -> Result<(), Box<dyn std::error::Error>>
    where
        F: FnOnce(&mut UiConfig),
    {
        updater(&mut self.ui);
        self.validate()?;
        self.save().await?;
        Ok(())
    }

    pub async fn update_adapter_config<F>(&mut self, updater: F) -> Result<(), Box<dyn std::error::Error>>
    where
        F: FnOnce(&mut AdapterConfig),
    {
        updater(&mut self.adapters);
        self.validate()?;
        self.save().await?;
        Ok(())
    }

    pub async fn update_performance_config<F>(&mut self, updater: F) -> Result<(), Box<dyn std::error::Error>>
    where
        F: FnOnce(&mut PerformanceConfig),
    {
        updater(&mut self.performance);
        self.validate()?;
        self.save().await?;
        Ok(())
    }

    pub async fn update_logging_config<F>(&mut self, updater: F) -> Result<(), Box<dyn std::error::Error>>
    where
        F: FnOnce(&mut LoggingConfig),
    {
        updater(&mut self.logging);
        self.validate()?;
        self.save().await?;
        Ok(())
    }

    pub fn get_data_dir(&self) -> &PathBuf {
        &self.app.data_dir
    }

    pub fn get_cache_dir(&self) -> PathBuf {
        self.app.data_dir.join("cache")
    }

    pub fn get_logs_dir(&self) -> PathBuf {
        self.app.data_dir.join("logs")
    }

    pub fn get_sessions_dir(&self) -> PathBuf {
        self.app.data_dir.join("sessions")
    }

    pub fn ensure_directories(&self) -> Result<(), Box<dyn std::error::Error>> {
        std::fs::create_dir_all(&self.app.data_dir)?;
        std::fs::create_dir_all(self.get_cache_dir())?;
        std::fs::create_dir_all(self.get_logs_dir())?;
        std::fs::create_dir_all(self.get_sessions_dir())?;
        
        debug!("Ensured all directories exist");
        Ok(())
    }

    pub async fn reset_to_defaults(&mut self) -> Result<(), Box<dyn std::error::Error>> {
        *self = Config::default();
        self.save().await?;
        info!("Config reset to defaults");
        Ok(())
    }

    pub fn export(&self) -> Result<String, Box<dyn std::error::Error>> {
        Ok(toml::to_string_pretty(self)?)
    }

    pub fn import(&mut self, config_str: &str) -> Result<(), Box<dyn std::error::Error>> {
        let imported: Config = toml::from_str(config_str)?;
        imported.validate()?;
        *self = imported;
        Ok(())
    }

    pub fn merge(&mut self, other: Config) -> Result<(), Box<dyn std::error::Error>> {
        // Simple merge strategy - other takes precedence
        self.app = other.app;
        self.engine = other.engine;
        self.ui = other.ui;
        self.adapters = other.adapters;
        self.performance = other.performance;
        self.logging = other.logging;
        
        self.validate()?;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::TempDir;

    #[tokio::test]
    async fn test_config_default() {
        let config = Config::default();
        
        assert_eq!(config.app.name, "CLI Accelerator");
        assert_eq!(config.engine.max_concurrent_jobs, 4);
        assert_eq!(config.ui.theme, "dark");
        assert!(config.performance.enable_caching);
        assert_eq!(config.logging.level, "info");
        
        // Should validate without errors
        assert!(config.validate().is_ok());
    }

    #[tokio::test]
    async fn test_config_save_load() {
        let temp_dir = TempDir::new().unwrap();
        let config_path = temp_dir.path().join("config.toml");
        
        // Create config
        let mut config = Config::default();
        config.app.name = "Test App".to_string();
        
        // Mock the config path
        let original_path = std::env::var("HOME").unwrap_or_default();
        std::env::set_var("HOME", temp_dir.path());
        
        // Save config
        config.save().await.unwrap();
        
        // Load config
        let loaded_config = Config::load().await.unwrap();
        assert_eq!(loaded_config.app.name, "Test App".to_string());
        
        // Restore original path
        std::env::set_var("HOME", original_path);
    }

    #[test]
    fn test_config_validation() {
        let mut config = Config::default();
        
        // Valid config should pass
        assert!(config.validate().is_ok());
        
        // Invalid app name
        config.app.name = "".to_string();
        assert!(config.validate().is_err());
        
        // Reset and test other validations
        config = Config::default();
        config.engine.max_concurrent_jobs = 0;
        assert!(config.validate().is_err());
        
        config = Config::default();
        config.ui.window_width = 0;
        assert!(config.validate().is_err());
        
        config = Config::default();
        config.logging.level = "invalid".to_string();
        assert!(config.validate().is_err());
    }

    #[test]
    fn test_config_export_import() {
        let mut config = Config::default();
        config.app.name = "Export Test".to_string();
        
        // Export
        let exported = config.export().unwrap();
        assert!(exported.contains("Export Test"));
        
        // Import
        let mut new_config = Config::default();
        new_config.import(&exported).unwrap();
        assert_eq!(new_config.app.name, "Export Test".to_string());
    }
}
