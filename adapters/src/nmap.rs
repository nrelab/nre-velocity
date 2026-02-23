use crate::{CliAdapter, CommandConfig};
use async_trait::async_trait;
use engine::event::Event;
use std::collections::HashMap;

pub struct NmapAdapter {
    name: String,
    description: String,
}

impl NmapAdapter {
    pub fn new() -> Self {
        Self {
            name: "nmap".to_string(),
            description: "Network discovery and security scanning adapter".to_string(),
        }
    }

    fn is_nmap_command(&self, command: &str) -> bool {
        command.starts_with("nmap ") || command == "nmap"
    }

    fn parse_nmap_scan(&self, output: &str, source: &str) -> Vec<Event> {
        let mut events = Vec::new();
        let mut scan_state = "starting";
        
        for line in output.lines() {
            let line = line.trim();
            
            if line.starts_with("Starting Nmap") {
                events.push(Event::status(source.to_string(), line.to_string()));
                scan_state = "scanning";
            } else if line.starts_with("Nmap scan report for") {
                events.push(Event::status(source.to_string(), line.to_string()));
            } else if line.starts_with("Host is up") {
                events.push(Event::result(
                    source.to_string(),
                    serde_json::json!({
                        "host_status": "up",
                        "details": line
                    }),
                ));
            } else if line.starts_with("PORT") && line.contains("STATE") {
                events.push(Event::status(source.to_string(), "Port scan results".to_string()));
            } else if line.contains("/tcp") || line.contains("/udp") {
                if let Some(port_info) = parse_port_line(line) {
                    events.push(Event::result(source.to_string(), port_info));
                }
            } else if line.starts_with("Nmap done:") {
                events.push(Event::result(
                    source.to_string(),
                    serde_json::json!({
                        "scan_complete": true,
                        "summary": line
                    }),
                ));
                scan_state = "completed";
            } else if line.contains("timed out") || line.contains("failed") {
                events.push(Event::error(source.to_string(), line.to_string()));
            } else if scan_state == "scanning" {
                // Progress indication during scan
                events.push(Event::log(source.to_string(), line.to_string()));
            }
        }
        
        events
    }

    fn parse_nmap_service_detection(&self, output: &str, source: &str) -> Vec<Event> {
        let mut events = Vec::new();
        
        for line in output.lines() {
            let line = line.trim();
            
            if line.starts_with("SERVICE SCAN") {
                events.push(Event::status(source.to_string(), line.to_string()));
            } else if line.contains("Discovered open port") {
                events.push(Event::result(
                    source.to_string(),
                    serde_json::json!({
                        "discovered_port": line
                    }),
                ));
            } else if line.starts_with("SERVICE INFO") {
                events.push(Event::result(
                    source.to_string(),
                    serde_json::json!({
                        "service_info": line
                    }),
                ));
            } else {
                events.push(Event::log(source.to_string(), line.to_string()));
            }
        }
        
        events
    }

    fn parse_nmap_script_scan(&self, output: &str, source: &str) -> Vec<Event> {
        let mut events = Vec::new();
        
        for line in output.lines() {
            let line = line.trim();
            
            if line.starts_with("NSE:") {
                events.push(Event::status(source.to_string(), line.to_string()));
            } else if line.contains("|") && (line.contains("vuln") || line.contains("script")) {
                events.push(Event::result(
                    source.to_string(),
                    serde_json::json!({
                        "script_result": line
                    }),
                ));
            } else if line.starts_with("Nmap done:") {
                events.push(Event::result(
                    source.to_string(),
                    serde_json::json!({
                        "scan_complete": true,
                        "summary": line
                    }),
                ));
            } else {
                events.push(Event::log(source.to_string(), line.to_string()));
            }
        }
        
        events
    }
}

#[async_trait]
impl CliAdapter for NmapAdapter {
    fn name(&self) -> &str {
        &self.name
    }

    fn description(&self) -> &str {
        &self.description
    }

    async fn validate_command(&self, config: &CommandConfig) -> Result<(), Box<dyn std::error::Error>> {
        if !self.is_nmap_command(&config.command) {
            return Err("Not an nmap command".into());
        }

        // Validate nmap options
        let args = &config.args;
        
        // Check for target specification
        if !args.iter().any(|arg| !arg.starts_with('-')) {
            return Err("Target specification required".into());
        }

        // Validate common options
        let valid_options = [
            "-sS", "-sT", "-sA", "-sW", "-sM", "-sU", "-sN", "-sF", "-sX",
            "-p", "-F", "-O", "-sV", "-sC", "--script", "-A", "-T", "-v",
            "-iL", "-oA", "-oN", "-oX", "-oG", "-oS", "--reason", "--open"
        ];

        for arg in args {
            if arg.starts_with('-') && !valid_options.iter().any(|opt| arg.starts_with(opt)) {
                return Err(format!("Unsupported nmap option: {}", arg).into());
            }
        }

        Ok(())
    }

    async fn prepare_command(&self, config: &CommandConfig) -> Result<CommandConfig, Box<dyn std::error::Error>> {
        self.validate_command(config).await?;

        // Add default nmap options for better output
        let mut args = config.args.clone();
        
        // Ensure we have output format for parsing
        if !args.iter().any(|arg| arg.starts_with("-o")) {
            args.push("-oN".to_string());
            args.push("-".to_string()); // Output to stdout
        }
        
        // Add verbosity for better progress tracking
        if !args.iter().any(|arg| arg == "-v" || arg == "-vv") {
            args.push("-v".to_string());
        }

        Ok(CommandConfig {
            args,
            ..config.clone()
        })
    }

    async fn parse_output(&self, output: &str, source: &str) -> Vec<Event> {
        let args = source.split_whitespace().collect::<Vec<_>>();
        
        // Determine scan type based on arguments
        let scan_type = if args.iter().any(|&arg| arg == "-sV" || arg == "-sC" || arg == "-A") {
            "service_detection"
        } else if args.iter().any(|&arg| arg.starts_with("--script")) {
            "script_scan"
        } else {
            "basic_scan"
        };

        match scan_type {
            "service_detection" => self.parse_nmap_service_detection(output, source),
            "script_scan" => self.parse_nmap_script_scan(output, source),
            _ => self.parse_nmap_scan(output, source),
        }
    }

    fn get_suggested_commands(&self) -> Vec<String> {
        vec![
            "nmap -sS -p 1-1000 <target>".to_string(),
            "nmap -sV -sC <target>".to_string(),
            "nmap -A <target>".to_string(),
            "nmap -p- <target>".to_string(),
            "nmap -sU <target>".to_string(),
            "nmap -T4 -A -v <target>".to_string(),
            "nmap --script vuln <target>".to_string(),
            "nmap -iL targets.txt".to_string(),
            "nmap -oA scan_results <target>".to_string(),
            "nmap -sS -p 22,80,443,8080 <target>".to_string(),
        ]
    }

    fn get_command_template(&self) -> CommandConfig {
        CommandConfig {
            name: "nmap".to_string(),
            command: "nmap".to_string(),
            args: vec!["-sS".to_string(), "-p".to_string(), "1-1000".to_string(), "127.0.0.1".to_string()],
            working_dir: None,
            env: HashMap::new(),
            use_pty: false,
            timeout: Some(300000), // 5 minutes
        }
    }
}

fn parse_port_line(line: &str) -> Option<serde_json::Value> {
    use regex::Regex;
    lazy_static::lazy_static! {
        static ref PORT_REGEX: Regex = Regex::new(r"^(\d+)/(\w+)\s+(\w+)\s+(.*)$").unwrap();
    }
    
    if let Some(caps) = PORT_REGEX.captures(line) {
        let port = caps.get(1)?.as_str();
        let protocol = caps.get(2)?.as_str();
        let state = caps.get(3)?.as_str();
        let service = caps.get(4)?.as_str();
        
        Some(serde_json::json!({
            "port": port,
            "protocol": protocol,
            "state": state,
            "service": service,
            "open": state == "open"
        }))
    } else {
        None
    }
}
