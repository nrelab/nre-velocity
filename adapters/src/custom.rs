use crate::{CliAdapter, CommandConfig};
use async_trait::async_trait;
use engine::event::Event;
use std::collections::HashMap;

pub struct CustomAdapter {
    name: String,
    description: String,
}

impl CustomAdapter {
    pub fn new() -> Self {
        Self {
            name: "custom".to_string(),
            description: "Generic adapter for any CLI command".to_string(),
        }
    }

    fn detect_command_type(&self, command: &str) -> CommandType {
        let parts: Vec<&str> = command.split_whitespace().collect();
        if parts.is_empty() {
            return CommandType::Unknown;
        }

        let base_command = parts[0];
        
        match base_command {
            "ls" | "dir" => CommandType::FileListing,
            "cat" | "less" | "more" => CommandType::FileDisplay,
            "grep" | "find" => CommandType::Search,
            "curl" | "wget" => CommandType::NetworkRequest,
            "ping" | "traceroute" => CommandType::NetworkDiagnostic,
            "ps" | "top" | "htop" => CommandType::ProcessMonitoring,
            "df" | "du" => CommandType::DiskUsage,
            "npm" | "yarn" | "pnpm" => CommandType::PackageManager,
            "python" | "python3" | "node" => CommandType::Runtime,
            "make" | "cmake" | "gcc" => CommandType::BuildTool,
            "ssh" | "scp" => CommandType::RemoteAccess,
            _ => CommandType::Generic,
        }
    }

    fn parse_generic_output(&self, output: &str, source: &str) -> Vec<Event> {
        output
            .lines()
            .map(|line| {
                let line = line.trim();
                if line.to_lowercase().starts_with("error") || line.to_lowercase().starts_with("failed") {
                    Event::error(source.to_string(), line.to_string())
                } else if line.to_lowercase().starts_with("warning") || line.to_lowercase().starts_with("warn") {
                    Event::log(source.to_string(), line.to_string())
                } else {
                    Event::log(source.to_string(), line.to_string())
                }
            })
            .collect()
    }

    fn parse_progress_output(&self, output: &str, source: &str) -> Vec<Event> {
        let mut events = Vec::new();
        
        for line in output.lines() {
            if let Some(progress) = extract_generic_progress(line) {
                events.push(progress);
            } else {
                events.push(Event::log(source.to_string(), line.trim().to_string()));
            }
        }
        
        events
    }

    fn parse_network_output(&self, output: &str, source: &str) -> Vec<Event> {
        let mut events = Vec::new();
        
        for line in output.lines() {
            if line.contains("bytes received") || line.contains("bytes sent") {
                events.push(Event::result(
                    source.to_string(),
                    serde_json::json!({
                        "network_stats": line.trim()
                    }),
                ));
            } else if line.contains("HTTP/") {
                events.push(Event::result(
                    source.to_string(),
                    serde_json::json!({
                        "http_response": line.trim()
                    }),
                ));
            } else if line.to_lowercase().contains("error") || line.to_lowercase().contains("failed") {
                events.push(Event::error(source.to_string(), line.trim().to_string()));
            } else {
                events.push(Event::log(source.to_string(), line.trim().to_string()));
            }
        }
        
        events
    }

    fn parse_build_output(&self, output: &str, source: &str) -> Vec<Event> {
        let mut events = Vec::new();
        
        for line in output.lines() {
            if line.contains("error:") || line.contains("Error") {
                events.push(Event::error(source.to_string(), line.trim().to_string()));
            } else if line.contains("warning:") || line.contains("Warning") {
                events.push(Event::log(source.to_string(), line.trim().to_string()));
            } else if line.contains("Building") || line.contains("Compiling") {
                events.push(Event::status(source.to_string(), line.trim().to_string()));
            } else if line.contains("finished") || line.contains("completed") {
                events.push(Event::result(
                    source.to_string(),
                    serde_json::json!({
                        "build_complete": true,
                        "message": line.trim()
                    }),
                ));
            } else {
                events.push(Event::log(source.to_string(), line.trim().to_string()));
            }
        }
        
        events
    }
}

#[derive(Debug, Clone)]
enum CommandType {
    FileListing,
    FileDisplay,
    Search,
    NetworkRequest,
    NetworkDiagnostic,
    ProcessMonitoring,
    DiskUsage,
    PackageManager,
    Runtime,
    BuildTool,
    RemoteAccess,
    Generic,
    Unknown,
}

#[async_trait]
impl CliAdapter for CustomAdapter {
    fn name(&self) -> &str {
        &self.name
    }

    fn description(&self) -> &str {
        &self.description
    }

    async fn validate_command(&self, _config: &CommandConfig) -> Result<(), Box<dyn std::error::Error>> {
        // Custom adapter accepts any command
        Ok(())
    }

    async fn prepare_command(&self, config: &CommandConfig) -> Result<CommandConfig, Box<dyn std::error::Error>> {
        self.validate_command(config).await?;
        
        // Add generic optimizations based on command type
        let command_type = self.detect_command_type(&config.command);
        let mut args = config.args.clone();
        
        match command_type {
            CommandType::NetworkRequest => {
                // Add timeout for network requests
                if !args.iter().any(|arg| arg.starts_with("--timeout") || arg.starts_with("-m")) {
                    args.push("--timeout".to_string());
                    args.push("30".to_string());
                }
            }
            CommandType::PackageManager => {
                // Add progress indicators for package managers
                if !args.iter().any(|arg| arg == "--progress") {
                    args.push("--progress".to_string());
                }
            }
            _ => {}
        }

        Ok(CommandConfig {
            args,
            ..config.clone()
        })
    }

    async fn parse_output(&self, output: &str, source: &str) -> Vec<Event> {
        let command_type = self.detect_command_type(source);
        
        match command_type {
            CommandType::NetworkRequest => self.parse_network_output(output, source),
            CommandType::BuildTool => self.parse_build_output(output, source),
            CommandType::PackageManager | CommandType::FileListing => self.parse_progress_output(output, source),
            _ => self.parse_generic_output(output, source),
        }
    }

    fn get_suggested_commands(&self) -> Vec<String> {
        vec![
            "ls -la".to_string(),
            "grep -r \"pattern\" .".to_string(),
            "curl -I https://example.com".to_string(),
            "ping google.com".to_string(),
            "ps aux".to_string(),
            "df -h".to_string(),
            "npm install".to_string(),
            "python script.py".to_string(),
            "make".to_string(),
            "ssh user@host".to_string(),
        ]
    }

    fn get_command_template(&self) -> CommandConfig {
        CommandConfig {
            name: "custom".to_string(),
            command: "ls".to_string(),
            args: vec!["-la".to_string()],
            working_dir: None,
            env: HashMap::new(),
            use_pty: false,
            timeout: Some(30000), // 30 seconds
        }
    }
}

fn extract_generic_progress(line: &str) -> Option<Event> {
    use regex::Regex;
    lazy_static::lazy_static! {
        static ref PERCENT_REGEX: Regex = Regex::new(r"(\d+)%").unwrap();
        static ref FRACTION_REGEX: Regex = Regex::new(r"(\d+)/(\d+)").unwrap();
    }
    
    if let Some(caps) = PERCENT_REGEX.captures(line) {
        let percentage = caps.get(1)?.as_str().parse::<u64>().ok()?;
        Some(Event::progress(
            "custom".to_string(),
            percentage,
            100,
            line.trim().to_string(),
        ))
    } else if let Some(caps) = FRACTION_REGEX.captures(line) {
        let current = caps.get(1)?.as_str().parse::<u64>().ok()?;
        let total = caps.get(2)?.as_str().parse::<u64>().ok()?;
        Some(Event::progress(
            "custom".to_string(),
            current,
            total,
            line.trim().to_string(),
        ))
    } else {
        None
    }
}
