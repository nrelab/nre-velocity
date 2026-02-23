use crate::{CliAdapter, CommandConfig};
use async_trait::async_trait;
use engine::event::Event;
use std::collections::HashMap;

pub struct CargoAdapter {
    name: String,
    description: String,
}

impl CargoAdapter {
    pub fn new() -> Self {
        Self {
            name: "cargo".to_string(),
            description: "Rust Cargo build system adapter".to_string(),
        }
    }

    fn is_cargo_command(&self, command: &str) -> bool {
        command.starts_with("cargo ") || command == "cargo"
    }

    fn parse_cargo_build(&self, output: &str, source: &str) -> Vec<Event> {
        let mut events = Vec::new();
        
        for line in output.lines() {
            if line.starts_with("   Compiling") {
                events.push(Event::status(source.to_string(), line.trim().to_string()));
            } else if line.starts_with("    Finished") {
                events.push(Event::result(
                    source.to_string(),
                    serde_json::json!({
                        "status": "completed",
                        "message": line.trim()
                    }),
                ));
            } else if line.starts_with("error[") || line.starts_with("error:") {
                events.push(Event::error(source.to_string(), line.trim().to_string()));
            } else if line.starts_with("warning[") || line.starts_with("warning:") {
                events.push(Event::log(source.to_string(), line.trim().to_string()));
            } else if line.trim().starts_with("--") {
                // Error details
                events.push(Event::error(source.to_string(), line.trim().to_string()));
            } else if !line.trim().is_empty() {
                events.push(Event::log(source.to_string(), line.trim().to_string()));
            }
        }
        
        events
    }

    fn parse_cargo_test(&self, output: &str, source: &str) -> Vec<Event> {
        let mut events = Vec::new();
        let mut test_results = Vec::new();
        
        for line in output.lines() {
            if line.starts_with("running") {
                events.push(Event::status(source.to_string(), line.trim().to_string()));
            } else if line.starts_with("test ") && line.contains("... ") {
                if let Some(test_result) = parse_test_result(line) {
                    test_results.push(test_result.clone());
                    events.push(Event::result(source.to_string(), test_result));
                }
            } else if line.starts_with("test result:") {
                events.push(Event::result(
                    source.to_string(),
                    serde_json::json!({
                        "summary": line.trim(),
                        "details": test_results
                    }),
                ));
            } else if line.starts_with("error[") || line.starts_with("error:") {
                events.push(Event::error(source.to_string(), line.trim().to_string()));
            } else if !line.trim().is_empty() {
                events.push(Event::log(source.to_string(), line.trim().to_string()));
            }
        }
        
        events
    }

    fn parse_cargo_run(&self, output: &str, source: &str) -> Vec<Event> {
        let mut events = Vec::new();
        
        for line in output.lines() {
            if line.starts_with("   Running") {
                events.push(Event::status(source.to_string(), line.trim().to_string()));
            } else if line.starts_with("error[") || line.starts_with("error:") {
                events.push(Event::error(source.to_string(), line.trim().to_string()));
            } else if line.starts_with("warning[") || line.starts_with("warning:") {
                events.push(Event::log(source.to_string(), line.trim().to_string()));
            } else {
                // Application output
                events.push(Event::log(source.to_string(), line.to_string()));
            }
        }
        
        events
    }

    fn parse_cargo_check(&self, output: &str, source: &str) -> Vec<Event> {
        let mut events = Vec::new();
        
        for line in output.lines() {
            if line.starts_with("   Checking") {
                events.push(Event::status(source.to_string(), line.trim().to_string()));
            } else if line.starts_with("    Finished") {
                events.push(Event::result(
                    source.to_string(),
                    serde_json::json!({
                        "status": "checked",
                        "message": line.trim()
                    }),
                ));
            } else if line.starts_with("error[") || line.starts_with("error:") {
                events.push(Event::error(source.to_string(), line.trim().to_string()));
            } else if line.starts_with("warning[") || line.starts_with("warning:") {
                events.push(Event::log(source.to_string(), line.trim().to_string()));
            } else if !line.trim().is_empty() {
                events.push(Event::log(source.to_string(), line.trim().to_string()));
            }
        }
        
        events
    }
}

#[async_trait]
impl CliAdapter for CargoAdapter {
    fn name(&self) -> &str {
        &self.name
    }

    fn description(&self) -> &str {
        &self.description
    }

    async fn validate_command(&self, config: &CommandConfig) -> Result<(), Box<dyn std::error::Error>> {
        if !self.is_cargo_command(&config.command) {
            return Err("Not a cargo command".into());
        }

        let parts: Vec<&str> = config.command.split_whitespace().collect();
        if parts.len() < 2 {
            return Err("Cargo subcommand required".into());
        }

        let subcommand = parts[1];
        let valid_subcommands = [
            "build", "run", "test", "check", "clean", "doc", "bench", "install",
            "publish", "update", "search", "tree", "metadata", "audit", "clippy"
        ];

        if !valid_subcommands.contains(&subcommand) {
            return Err(format!("Unsupported cargo subcommand: {}", subcommand).into());
        }

        Ok(())
    }

    async fn prepare_command(&self, config: &CommandConfig) -> Result<CommandConfig, Box<dyn std::error::Error>> {
        self.validate_command(config).await?;

        // Add default cargo options for better output
        let mut args = config.args.clone();
        
        let parts: Vec<&str> = config.command.split_whitespace().collect();
        if parts.len() > 1 {
            match parts[1] {
                "build" | "run" | "test" => {
                    if !args.iter().any(|arg| arg == "--message-format") {
                        args.push("--message-format=human".to_string());
                    }
                }
                "test" => {
                    if !args.iter().any(|arg| starts_with(arg, "--")) {
                        args.push("--".to_string());
                        args.push("--nocapture".to_string());
                    }
                }
                _ => {}
            }
        }

        Ok(CommandConfig {
            args,
            ..config.clone()
        })
    }

    async fn parse_output(&self, output: &str, source: &str) -> Vec<Event> {
        let parts: Vec<&str> = source.split_whitespace().collect();
        
        if parts.len() < 2 {
            return vec![Event::log(source.to_string(), output.to_string())];
        }

        match parts[1] {
            "build" => self.parse_cargo_build(output, source),
            "test" => self.parse_cargo_test(output, source),
            "run" => self.parse_cargo_run(output, source),
            "check" => self.parse_cargo_check(output, source),
            _ => {
                // Generic parsing for other commands
                output
                    .lines()
                    .map(|line| {
                        if line.starts_with("error[") || line.starts_with("error:") {
                            Event::error(source.to_string(), line.trim().to_string())
                        } else if line.starts_with("warning[") || line.starts_with("warning:") {
                            Event::log(source.to_string(), line.trim().to_string())
                        } else {
                            Event::log(source.to_string(), line.trim().to_string())
                        }
                    })
                    .collect()
            }
        }
    }

    fn get_suggested_commands(&self) -> Vec<String> {
        vec![
            "cargo build".to_string(),
            "cargo build --release".to_string(),
            "cargo run".to_string(),
            "cargo test".to_string(),
            "cargo test --release".to_string(),
            "cargo check".to_string(),
            "cargo clippy".to_string(),
            "cargo clean".to_string(),
            "cargo doc".to_string(),
            "cargo update".to_string(),
        ]
    }

    fn get_command_template(&self) -> CommandConfig {
        CommandConfig {
            name: "cargo".to_string(),
            command: "cargo".to_string(),
            args: vec!["build".to_string()],
            working_dir: None,
            env: HashMap::new(),
            use_pty: false,
            timeout: Some(300000), // 5 minutes
        }
    }
}

fn parse_test_result(line: &str) -> Option<serde_json::Value> {
    use regex::Regex;
    lazy_static::lazy_static! {
        static ref TEST_REGEX: Regex = Regex::new(r"test\s+(.+?)\s+\.\.\.\s+(\w+)").unwrap();
    }
    
    if let Some(caps) = TEST_REGEX.captures(line) {
        let test_name = caps.get(1)?.as_str();
        let result = caps.get(2)?.as_str();
        
        Some(serde_json::json!({
            "test": test_name,
            "result": result,
            "passed": result == "ok"
        }))
    } else {
        None
    }
}

fn starts_with(s: &str, prefix: &str) -> bool {
    s.starts_with(prefix)
}
