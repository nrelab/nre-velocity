use crate::{CliAdapter, CommandConfig};
use async_trait::async_trait;
use engine::event::Event;
use std::collections::HashMap;

pub struct GitAdapter {
    name: String,
    description: String,
}

impl GitAdapter {
    pub fn new() -> Self {
        Self {
            name: "git".to_string(),
            description: "Git version control adapter".to_string(),
        }
    }

    fn is_git_command(&self, command: &str) -> bool {
        command.starts_with("git ") || command == "git"
    }

    fn parse_git_status(&self, output: &str, source: &str) -> Vec<Event> {
        let mut events = Vec::new();
        
        for line in output.lines() {
            if line.starts_with("On branch") || line.starts_with("Your branch") {
                events.push(Event::status(source.to_string(), line.to_string()));
            } else if line.starts_with("Changes not staged") || line.starts_with("Changes to be committed") {
                events.push(Event::status(source.to_string(), line.to_string()));
            } else if line.starts_with("nothing to commit") {
                events.push(Event::log(source.to_string(), line.to_string()));
            } else if line.starts_with('\t') {
                // File status line
                events.push(Event::log(source.to_string(), line.trim().to_string()));
            } else {
                events.push(Event::log(source.to_string(), line.to_string()));
            }
        }
        
        events
    }

    fn parse_git_clone(&self, output: &str, source: &str) -> Vec<Event> {
        let mut events = Vec::new();
        
        for line in output.lines() {
            if line.contains("Enumerating objects") || line.contains("Counting objects") {
                if let Some(percent) = extract_percentage(line) {
                    events.push(Event::progress(source.to_string(), percent, 100, line.to_string()));
                } else {
                    events.push(Event::log(source.to_string(), line.to_string()));
                }
            } else if line.contains("Receiving objects") || line.contains("Resolving deltas") {
                if let Some(percent) = extract_percentage(line) {
                    events.push(Event::progress(source.to_string(), percent, 100, line.to_string()));
                } else {
                    events.push(Event::log(source.to_string(), line.to_string()));
                }
            } else if line.starts_with("error:") || line.starts_with("fatal:") {
                events.push(Event::error(source.to_string(), line.to_string()));
            } else {
                events.push(Event::log(source.to_string(), line.to_string()));
            }
        }
        
        events
    }

    fn parse_git_push_pull(&self, output: &str, source: &str) -> Vec<Event> {
        let mut events = Vec::new();
        
        for line in output.lines() {
            if line.contains("Writing objects") || line.contains("Compressing objects") {
                if let Some(percent) = extract_percentage(line) {
                    events.push(Event::progress(source.to_string(), percent, 100, line.to_string()));
                } else {
                    events.push(Event::log(source.to_string(), line.to_string()));
                }
            } else if line.starts_with("To ") || line.starts_with("From ") {
                events.push(Event::status(source.to_string(), line.to_string()));
            } else if line.contains("->") {
                // Branch update line
                events.push(Event::status(source.to_string(), line.to_string()));
            } else if line.starts_with("error:") || line.starts_with("fatal:") || line.starts_with("! [rejected]") {
                events.push(Event::error(source.to_string(), line.to_string()));
            } else {
                events.push(Event::log(source.to_string(), line.to_string()));
            }
        }
        
        events
    }
}

#[async_trait]
impl CliAdapter for GitAdapter {
    fn name(&self) -> &str {
        &self.name
    }

    fn description(&self) -> &str {
        &self.description
    }

    async fn validate_command(&self, config: &CommandConfig) -> Result<(), Box<dyn std::error::Error>> {
        if !self.is_git_command(&config.command) {
            return Err("Not a git command".into());
        }

        // Validate git subcommand
        let parts: Vec<&str> = config.command.split_whitespace().collect();
        if parts.len() < 2 {
            return Err("Git subcommand required".into());
        }

        let subcommand = parts[1];
        let valid_subcommands = [
            "status", "add", "commit", "push", "pull", "clone", "fetch", "checkout", "branch",
            "merge", "rebase", "log", "diff", "show", "stash", "reset", "remote", "tag"
        ];

        if !valid_subcommands.contains(&subcommand) {
            return Err(format!("Unsupported git subcommand: {}", subcommand).into());
        }

        Ok(())
    }

    async fn prepare_command(&self, config: &CommandConfig) -> Result<CommandConfig, Box<dyn std::error::Error>> {
        self.validate_command(config).await?;

        // Add default git options for better output
        let mut args = config.args.clone();
        
        // Ensure we have progress indicators for long operations
        let parts: Vec<&str> = config.command.split_whitespace().collect();
        if parts.len() > 1 {
            match parts[1] {
                "clone" | "pull" | "push" | "fetch" => {
                    if !args.iter().any(|arg| arg == "--progress") {
                        args.push("--progress".to_string());
                    }
                }
                "status" => {
                    if !args.iter().any(|arg| arg == "--porcelain") {
                        args.push("--porcelain".to_string());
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
            "status" => self.parse_git_status(output, source),
            "clone" => self.parse_git_clone(output, source),
            "push" | "pull" => self.parse_git_push_pull(output, source),
            _ => {
                // Generic parsing for other commands
                output
                    .lines()
                    .map(|line| {
                        if line.starts_with("error:") || line.starts_with("fatal:") {
                            Event::error(source.to_string(), line.to_string())
                        } else {
                            Event::log(source.to_string(), line.to_string())
                        }
                    })
                    .collect()
            }
        }
    }

    fn get_suggested_commands(&self) -> Vec<String> {
        vec![
            "git status".to_string(),
            "git add .".to_string(),
            "git commit -m \"message\"".to_string(),
            "git push origin main".to_string(),
            "git pull origin main".to_string(),
            "git clone <url>".to_string(),
            "git checkout -b <branch>".to_string(),
            "git log --oneline".to_string(),
            "git diff".to_string(),
            "git stash".to_string(),
        ]
    }

    fn get_command_template(&self) -> CommandConfig {
        CommandConfig {
            name: "git".to_string(),
            command: "git".to_string(),
            args: vec!["status".to_string()],
            working_dir: None,
            env: HashMap::new(),
            use_pty: false,
            timeout: Some(30000), // 30 seconds
        }
    }
}

fn extract_percentage(line: &str) -> Option<u64> {
    use regex::Regex;
    lazy_static::lazy_static! {
        static ref PERCENT_REGEX: Regex = Regex::new(r"(\d+)%").unwrap();
    }
    
    PERCENT_REGEX.captures(line)
        .and_then(|caps| caps.get(1))
        .and_then(|m| m.as_str().parse().ok())
}
