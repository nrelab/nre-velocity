pub mod git;
pub mod docker;
pub mod cargo;
pub mod nmap;
pub mod custom;

pub use git::GitAdapter;
pub use docker::DockerAdapter;
pub use cargo::CargoAdapter;
pub use nmap::NmapAdapter;
pub use custom::CustomAdapter;

use async_trait::async_trait;
use serde::{Deserialize, Serialize};
use engine::event::Event;
use std::collections::HashMap;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CommandConfig {
    pub name: String,
    pub command: String,
    pub args: Vec<String>,
    pub working_dir: Option<String>,
    pub env: HashMap<String, String>,
    pub use_pty: bool,
    pub timeout: Option<u64>,
}

#[async_trait]
pub trait CliAdapter: Send + Sync {
    fn name(&self) -> &str;
    fn description(&self) -> &str;
    async fn validate_command(&self, config: &CommandConfig) -> Result<(), Box<dyn std::error::Error>>;
    async fn prepare_command(&self, config: &CommandConfig) -> Result<CommandConfig, Box<dyn std::error::Error>>;
    async fn parse_output(&self, output: &str, source: &str) -> Vec<Event>;
    fn get_suggested_commands(&self) -> Vec<String>;
    fn get_command_template(&self) -> CommandConfig;
}

pub struct AdapterRegistry {
    adapters: HashMap<String, Box<dyn CliAdapter>>,
}

impl AdapterRegistry {
    pub fn new() -> Self {
        let mut registry = Self {
            adapters: HashMap::new(),
        };

        // Register built-in adapters
        registry.register_adapter(Box::new(GitAdapter::new()));
        registry.register_adapter(Box::new(DockerAdapter::new()));
        registry.register_adapter(Box::new(CargoAdapter::new()));
        registry.register_adapter(Box::new(NmapAdapter::new()));
        registry.register_adapter(Box::new(CustomAdapter::new()));

        registry
    }

    pub fn register_adapter(&mut self, adapter: Box<dyn CliAdapter>) {
        let name = adapter.name().to_string();
        self.adapters.insert(name, adapter);
    }

    pub fn get_adapter(&self, name: &str) -> Option<&dyn CliAdapter> {
        self.adapters.get(name).map(|a| a.as_ref())
    }

    pub fn list_adapters(&self) -> Vec<&str> {
        self.adapters.keys().map(|s| s.as_str()).collect()
    }

    pub fn detect_adapter(&self, command: &str) -> Option<&dyn CliAdapter> {
        let cmd_parts: Vec<&str> = command.split_whitespace().collect();
        if cmd_parts.is_empty() {
            return None;
        }

        let base_command = cmd_parts[0];
        
        // Try direct match first
        if let Some(adapter) = self.get_adapter(base_command) {
            return Some(adapter);
        }

        // Try to detect by command patterns
        for adapter in self.adapters.values() {
            if adapter.get_suggested_commands().iter().any(|cmd| cmd.starts_with(base_command)) {
                return Some(adapter.as_ref());
            }
        }

        // Fall back to custom adapter
        self.get_adapter("custom")
    }
}

impl Default for AdapterRegistry {
    fn default() -> Self {
        Self::new()
    }
}
