use async_trait::async_trait;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::path::PathBuf;
use tokio::fs;
use tracing::{debug, error, info, warn};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PluginConfig {
    pub name: String,
    pub version: String,
    pub description: String,
    pub author: String,
    pub entry_point: String,
    pub dependencies: Vec<String>,
    pub permissions: Vec<PluginPermission>,
    pub enabled: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum PluginPermission {
    FileSystem,
    Network,
    ProcessExecution,
    SystemInfo,
    Configuration,
    Events,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PluginManifest {
    pub plugin: PluginConfig,
}

#[async_trait]
pub trait Plugin: Send + Sync {
    fn name(&self) -> &str;
    fn version(&self) -> &str;
    async fn initialize(&mut self, context: &PluginContext) -> Result<(), Box<dyn std::error::Error>>;
    async fn shutdown(&mut self) -> Result<(), Box<dyn std::error::Error>>;
    async fn execute_command(&self, command: &str, args: Vec<String>) -> Result<PluginResult, Box<dyn std::error::Error>>;
    async fn handle_event(&self, event: &PluginEvent) -> Result<(), Box<dyn std::error::Error>>;
}

#[derive(Debug, Clone)]
pub struct PluginContext {
    pub plugin_dir: PathBuf,
    pub data_dir: PathBuf,
    pub config_dir: PathBuf,
    pub temp_dir: PathBuf,
    pub permissions: Vec<PluginPermission>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PluginResult {
    pub success: bool,
    pub output: String,
    pub error: Option<String>,
    pub metadata: HashMap<String, serde_json::Value>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PluginEvent {
    pub event_type: String,
    pub source: String,
    pub data: serde_json::Value,
    pub timestamp: std::time::SystemTime,
}

pub struct PluginManager {
    plugins: HashMap<String, Box<dyn Plugin>>,
    plugin_configs: HashMap<String, PluginConfig>,
    plugin_dir: PathBuf,
    context: PluginContext,
}

impl PluginManager {
    pub fn new(plugin_dir: PathBuf) -> Self {
        let context = PluginContext {
            plugin_dir: plugin_dir.clone(),
            data_dir: plugin_dir.join("data"),
            config_dir: plugin_dir.join("config"),
            temp_dir: plugin_dir.join("temp"),
            permissions: Vec::new(),
        };

        Self {
            plugins: HashMap::new(),
            plugin_configs: HashMap::new(),
            plugin_dir,
            context,
        }
    }

    pub async fn initialize(&mut self) -> Result<(), Box<dyn std::error::Error>> {
        info!("Initializing plugin manager");

        // Create necessary directories
        fs::create_dir_all(&self.context.data_dir).await?;
        fs::create_dir_all(&self.context.config_dir).await?;
        fs::create_dir_all(&self.context.temp_dir).await?;

        // Load plugins
        self.load_plugins().await?;

        info!("Plugin manager initialized with {} plugins", self.plugins.len());
        Ok(())
    }

    async fn load_plugins(&mut self) -> Result<(), Box<dyn std::error::Error>> {
        if !self.plugin_dir.exists() {
            info!("Plugin directory does not exist, skipping plugin loading");
            return Ok(());
        }

        let mut entries = fs::read_dir(&self.plugin_dir).await?;
        let mut loaded_count = 0;

        while let Some(entry) = entries.next_entry().await? {
            let path = entry.path();
            
            if path.is_dir() {
                if let Err(e) = self.load_plugin(&path).await {
                    error!("Failed to load plugin from {:?}: {}", path, e);
                } else {
                    loaded_count += 1;
                }
            }
        }

        info!("Loaded {} plugins", loaded_count);
        Ok(())
    }

    async fn load_plugin(&mut self, plugin_path: &PathBuf) -> Result<(), Box<dyn std::error::Error>> {
        let manifest_path = plugin_path.join("plugin.toml");
        
        if !manifest_path.exists() {
            warn!("No plugin.toml found in {:?}", plugin_path);
            return Ok(());
        }

        // Read manifest
        let manifest_content = fs::read_to_string(&manifest_path).await?;
        let manifest: PluginManifest = toml::from_str(&manifest_content)?;
        let config = manifest.plugin;

        if !config.enabled {
            debug!("Plugin {} is disabled, skipping", config.name);
            return Ok(());
        }

        // Check dependencies
        self.check_dependencies(&config.dependencies)?;

        // Create plugin context
        let plugin_context = PluginContext {
            plugin_dir: plugin_path.clone(),
            data_dir: self.context.data_dir.join(&config.name),
            config_dir: self.context.config_dir.join(&config.name),
            temp_dir: self.context.temp_dir.join(&config.name),
            permissions: config.permissions.clone(),
        };

        // Create plugin directories
        fs::create_dir_all(&plugin_context.data_dir).await?;
        fs::create_dir_all(&plugin_context.config_dir).await?;
        fs::create_dir_all(&plugin_context.temp_dir).await?;

        // Load plugin (in a real implementation, this would dynamically load a library)
        let plugin = self.create_plugin(&config, &plugin_context).await?;

        // Initialize plugin
        let mut plugin_owned = plugin;
        plugin_owned.initialize(&plugin_context).await?;

        // Store plugin
        self.plugins.insert(config.name.clone(), plugin_owned);
        self.plugin_configs.insert(config.name.clone(), config.clone());

        info!("Loaded plugin: {} v{}", config.name, config.version);
        Ok(())
    }

    fn check_dependencies(&self, dependencies: &[String]) -> Result<(), Box<dyn std::error::Error>> {
        for dep in dependencies {
            if !self.plugins.contains_key(dep) {
                return Err(format!("Missing dependency: {}", dep).into());
            }
        }
        Ok(())
    }

    async fn create_plugin(&self, config: &PluginConfig, context: &PluginContext) -> Result<Box<dyn Plugin>, Box<dyn std::error::Error>> {
        // In a real implementation, this would dynamically load a library
        // For now, we'll create a simple mock plugin based on the name
        
        match config.name.as_str() {
            "ai-suggestions" => Ok(Box::new(AiSuggestionsPlugin::new(config.clone(), context.clone()))),
            "output-formatter" => Ok(Box::new(OutputFormatterPlugin::new(config.clone(), context.clone()))),
            "metrics-collector" => Ok(Box::new(MetricsCollectorPlugin::new(config.clone(), context.clone()))),
            _ => Err(format!("Unknown plugin type: {}", config.name).into()),
        }
    }

    pub async fn execute_plugin_command(
        &self,
        plugin_name: &str,
        command: &str,
        args: Vec<String>,
    ) -> Result<PluginResult, Box<dyn std::error::Error>> {
        let plugin = self.plugins.get(plugin_name)
            .ok_or_else(|| format!("Plugin not found: {}", plugin_name))?;

        plugin.execute_command(command, args).await
    }

    pub async fn broadcast_event(&self, event: &PluginEvent) -> Result<(), Box<dyn std::error::Error>> {
        for (name, plugin) in &self.plugins {
            if let Err(e) = plugin.handle_event(event).await {
                error!("Plugin {} failed to handle event: {}", name, e);
            }
        }
        Ok(())
    }

    pub fn list_plugins(&self) -> Vec<&PluginConfig> {
        self.plugin_configs.values().collect()
    }

    pub fn get_plugin(&self, name: &str) -> Option<&dyn Plugin> {
        self.plugins.get(name).map(|p| p.as_ref())
    }

    pub async fn enable_plugin(&mut self, name: &str) -> Result<(), Box<dyn std::error::Error>> {
        if let Some(config) = self.plugin_configs.get_mut(name) {
            config.enabled = true;
            info!("Plugin {} enabled", name);
            Ok(())
        } else {
            Err(format!("Plugin not found: {}", name).into())
        }
    }

    pub async fn disable_plugin(&mut self, name: &str) -> Result<(), Box<dyn std::error::Error>> {
        if let Some(config) = self.plugin_configs.get_mut(name) {
            config.enabled = false;
            
            // Shutdown plugin if it's loaded
            if let Some(mut plugin) = self.plugins.remove(name) {
                if let Err(e) = plugin.shutdown().await {
                    error!("Failed to shutdown plugin {}: {}", name, e);
                }
            }
            
            info!("Plugin {} disabled", name);
            Ok(())
        } else {
            Err(format!("Plugin not found: {}", name).into())
        }
    }

    pub async fn reload_plugin(&mut self, name: &str) -> Result<(), Box<dyn std::error::Error>> {
        // Disable first
        self.disable_plugin(name).await?;
        
        // Find and reload the plugin
        let plugin_path = self.plugin_dir.join(name);
        if plugin_path.exists() {
            self.load_plugin(&plugin_path).await?;
            info!("Plugin {} reloaded", name);
            Ok(())
        } else {
            Err(format!("Plugin directory not found: {}", name).into())
        }
    }

    pub async fn shutdown(&mut self) -> Result<(), Box<dyn std::error::Error>> {
        info!("Shutting down plugin manager");

        // Shutdown all plugins
        for (name, plugin) in self.plugins.drain() {
            if let Err(e) = plugin.shutdown().await {
                error!("Failed to shutdown plugin {}: {}", name, e);
            }
        }

        info!("Plugin manager shutdown complete");
        Ok(())
    }
}

// Example plugin implementations

struct AiSuggestionsPlugin {
    config: PluginConfig,
    context: PluginContext,
}

impl AiSuggestionsPlugin {
    fn new(config: PluginConfig, context: PluginContext) -> Self {
        Self { config, context }
    }
}

#[async_trait]
impl Plugin for AiSuggestionsPlugin {
    fn name(&self) -> &str {
        &self.config.name
    }

    fn version(&self) -> &str {
        &self.config.version
    }

    async fn initialize(&mut self, _context: &PluginContext) -> Result<(), Box<dyn std::error::Error>> {
        info!("AI Suggestions plugin initialized");
        Ok(())
    }

    async fn shutdown(&mut self) -> Result<(), Box<dyn std::error::Error>> {
        info!("AI Suggestions plugin shutdown");
        Ok(())
    }

    async fn execute_command(&self, command: &str, args: Vec<String>) -> Result<PluginResult, Box<dyn std::error::Error>> {
        match command {
            "suggest" => {
                let suggestions = vec![
                    "git status".to_string(),
                    "docker build".to_string(),
                    "cargo test".to_string(),
                ];
                
                Ok(PluginResult {
                    success: true,
                    output: serde_json::to_string(&suggestions)?,
                    error: None,
                    metadata: HashMap::new(),
                })
            }
            _ => Ok(PluginResult {
                success: false,
                output: String::new(),
                error: Some(format!("Unknown command: {}", command)),
                metadata: HashMap::new(),
            }),
        }
    }

    async fn handle_event(&self, event: &PluginEvent) -> Result<(), Box<dyn std::error::Error>> {
        debug!("AI Suggestions plugin handling event: {}", event.event_type);
        Ok(())
    }
}

struct OutputFormatterPlugin {
    config: PluginConfig,
    context: PluginContext,
}

impl OutputFormatterPlugin {
    fn new(config: PluginConfig, context: PluginContext) -> Self {
        Self { config, context }
    }
}

#[async_trait]
impl Plugin for OutputFormatterPlugin {
    fn name(&self) -> &str {
        &self.config.name
    }

    fn version(&self) -> &str {
        &self.config.version
    }

    async fn initialize(&mut self, _context: &PluginContext) -> Result<(), Box<dyn std::error::Error>> {
        info!("Output Formatter plugin initialized");
        Ok(())
    }

    async fn shutdown(&mut self) -> Result<(), Box<dyn std::error::Error>> {
        info!("Output Formatter plugin shutdown");
        Ok(())
    }

    async fn execute_command(&self, command: &str, args: Vec<String>) -> Result<PluginResult, Box<dyn std::error::Error>> {
        match command {
            "format" => {
                if args.is_empty() {
                    return Ok(PluginResult {
                        success: false,
                        output: String::new(),
                        error: Some("No text provided".to_string()),
                        metadata: HashMap::new(),
                    });
                }

                let formatted = format!("Formatted: {}", args.join(" "));
                
                Ok(PluginResult {
                    success: true,
                    output: formatted,
                    error: None,
                    metadata: HashMap::new(),
                })
            }
            _ => Ok(PluginResult {
                success: false,
                output: String::new(),
                error: Some(format!("Unknown command: {}", command)),
                metadata: HashMap::new(),
            }),
        }
    }

    async fn handle_event(&self, event: &PluginEvent) -> Result<(), Box<dyn std::error::Error>> {
        debug!("Output Formatter plugin handling event: {}", event.event_type);
        Ok(())
    }
}

struct MetricsCollectorPlugin {
    config: PluginConfig,
    context: PluginContext,
}

impl MetricsCollectorPlugin {
    fn new(config: PluginConfig, context: PluginContext) -> Self {
        Self { config, context }
    }
}

#[async_trait]
impl Plugin for MetricsCollectorPlugin {
    fn name(&self) -> &str {
        &self.config.name
    }

    fn version(&self) -> &str {
        &self.config.version
    }

    async fn initialize(&mut self, _context: &PluginContext) -> Result<(), Box<dyn std::error::Error>> {
        info!("Metrics Collector plugin initialized");
        Ok(())
    }

    async fn shutdown(&mut self) -> Result<(), Box<dyn std::error::Error>> {
        info!("Metrics Collector plugin shutdown");
        Ok(())
    }

    async fn execute_command(&self, command: &str, _args: Vec<String>) -> Result<PluginResult, Box<dyn std::error::Error>> {
        match command {
            "metrics" => {
                let metrics = serde_json::json!({
                    "commands_executed": 42,
                    "total_runtime": 3600,
                    "memory_usage": "128MB"
                });
                
                Ok(PluginResult {
                    success: true,
                    output: serde_json::to_string(&metrics)?,
                    error: None,
                    metadata: HashMap::new(),
                })
            }
            _ => Ok(PluginResult {
                success: false,
                output: String::new(),
                error: Some(format!("Unknown command: {}", command)),
                metadata: HashMap::new(),
            }),
        }
    }

    async fn handle_event(&self, event: &PluginEvent) -> Result<(), Box<dyn std::error::Error>> {
        debug!("Metrics Collector plugin handling event: {}", event.event_type);
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::TempDir;

    #[tokio::test]
    async fn test_plugin_manager_initialization() {
        let temp_dir = TempDir::new().unwrap();
        let plugin_dir = temp_dir.path().to_path_buf();
        
        let mut manager = PluginManager::new(plugin_dir);
        manager.initialize().await.unwrap();
        
        assert_eq!(manager.plugins.len(), 0);
    }

    #[tokio::test]
    async fn test_plugin_execution() {
        let temp_dir = TempDir::new().unwrap();
        let plugin_dir = temp_dir.path().to_path_buf();
        
        let mut manager = PluginManager::new(plugin_dir);
        manager.initialize().await.unwrap();
        
        // Try to execute a command on a non-existent plugin
        let result = manager.execute_plugin_command("nonexistent", "test", vec![]).await;
        assert!(result.is_err());
    }
}
