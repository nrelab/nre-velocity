use crate::event::{Event, EventType};
use regex::Regex;
use serde_json::Value;
use std::collections::HashMap;

pub trait OutputParser: Send + Sync {
    fn parse_line(&self, line: &str, source: &str) -> Vec<Event>;
    fn parse_chunk(&self, chunk: &str, source: &str) -> Vec<Event>;
    fn get_name(&self) -> &str;
}

pub struct GenericParser;

impl OutputParser for GenericParser {
    fn parse_line(&self, line: &str, source: &str) -> Vec<Event> {
        vec![Event::log(source.to_string(), line.to_string())]
    }

    fn parse_chunk(&self, chunk: &str, source: &str) -> Vec<Event> {
        chunk
            .lines()
            .flat_map(|line| self.parse_line(line, source))
            .collect()
    }

    fn get_name(&self) -> &str {
        "generic"
    }
}

pub struct GitParser {
    status_regex: Regex,
    progress_regex: Regex,
    error_regex: Regex,
}

impl GitParser {
    pub fn new() -> Self {
        Self {
            status_regex: Regex::new(r"^(?:On branch|Your branch|nothing to commit|Changes not staged)").unwrap(),
            progress_regex: Regex::new(r"^(?:Enumerating objects|Counting objects|Compressing objects|Writing objects|Receiving objects)\s*:?\s*(\d+)%?").unwrap(),
            error_regex: Regex::new(r"^(?:error|fatal|warning):\s*").unwrap(),
        }
    }
}

impl OutputParser for GitParser {
    fn parse_line(&self, line: &str, source: &str) -> Vec<Event> {
        let line = line.trim();
        
        if let Some(caps) = self.progress_regex.captures(line) {
            let percentage = caps.get(1).unwrap().as_str().parse::<u64>().unwrap_or(0);
            vec![Event::progress(
                source.to_string(),
                percentage,
                100,
                line.to_string(),
            )]
        } else if self.error_regex.is_match(line) {
            vec![Event::error(source.to_string(), line.to_string())]
        } else if self.status_regex.is_match(line) {
            vec![Event::status(source.to_string(), line.to_string())]
        } else {
            vec![Event::log(source.to_string(), line.to_string())]
        }
    }

    fn parse_chunk(&self, chunk: &str, source: &str) -> Vec<Event> {
        chunk
            .lines()
            .flat_map(|line| self.parse_line(line, source))
            .collect()
    }

    fn get_name(&self) -> &str {
        "git"
    }
}

pub struct DockerParser {
    progress_regex: Regex,
    error_regex: Regex,
    layer_regex: Regex,
}

impl DockerParser {
    pub fn new() -> Self {
        Self {
            progress_regex: Regex::new(r"\[(\d+)/(\d+)\]\s*(\w+)?\s*(.*)").unwrap(),
            error_regex: Regex::new(r"^(ERROR|error):\s*").unwrap(),
            layer_regex: Regex::new(r"Step\s*(\d+)/\d+\s*:\s*(.*)").unwrap(),
        }
    }
}

impl OutputParser for DockerParser {
    fn parse_line(&self, line: &str, source: &str) -> Vec<Event> {
        let line = line.trim();
        
        if let Some(caps) = self.progress_regex.captures(line) {
            let current = caps.get(1).unwrap().as_str().parse::<u64>().unwrap_or(0);
            let total = caps.get(2).unwrap().as_str().parse::<u64>().unwrap_or(0);
            let action = caps.get(3).map(|m| m.as_str()).unwrap_or("");
            let details = caps.get(4).map(|m| m.as_str()).unwrap_or("");
            
            vec![Event::progress(
                source.to_string(),
                current,
                total,
                format!("{} {}", action, details),
            )]
        } else if let Some(caps) = self.layer_regex.captures(line) {
            let step = caps.get(1).unwrap().as_str();
            let instruction = caps.get(2).unwrap().as_str();
            vec![Event::status(
                source.to_string(),
                format!("Step {}: {}", step, instruction),
            )]
        } else if self.error_regex.is_match(line) {
            vec![Event::error(source.to_string(), line.to_string())]
        } else {
            vec![Event::log(source.to_string(), line.to_string())]
        }
    }

    fn parse_chunk(&self, chunk: &str, source: &str) -> Vec<Event> {
        chunk
            .lines()
            .flat_map(|line| self.parse_line(line, source))
            .collect()
    }

    fn get_name(&self) -> &str {
        "docker"
    }
}

pub struct CargoParser {
    compiling_regex: Regex,
    error_regex: Regex,
    warning_regex: Regex,
    test_regex: Regex,
}

impl CargoParser {
    pub fn new() -> Self {
        Self {
            compiling_regex: Regex::new(r"^\s*Compiling\s+(\S+)\s+v(\S+)").unwrap(),
            error_regex: Regex::new(r"^(?:error\[E\d+\]|error\[.*?\]):?\s*").unwrap(),
            warning_regex: Regex::new(r"^(?:warning\[.*?\]|warning):?\s*").unwrap(),
            test_regex: Regex::new(r"^\s*test\s+(\S+)\s+\.\.\.\s*(\w+)").unwrap(),
        }
    }
}

impl OutputParser for CargoParser {
    fn parse_line(&self, line: &str, source: &str) -> Vec<Event> {
        let line = line.trim();
        
        if let Some(caps) = self.compiling_regex.captures(line) {
            let crate_name = caps.get(1).unwrap().as_str();
            let version = caps.get(2).unwrap().as_str();
            vec![Event::status(
                source.to_string(),
                format!("Compiling {} v{}", crate_name, version),
            )]
        } else if let Some(caps) = self.test_regex.captures(line) {
            let test_name = caps.get(1).unwrap().as_str();
            let result = caps.get(2).unwrap().as_str();
            vec![Event::result(
                source.to_string(),
                serde_json::json!({
                    "test": test_name,
                    "result": result
                }),
            )]
        } else if self.error_regex.is_match(line) {
            vec![Event::error(source.to_string(), line.to_string())]
        } else if self.warning_regex.is_match(line) {
            vec![Event::log(source.to_string(), line.to_string())]
        } else {
            vec![Event::log(source.to_string(), line.to_string())]
        }
    }

    fn parse_chunk(&self, chunk: &str, source: &str) -> Vec<Event> {
        chunk
            .lines()
            .flat_map(|line| self.parse_line(line, source))
            .collect()
    }

    fn get_name(&self) -> &str {
        "cargo"
    }
}

pub struct ParserRegistry {
    parsers: HashMap<String, Box<dyn OutputParser>>,
    command_mapping: HashMap<String, String>,
}

impl ParserRegistry {
    pub fn new() -> Self {
        let mut registry = Self {
            parsers: HashMap::new(),
            command_mapping: HashMap::new(),
        };

        // Register built-in parsers
        registry.register_parser(Box::new(GenericParser));
        registry.register_parser(Box::new(GitParser::new()));
        registry.register_parser(Box::new(DockerParser::new()));
        registry.register_parser(Box::new(CargoParser::new()));

        // Map commands to parsers
        registry.map_command("git", "git");
        registry.map_command("docker", "docker");
        registry.map_command("cargo", "cargo");

        registry
    }

    pub fn register_parser(&mut self, parser: Box<dyn OutputParser>) {
        let name = parser.get_name().to_string();
        self.parsers.insert(name, parser);
    }

    pub fn map_command(&mut self, command: &str, parser_name: &str) {
        self.command_mapping.insert(command.to_string(), parser_name.to_string());
    }

    pub fn get_parser(&self, command: &str) -> &dyn OutputParser {
        let parser_name = self.command_mapping
            .get(command)
            .unwrap_or(&"generic".to_string());
        
        self.parsers
            .get(parser_name)
            .map(|p| p.as_ref())
            .unwrap_or_else(|| self.parsers.get("generic").unwrap().as_ref())
    }

    pub fn parse_line(&self, line: &str, source: &str) -> Vec<Event> {
        let command = source.split_whitespace().next().unwrap_or(source);
        let parser = self.get_parser(command);
        parser.parse_line(line, source)
    }

    pub fn parse_chunk(&self, chunk: &str, source: &str) -> Vec<Event> {
        let command = source.split_whitespace().next().unwrap_or(source);
        let parser = self.get_parser(command);
        parser.parse_chunk(chunk, source)
    }
}

impl Default for ParserRegistry {
    fn default() -> Self {
        Self::new()
    }
}
