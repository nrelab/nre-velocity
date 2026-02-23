use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::path::PathBuf;
use tokio::fs;
use tracing::{debug, error, info, warn};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UserSettings {
    pub general: GeneralSettings,
    pub ui: UiSettings,
    pub performance: PerformanceSettings,
    pub shortcuts: ShortcutSettings,
    pub ai: AISettings,
    pub plugins: PluginSettings,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GeneralSettings {
    pub default_shell: String,
    pub working_directory: PathBuf,
    pub environment_variables: HashMap<String, String>,
    pub command_history_size: usize,
    pub auto_save_sessions: bool,
    pub session_timeout_minutes: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UiSettings {
    pub theme: String,
    pub font_family: String,
    pub font_size: u16,
    pub window_width: u16,
    pub window_height: u16,
    pub show_line_numbers: bool,
    pub word_wrap: bool,
    pub auto_scroll: bool,
    pub show_timestamps: bool,
    pub max_output_lines: usize,
    pub animation_speed: f32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PerformanceSettings {
    pub max_concurrent_jobs: usize,
    pub job_timeout_seconds: u64,
    pub enable_caching: bool,
    pub cache_size_mb: usize,
    pub cache_ttl_hours: u64,
    pub memory_limit_mb: usize,
    pub cpu_usage_limit: u8,
    pub enable_metrics: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ShortcutSettings {
    pub keybindings: HashMap<String, String>,
    pub command_palette_shortcuts: Vec<CommandShortcut>,
    pub quick_commands: Vec<QuickCommand>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CommandShortcut {
    pub name: String,
    pub command: String,
    pub keybinding: String,
    pub description: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct QuickCommand {
    pub name: String,
    pub command: String,
    pub icon: String,
    pub category: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AISettings {
    pub enabled: bool,
    pub provider: String,
    pub api_key: Option<String>,
    pub model: String,
    pub max_tokens: u32,
    pub temperature: f32,
    pub enable_suggestions: bool,
    pub enable_summarization: bool,
    pub enable_error_diagnosis: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PluginSettings {
    pub enabled_plugins: Vec<String>,
    pub plugin_directories: Vec<PathBuf>,
    pub auto_load_plugins: bool,
    pub plugin_settings: HashMap<String, serde_json::Value>,
}

impl Default for UserSettings {
    fn default() -> Self {
        Self {
            general: GeneralSettings::default(),
            ui: UiSettings::default(),
            performance: PerformanceSettings::default(),
            shortcuts: ShortcutSettings::default(),
            ai: AISettings::default(),
            plugins: PluginSettings::default(),
        }
    }
}

impl Default for GeneralSettings {
    fn default() -> Self {
        Self {
            default_shell: std::env::var("SHELL").unwrap_or_else(|_| "/bin/bash".to_string()),
            working_directory: dirs::home_dir().unwrap_or_else(|| PathBuf::from(".")),
            environment_variables: HashMap::new(),
            command_history_size: 1000,
            auto_save_sessions: true,
            session_timeout_minutes: 60,
        }
    }
}

impl Default for UiSettings {
    fn default() -> Self {
        Self {
            theme: "dark".to_string(),
            font_family: "SF Mono".to_string(),
            font_size: 14,
            window_width: 1200,
            window_height: 800,
            show_line_numbers: false,
            word_wrap: true,
            auto_scroll: true,
            show_timestamps: true,
            max_output_lines: 10000,
            animation_speed: 1.0,
        }
    }
}

impl Default for PerformanceSettings {
    fn default() -> Self {
        Self {
            max_concurrent_jobs: 4,
            job_timeout_seconds: 300,
            enable_caching: true,
            cache_size_mb: 100,
            cache_ttl_hours: 1,
            memory_limit_mb: 1024,
            cpu_usage_limit: 80,
            enable_metrics: true,
        }
    }
}

impl Default for ShortcutSettings {
    fn default() -> Self {
        Self {
            keybindings: Self::default_keybindings(),
            command_palette_shortcuts: Self::default_command_shortcuts(),
            quick_commands: Self::default_quick_commands(),
        }
    }
}

impl Default for AISettings {
    fn default() -> Self {
        Self {
            enabled: false,
            provider: "openai".to_string(),
            api_key: None,
            model: "gpt-3.5-turbo".to_string(),
            max_tokens: 1000,
            temperature: 0.7,
            enable_suggestions: true,
            enable_summarization: true,
            enable_error_diagnosis: true,
        }
    }
}

impl Default for PluginSettings {
    fn default() -> Self {
        Self {
            enabled_plugins: vec![],
            plugin_directories: vec![],
            auto_load_plugins: true,
            plugin_settings: HashMap::new(),
        }
    }
}

impl UserSettings {
    pub async fn load() -> Result<Self, Box<dyn std::error::Error>> {
        let config_path = Self::get_settings_path();
        
        if config_path.exists() {
            info!("Loading user settings from: {:?}", config_path);
            let content = fs::read_to_string(&config_path).await?;
            let settings: UserSettings = toml::from_str(&content)?;
            
            // Validate settings
            settings.validate()?;
            
            Ok(settings)
        } else {
            warn!("Settings file not found, using defaults");
            let settings = UserSettings::default();
            settings.save().await?;
            Ok(settings)
        }
    }

    pub async fn save(&self) -> Result<(), Box<dyn std::error::Error>> {
        let config_path = Self::get_settings_path();
        
        // Create config directory if it doesn't exist
        if let Some(parent) = config_path.parent() {
            fs::create_dir_all(parent).await?;
        }

        let content = toml::to_string_pretty(self)?;
        fs::write(&config_path, content).await?;
        
        info!("User settings saved to: {:?}", config_path);
        Ok(())
    }

    fn get_settings_path() -> PathBuf {
        dirs::config_dir()
            .unwrap_or_else(|| PathBuf::from("."))
            .join("cli-accelerator")
            .join("settings.toml")
    }

    pub fn validate(&self) -> Result<(), Box<dyn std::error::Error>> {
        // Validate general settings
        if self.general.command_history_size == 0 {
            return Err("Command history size must be greater than 0".into());
        }
        
        if self.general.session_timeout_minutes == 0 {
            return Err("Session timeout must be greater than 0".into());
        }

        // Validate UI settings
        if self.ui.font_size == 0 {
            return Err("Font size must be greater than 0".into());
        }
        
        if self.ui.window_width == 0 || self.ui.window_height == 0 {
            return Err("Window dimensions must be greater than 0".into());
        }
        
        if self.ui.max_output_lines == 0 {
            return Err("Max output lines must be greater than 0".into());
        }

        // Validate performance settings
        if self.performance.max_concurrent_jobs == 0 {
            return Err("Max concurrent jobs must be greater than 0".into());
        }
        
        if self.performance.job_timeout_seconds == 0 {
            return Err("Job timeout must be greater than 0".into());
        }
        
        if self.performance.cache_size_mb == 0 {
            return Err("Cache size must be greater than 0".into());
        }
        
        if self.performance.memory_limit_mb == 0 {
            return Err("Memory limit must be greater than 0".into());
        }
        
        if self.performance.cpu_usage_limit == 0 || self.performance.cpu_usage_limit > 100 {
            return Err("CPU usage limit must be between 1 and 100".into());
        }

        // Validate AI settings
        if self.ai.enabled {
            if self.ai.provider.is_empty() {
                return Err("AI provider must be specified when AI is enabled".into());
            }
            
            if self.ai.max_tokens == 0 {
                return Err("AI max tokens must be greater than 0".into());
            }
            
            if !(0.0..=2.0).contains(&self.ai.temperature) {
                return Err("AI temperature must be between 0.0 and 2.0".into());
            }
        }

        Ok(())
    }

    pub async fn update_general_settings<F>(&mut self, updater: F) -> Result<(), Box<dyn std::error::Error>>
    where
        F: FnOnce(&mut GeneralSettings),
    {
        updater(&mut self.general);
        self.validate()?;
        self.save().await?;
        Ok(())
    }

    pub async fn update_ui_settings<F>(&mut self, updater: F) -> Result<(), Box<dyn std::error::Error>>
    where
        F: FnOnce(&mut UiSettings),
    {
        updater(&mut self.ui);
        self.validate()?;
        self.save().await?;
        Ok(())
    }

    pub async fn update_performance_settings<F>(&mut self, updater: F) -> Result<(), Box<dyn std::error::Error>>
    where
        F: FnOnce(&mut PerformanceSettings),
    {
        updater(&mut self.performance);
        self.validate()?;
        self.save().await?;
        Ok(())
    }

    pub async fn update_ai_settings<F>(&mut self, updater: F) -> Result<(), Box<dyn std::error::Error>>
    where
        F: FnOnce(&mut AISettings),
    {
        updater(&mut self.ai);
        self.validate()?;
        self.save().await?;
        Ok(())
    }

    pub async fn update_plugin_settings<F>(&mut self, updater: F) -> Result<(), Box<dyn std::error::Error>>
    where
        F: FnOnce(&mut PluginSettings),
    {
        updater(&mut self.plugins);
        self.validate()?;
        self.save().await?;
        Ok(())
    }

    pub async fn reset_to_defaults(&mut self) -> Result<(), Box<dyn std::error::Error>> {
        *self = UserSettings::default();
        self.save().await?;
        info!("User settings reset to defaults");
        Ok(())
    }

    pub fn export(&self) -> Result<String, Box<dyn std::error::Error>> {
        Ok(toml::to_string_pretty(self)?)
    }

    pub fn import(&mut self, settings_str: &str) -> Result<(), Box<dyn std::error::Error>> {
        let imported: UserSettings = toml::from_str(settings_str)?;
        imported.validate()?;
        *self = imported;
        Ok(())
    }

    pub fn merge(&mut self, other: UserSettings) -> Result<(), Box<dyn std::error::Error>> {
        // Simple merge strategy - other takes precedence
        self.general = other.general;
        self.ui = other.ui;
        self.performance = other.performance;
        self.shortcuts = other.shortcuts;
        self.ai = other.ai;
        self.plugins = other.plugins;
        
        self.validate()?;
        Ok(())
    }

    fn default_keybindings() -> HashMap<String, String> {
        let mut keybindings = HashMap::new();
        
        // Global shortcuts
        keybindings.insert("quit".to_string(), "Ctrl+C".to_string());
        keybindings.insert("clear_output".to_string(), "Ctrl+L".to_string());
        keybindings.insert("save_session".to_string(), "Ctrl+S".to_string());
        keybindings.insert("load_session".to_string(), "Ctrl+O".to_string());
        keybindings.insert("search".to_string(), "/".to_string());
        keybindings.insert("help".to_string(), "F1".to_string());
        keybindings.insert("command_palette".to_string(), "F2".to_string());
        
        // Tab switching
        keybindings.insert("tab_output".to_string(), "F3".to_string());
        keybindings.insert("tab_jobs".to_string(), "F4".to_string());
        keybindings.insert("tab_history".to_string(), "F5".to_string());
        keybindings.insert("tab_settings".to_string(), "F6".to_string());
        
        // Navigation
        keybindings.insert("next_tab".to_string(), "Tab".to_string());
        keybindings.insert("prev_tab".to_string(), "Shift+Tab".to_string());
        keybindings.insert("scroll_up".to_string(), "Up".to_string());
        keybindings.insert("scroll_down".to_string(), "Down".to_string());
        keybindings.insert("page_up".to_string(), "PageUp".to_string());
        keybindings.insert("page_down".to_string(), "PageDown".to_string());
        
        // Job management
        keybindings.insert("cancel_job".to_string(), "Ctrl+K".to_string());
        keybindings.insert("focus_jobs".to_string(), "Ctrl+J".to_string());
        keybindings.insert("toggle_job_details".to_string(), "Ctrl+D".to_string());
        
        keybindings
    }

    fn default_command_shortcuts() -> Vec<CommandShortcut> {
        vec![
            CommandShortcut {
                name: "Git Status".to_string(),
                command: "git status".to_string(),
                keybinding: "Ctrl+G".to_string(),
                description: "Show git repository status".to_string(),
            },
            CommandShortcut {
                name: "Docker PS".to_string(),
                command: "docker ps".to_string(),
                keybinding: "Ctrl+P".to_string(),
                description: "List running Docker containers".to_string(),
            },
            CommandShortcut {
                name: "Cargo Build".to_string(),
                command: "cargo build".to_string(),
                keybinding: "Ctrl+B".to_string(),
                description: "Build Rust project".to_string(),
            },
        ]
    }

    fn default_quick_commands() -> Vec<QuickCommand> {
        vec![
            QuickCommand {
                name: "List Files".to_string(),
                command: "ls -la".to_string(),
                icon: "📁".to_string(),
                category: "File System".to_string(),
            },
            QuickCommand {
                name: "Git Status".to_string(),
                command: "git status".to_string(),
                icon: "🔀".to_string(),
                category: "Git".to_string(),
            },
            QuickCommand {
                name: "Docker PS".to_string(),
                command: "docker ps".to_string(),
                icon: "🐳".to_string(),
                category: "Docker".to_string(),
            },
            QuickCommand {
                name: "Cargo Build".to_string(),
                command: "cargo build".to_string(),
                icon: "🦀".to_string(),
                category: "Rust".to_string(),
            },
            QuickCommand {
                name: "System Info".to_string(),
                command: "uname -a".to_string(),
                icon: "💻".to_string(),
                category: "System".to_string(),
            },
        ]
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::TempDir;

    #[tokio::test]
    async fn test_default_settings() {
        let settings = UserSettings::default();
        
        assert!(settings.validate().is_ok());
        assert_eq!(settings.ui.theme, "dark");
        assert_eq!(settings.performance.max_concurrent_jobs, 4);
        assert!(!settings.ai.enabled);
    }

    #[tokio::test]
    async fn test_settings_save_load() {
        let temp_dir = TempDir::new().unwrap();
        let original_path = std::env::var("HOME").unwrap_or_default();
        std::env::set_var("HOME", temp_dir.path());
        
        let mut settings = UserSettings::default();
        settings.ui.theme = "light".to_string();
        settings.performance.max_concurrent_jobs = 8;
        
        settings.save().await.unwrap();
        
        let loaded_settings = UserSettings::load().await.unwrap();
        assert_eq!(loaded_settings.ui.theme, "light");
        assert_eq!(loaded_settings.performance.max_concurrent_jobs, 8);
        
        std::env::set_var("HOME", original_path);
    }

    #[test]
    fn test_settings_validation() {
        let mut settings = UserSettings::default();
        
        // Valid settings should pass
        assert!(settings.validate().is_ok());
        
        // Invalid font size
        settings.ui.font_size = 0;
        assert!(settings.validate().is_err());
        
        // Reset and test other validation
        settings = UserSettings::default();
        settings.performance.max_concurrent_jobs = 0;
        assert!(settings.validate().is_err());
        
        settings = UserSettings::default();
        settings.ai.enabled = true;
        settings.ai.provider = "".to_string();
        assert!(settings.validate().is_err());
    }

    #[test]
    fn test_default_keybindings() {
        let keybindings = UserSettings::default_keybindings();
        
        assert_eq!(keybindings.get("quit"), Some(&"Ctrl+C".to_string()));
        assert_eq!(keybindings.get("clear_output"), Some(&"Ctrl+L".to_string()));
        assert_eq!(keybindings.get("help"), Some(&"F1".to_string()));
    }

    #[test]
    fn test_settings_export_import() {
        let mut settings = UserSettings::default();
        settings.ui.theme = "custom".to_string();
        
        let exported = settings.export().unwrap();
        assert!(exported.contains("custom"));
        
        let mut new_settings = UserSettings::default();
        new_settings.import(&exported).unwrap();
        assert_eq!(new_settings.ui.theme, "custom");
    }
}
