use crate::{CliAdapter, CommandConfig};
use async_trait::async_trait;
use engine::event::Event;
use std::collections::HashMap;

pub struct DockerAdapter {
    name: String,
    description: String,
}

impl DockerAdapter {
    pub fn new() -> Self {
        Self {
            name: "docker".to_string(),
            description: "Docker container management adapter".to_string(),
        }
    }

    fn is_docker_command(&self, command: &str) -> bool {
        command.starts_with("docker ") || command == "docker"
    }

    fn parse_docker_build(&self, output: &str, source: &str) -> Vec<Event> {
        let mut events = Vec::new();
        
        for line in output.lines() {
            if line.starts_with("Step ") {
                events.push(Event::status(source.to_string(), line.to_string()));
            } else if line.contains("=>") && line.contains("CACHED") {
                events.push(Event::log(source.to_string(), line.to_string()));
            } else if line.contains("=>") && (line.contains("RUN") || line.contains("COPY") || line.contains("ADD")) {
                events.push(Event::status(source.to_string(), line.to_string()));
            } else if let Some(progress) = extract_docker_progress(line) {
                events.push(progress);
            } else if line.starts_with("ERROR") || line.starts_with("error") {
                events.push(Event::error(source.to_string(), line.to_string()));
            } else if line.starts_with("Successfully built") {
                events.push(Event::result(
                    source.to_string(),
                    serde_json::json!({
                        "image_id": line.split_whitespace().nth(2).unwrap_or("unknown")
                    }),
                ));
            } else {
                events.push(Event::log(source.to_string(), line.to_string()));
            }
        }
        
        events
    }

    fn parse_docker_run(&self, output: &str, source: &str) -> Vec<Event> {
        let mut events = Vec::new();
        
        for line in output.lines() {
            if line.starts_with("Unable to find image") || line.starts_with("Error") {
                events.push(Event::error(source.to_string(), line.to_string()));
            } else if line.contains("Pulling from") {
                events.push(Event::status(source.to_string(), line.to_string()));
            } else if let Some(progress) = extract_docker_progress(line) {
                events.push(progress);
            } else if !line.trim().is_empty() {
                events.push(Event::log(source.to_string(), line.to_string()));
            }
        }
        
        events
    }

    fn parse_docker_pull(&self, output: &str, source: &str) -> Vec<Event> {
        let mut events = Vec::new();
        
        for line in output.lines() {
            if let Some(progress) = extract_docker_progress(line) {
                events.push(progress);
            } else if line.starts_with("Error") || line.starts_with("error") {
                events.push(Event::error(source.to_string(), line.to_string()));
            } else if line.contains("Digest:") || line.contains("Status:") {
                events.push(Event::status(source.to_string(), line.to_string()));
            } else {
                events.push(Event::log(source.to_string(), line.to_string()));
            }
        }
        
        events
    }

    fn parse_docker_ps(&self, output: &str, source: &str) -> Vec<Event> {
        let mut events = Vec::new();
        let mut lines = output.lines();
        
        // Skip header line
        if let Some(header) = lines.next() {
            events.push(Event::status(source.to_string(), header.to_string()));
        }
        
        for line in lines {
            if !line.trim().is_empty() {
                let parts: Vec<&str> = line.split_whitespace().collect();
                if parts.len() >= 2 {
                    events.push(Event::result(
                        source.to_string(),
                        serde_json::json!({
                            "container_id": parts.get(0),
                            "image": parts.get(1),
                            "status": parts.get(4),
                            "ports": parts.get(5),
                            "names": parts.get(6),
                        }),
                    ));
                }
            }
        }
        
        events
    }
}

#[async_trait]
impl CliAdapter for DockerAdapter {
    fn name(&self) -> &str {
        &self.name
    }

    fn description(&self) -> &str {
        &self.description
    }

    async fn validate_command(&self, config: &CommandConfig) -> Result<(), Box<dyn std::error::Error>> {
        if !self.is_docker_command(&config.command) {
            return Err("Not a docker command".into());
        }

        let parts: Vec<&str> = config.command.split_whitespace().collect();
        if parts.len() < 2 {
            return Err("Docker subcommand required".into());
        }

        let subcommand = parts[1];
        let valid_subcommands = [
            "build", "run", "ps", "images", "rmi", "rm", "stop", "start", "restart",
            "pull", "push", "exec", "logs", "inspect", "network", "volume", "compose"
        ];

        if !valid_subcommands.contains(&subcommand) {
            return Err(format!("Unsupported docker subcommand: {}", subcommand).into());
        }

        Ok(())
    }

    async fn prepare_command(&self, config: &CommandConfig) -> Result<CommandConfig, Box<dyn std::error::Error>> {
        self.validate_command(config).await?;

        // Add default docker options for better output
        let mut args = config.args.clone();
        
        let parts: Vec<&str> = config.command.split_whitespace().collect();
        if parts.len() > 1 {
            match parts[1] {
                "build" => {
                    if !args.iter().any(|arg| arg == "--progress") {
                        args.push("--progress=plain".to_string());
                    }
                }
                "ps" => {
                    if !args.iter().any(|arg| arg == "--format") {
                        args.push("--format".to_string());
                        args.push("table {{.ID}}\t{{.Image}}\t{{.Status}}\t{{.Ports}}\t{{.Names}}".to_string());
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
            "build" => self.parse_docker_build(output, source),
            "run" => self.parse_docker_run(output, source),
            "pull" => self.parse_docker_pull(output, source),
            "ps" => self.parse_docker_ps(output, source),
            _ => {
                // Generic parsing for other commands
                output
                    .lines()
                    .map(|line| {
                        if line.starts_with("Error") || line.starts_with("error") {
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
            "docker build -t <name> .".to_string(),
            "docker run -d -p 8080:80 <image>".to_string(),
            "docker ps".to_string(),
            "docker ps -a".to_string(),
            "docker images".to_string(),
            "docker pull <image>".to_string(),
            "docker stop <container>".to_string(),
            "docker rm <container>".to_string(),
            "docker logs <container>".to_string(),
            "docker exec -it <container> /bin/bash".to_string(),
        ]
    }

    fn get_command_template(&self) -> CommandConfig {
        CommandConfig {
            name: "docker".to_string(),
            command: "docker".to_string(),
            args: vec!["ps".to_string()],
            working_dir: None,
            env: HashMap::new(),
            use_pty: false,
            timeout: Some(60000), // 1 minute
        }
    }
}

fn extract_docker_progress(line: &str) -> Option<Event> {
    use regex::Regex;
    lazy_static::lazy_static! {
        static ref PROGRESS_REGEX: Regex = Regex::new(r"\[(\d+)/(\d+)\]\s*(\w+)?\s*(.*)").unwrap();
    }
    
    if let Some(caps) = PROGRESS_REGEX.captures(line) {
        let current = caps.get(1)?.as_str().parse::<u64>().ok()?;
        let total = caps.get(2)?.as_str().parse::<u64>().ok()?;
        let action = caps.get(3).map(|m| m.as_str()).unwrap_or("");
        let details = caps.get(4).map(|m| m.as_str()).unwrap_or("");
        
        Some(Event::progress(
            "docker".to_string(),
            current,
            total,
            format!("{} {}", action, details),
        ))
    } else {
        None
    }
}
