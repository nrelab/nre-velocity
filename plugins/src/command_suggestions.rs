use crate::ai::{AIServiceManager, SuggestionContext, CommandSuggestion, AIConfig};
use std::collections::HashMap;
use tracing::{debug, error, info, warn};

pub struct CommandSuggestionEngine {
    ai_service: Option<AIServiceManager>,
    fallback_engine: FallbackSuggestionEngine,
    cache: HashMap<String, Vec<CommandSuggestion>>,
    cache_ttl: std::time::Duration,
}

impl CommandSuggestionEngine {
    pub fn new(ai_config: Option<AIConfig>) -> Self {
        let ai_service = ai_config.and_then(|config| {
            AIServiceManager::new(config).ok()
        });

        Self {
            ai_service,
            fallback_engine: FallbackSuggestionEngine::new(),
            cache: HashMap::new(),
            cache_ttl: std::time::Duration::from_secs(300), // 5 minutes
        }
    }

    pub async fn get_suggestions(&mut self, context: &SuggestionContext) -> Result<Vec<CommandSuggestion>, Box<dyn std::error::Error>> {
        let cache_key = format!("{}:{:?}", context.current_input, context.recent_commands);
        
        // Check cache first
        if let Some(cached) = self.cache.get(&cache_key) {
            debug!("Using cached suggestions for: {}", context.current_input);
            return Ok(cached.clone());
        }

        let suggestions = if let Some(ai_service) = &self.ai_service {
            // Try AI service first
            match ai_service.suggest_commands(context).await {
                Ok(ai_suggestions) => {
                    debug!("Got {} AI suggestions", ai_suggestions.len());
                    
                    // Enhance with fallback suggestions
                    let fallback_suggestions = self.fallback_engine.get_suggestions(context).await?;
                    self.merge_suggestions(ai_suggestions, fallback_suggestions)
                }
                Err(e) => {
                    warn!("AI service failed: {}, using fallback", e);
                    self.fallback_engine.get_suggestions(context).await?
                }
            }
        } else {
            // Use fallback only
            self.fallback_engine.get_suggestions(context).await?
        };

        // Cache the results
        self.cache.insert(cache_key, suggestions.clone());

        Ok(suggestions)
    }

    fn merge_suggestions(&self, mut ai_suggestions: Vec<CommandSuggestion>, fallback_suggestions: Vec<CommandSuggestion>) -> Vec<CommandSuggestion> {
        // Add unique fallback suggestions that aren't already in AI suggestions
        let ai_commands: std::collections::HashSet<String> = ai_suggestions
            .iter()
            .map(|s| s.command.clone())
            .collect();

        for fallback in fallback_suggestions {
            if !ai_commands.contains(&fallback.command) {
                ai_suggestions.push(fallback);
            }
        }

        // Sort by confidence and limit to top 10
        ai_suggestions.sort_by(|a, b| b.confidence.partial_cmp(&a.confidence).unwrap());
        ai_suggestions.truncate(10);
        ai_suggestions
    }

    pub fn clear_cache(&mut self) {
        self.cache.clear();
        debug!("Command suggestion cache cleared");
    }

    pub fn cleanup_expired_cache(&mut self) {
        // In a real implementation, you'd track timestamps and remove expired entries
        // For now, we'll just clear the cache periodically
        if self.cache.len() > 1000 {
            self.clear_cache();
        }
    }
}

pub struct FallbackSuggestionEngine {
    command_patterns: Vec<CommandPattern>,
    recent_commands: Vec<String>,
}

impl FallbackSuggestionEngine {
    pub fn new() -> Self {
        Self {
            command_patterns: Self::load_command_patterns(),
            recent_commands: Vec::new(),
        }
    }

    fn load_command_patterns() -> Vec<CommandPattern> {
        vec![
            // Git patterns
            CommandPattern {
                command: "git".to_string(),
                subcommands: vec![
                    ("status".to_string(), "Show working tree status".to_string(), 0.9),
                    ("add .".to_string(), "Add all changes to staging area".to_string(), 0.8),
                    ("commit -m \"\"".to_string(), "Commit changes with message".to_string(), 0.8),
                    ("push origin".to_string(), "Push to remote repository".to_string(), 0.7),
                    ("pull origin".to_string(), "Pull from remote repository".to_string(), 0.7),
                    ("checkout -b".to_string(), "Create and switch to new branch".to_string(), 0.6),
                    ("log --oneline".to_string(), "Show commit history".to_string(), 0.6),
                    ("diff".to_string(), "Show changes between commits".to_string(), 0.6),
                ],
            },
            // Docker patterns
            CommandPattern {
                command: "docker".to_string(),
                subcommands: vec![
                    ("build -t .".to_string(), "Build Docker image".to_string(), 0.9),
                    ("run -it".to_string(), "Run Docker container interactively".to_string(), 0.8),
                    ("ps".to_string(), "List running containers".to_string(), 0.8),
                    ("ps -a".to_string(), "List all containers".to_string(), 0.7),
                    ("images".to_string(), "List Docker images".to_string(), 0.7),
                    ("stop".to_string(), "Stop running container".to_string(), 0.6),
                    ("rm".to_string(), "Remove container".to_string(), 0.6),
                    ("rmi".to_string(), "Remove image".to_string(), 0.6),
                ],
            },
            // Cargo patterns
            CommandPattern {
                command: "cargo".to_string(),
                subcommands: vec![
                    ("build".to_string(), "Build the project".to_string(), 0.9),
                    ("run".to_string(), "Run the project".to_string(), 0.9),
                    ("test".to_string(), "Run tests".to_string(), 0.8),
                    ("check".to_string(), "Check the project without building".to_string(), 0.7),
                    ("clean".to_string(), "Clean build artifacts".to_string(), 0.6),
                    ("doc".to_string(), "Generate documentation".to_string(), 0.6),
                    ("clippy".to_string(), "Run Clippy lints".to_string(), 0.6),
                ],
            },
            // File system patterns
            CommandPattern {
                command: "ls".to_string(),
                subcommands: vec![
                    ("-la".to_string(), "List all files with details".to_string(), 0.9),
                    ("-l".to_string(), "List files with details".to_string(), 0.8),
                    ("-a".to_string(), "List all files including hidden".to_string(), 0.7),
                ],
            },
            // Process patterns
            CommandPattern {
                command: "ps".to_string(),
                subcommands: vec![
                    ("aux".to_string(), "List all running processes".to_string(), 0.9),
                    ("-ef".to_string(), "List all processes in full format".to_string(), 0.8),
                ],
            },
            // Network patterns
            CommandPattern {
                command: "curl".to_string(),
                subcommands: vec![
                    ("-I".to_string(), "Show response headers only".to_string(), 0.8),
                    ("-X GET".to_string(), "Send GET request".to_string(), 0.7),
                    ("-X POST".to_string(), "Send POST request".to_string(), 0.7),
                ],
            },
        ]
    }

    pub async fn get_suggestions(&mut self, context: &SuggestionContext) -> Result<Vec<CommandSuggestion>, Box<dyn std::error::Error>> {
        let mut suggestions = Vec::new();

        // Update recent commands
        self.update_recent_commands(&context.recent_commands);

        // Get pattern-based suggestions
        suggestions.extend(self.get_pattern_suggestions(&context.current_input));

        // Get history-based suggestions
        suggestions.extend(self.get_history_suggestions(&context.current_input));

        // Get context-aware suggestions
        suggestions.extend(self.get_context_suggestions(context));

        // Sort by confidence and limit
        suggestions.sort_by(|a, b| b.confidence.partial_cmp(&a.confidence).unwrap());
        suggestions.truncate(10);

        Ok(suggestions)
    }

    fn get_pattern_suggestions(&self, input: &str) -> Vec<CommandSuggestion> {
        let mut suggestions = Vec::new();
        let input_lower = input.to_lowercase();

        for pattern in &self.command_patterns {
            if pattern.command.to_lowercase().contains(&input_lower) || input_lower.contains(&pattern.command.to_lowercase()) {
                for (subcommand, description, confidence) in &pattern.subcommands {
                    let full_command = format!("{} {}", pattern.command, subcommand);
                    
                    suggestions.push(CommandSuggestion {
                        command: full_command.clone(),
                        description: description.clone(),
                        confidence: *confidence,
                        reasoning: Some(format!("Pattern match for {}", pattern.command)),
                        estimated_time: self.estimate_time(&full_command),
                    });
                }
            }
        }

        suggestions
    }

    fn get_history_suggestions(&self, input: &str) -> Vec<CommandSuggestion> {
        let mut suggestions = Vec::new();
        let input_lower = input.to_lowercase();

        for recent_command in &self.recent_commands {
            if recent_command.to_lowercase().contains(&input_lower) {
                suggestions.push(CommandSuggestion {
                    command: recent_command.clone(),
                    description: "Recently used command".to_string(),
                    confidence: 0.7,
                    reasoning: Some("From command history".to_string()),
                    estimated_time: self.estimate_time(recent_command),
                });
            }
        }

        suggestions
    }

    fn get_context_suggestions(&self, context: &SuggestionContext) -> Vec<CommandSuggestion> {
        let mut suggestions = Vec::new();

        // Working directory-based suggestions
        if let Some(dir) = &context.working_directory {
            if dir.contains("git") || std::path::Path::new(dir).join(".git").exists() {
                suggestions.push(CommandSuggestion {
                    command: "git status".to_string(),
                    description: "Check git repository status".to_string(),
                    confidence: 0.8,
                    reasoning: Some("Git repository detected".to_string()),
                    estimated_time: Some(5),
                });
            }

            if dir.contains("src") || dir.contains("Cargo.toml") {
                suggestions.push(CommandSuggestion {
                    command: "cargo build".to_string(),
                    description: "Build Rust project".to_string(),
                    confidence: 0.8,
                    reasoning: Some("Rust project detected".to_string()),
                    estimated_time: Some(30),
                });
            }
        }

        // Environment-based suggestions
        if context.environment.contains_key("DOCKER_HOST") {
            suggestions.push(CommandSuggestion {
                command: "docker ps".to_string(),
                description: "List Docker containers".to_string(),
                confidence: 0.7,
                reasoning: Some("Docker environment detected".to_string()),
                estimated_time: Some(5),
            });
        }

        suggestions
    }

    fn update_recent_commands(&mut self, recent_commands: &[String]) {
        // Keep only the last 50 commands
        self.recent_commands = recent_commands.iter()
            .rev()
            .take(50)
            .cloned()
            .collect();
    }

    fn estimate_time(&self, command: &str) -> Option<u64> {
        // Simple time estimation based on command type
        if command.contains("build") {
            Some(60)
        } else if command.contains("test") {
            Some(30)
        } else if command.contains("push") || command.contains("pull") {
            Some(45)
        } else if command.contains("install") {
            Some(120)
        } else {
            Some(10)
        }
    }
}

#[derive(Debug, Clone)]
struct CommandPattern {
    command: String,
    subcommands: Vec<(String, String, f32)>, // (subcommand, description, confidence)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn test_fallback_suggestions() {
        let mut engine = FallbackSuggestionEngine::new();
        
        let context = SuggestionContext {
            current_input: "git".to_string(),
            recent_commands: vec![],
            working_directory: None,
            environment: HashMap::new(),
            user_preferences: HashMap::new(),
        };

        let suggestions = engine.get_suggestions(&context).await.unwrap();
        assert!(!suggestions.is_empty());
        
        // Should have git-related suggestions
        assert!(suggestions.iter().any(|s| s.command.starts_with("git")));
    }

    #[tokio::test]
    async fn test_suggestion_engine_without_ai() {
        let mut engine = CommandSuggestionEngine::new(None);
        
        let context = SuggestionContext {
            current_input: "docker".to_string(),
            recent_commands: vec![],
            working_directory: None,
            environment: HashMap::new(),
            user_preferences: HashMap::new(),
        };

        let suggestions = engine.get_suggestions(&context).await.unwrap();
        assert!(!suggestions.is_empty());
        
        // Should have docker-related suggestions
        assert!(suggestions.iter().any(|s| s.command.starts_with("docker")));
    }

    #[tokio::test]
    async fn test_context_aware_suggestions() {
        let mut engine = FallbackSuggestionEngine::new();
        
        let mut environment = HashMap::new();
        environment.insert("DOCKER_HOST".to_string(), "unix:///var/run/docker.sock".to_string());
        
        let context = SuggestionContext {
            current_input: "".to_string(),
            recent_commands: vec![],
            working_directory: Some("/project".to_string()),
            environment,
            user_preferences: HashMap::new(),
        };

        let suggestions = engine.get_suggestions(&context).await.unwrap();
        
        // Should suggest docker commands due to environment
        assert!(suggestions.iter().any(|s| s.command.contains("docker")));
    }
}
