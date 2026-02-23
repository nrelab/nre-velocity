# 🧩 NRE Velocity Plugin SDK

Build powerful extensions for **NRE Velocity** — the high-speed execution layer for any CLI.

The Plugin SDK enables developers to integrate:
- New CLI tools (Adapters)
- Output parsers (Structured event extraction)
- AI providers (LLM + local models)
- Distributed execution agents
- Security and automation workflows

> Extend the operating system for CLI execution.

## 🚀 Quick Start

### Installation

```bash
# Add NRE Velocity as a dependency
cargo add nre-velocity

# For plugin development
cargo add nre-velocity --features plugin-sdk
```

### Basic Plugin Structure

```rust
use nre_velocity::plugin_sdk::*;
use async_trait::async_trait;

// Plugin manifest (plugin.toml)
[plugin]
name = "my-tool"
version = "1.0.0"
author = "Your Name"
description = "My custom CLI tool adapter"

[adapter]
binary = "mytool"
requires_pty = false

[permissions]
network = true
filesystem = false
execution = true
```

## 📦 SDK Components

### Adapters - CLI Tool Integration

Create adapters for any CLI tool using the `create_adapter()` API:

```rust
use nre_velocity::plugin_sdk::*;

pub fn create_adapter(name: &str, config: AdapterConfig) -> Box<dyn CliAdapter> {
    Box::new(MyToolAdapter::new(name, config))
}

pub struct MyToolAdapter {
    name: String,
    config: AdapterConfig,
}

#[async_trait]
impl CliAdapter for MyToolAdapter {
    async fn validate_command(&self, config: &CommandConfig) -> ValidationResult {
        // Validate command syntax
        match config.command.as_str() {
            "mytool" => ValidationResult::Valid,
            cmd => ValidationResult::Invalid(format!("Unsupported: {}", cmd)),
        }
    }

    async fn prepare_command(&self, config: &CommandConfig) -> Result<CommandConfig, Box<dyn std::error::Error>> {
        // Enhance command before execution
        let mut prepared = config.clone();
        prepared.args.push("--verbose".to_string());
        Ok(prepared)
    }

    async fn parse_output(&self, output: &str, config: &CommandConfig) -> Vec<Event> {
        // Convert output to structured events
        let mut events = Vec::new();
        for line in output.lines() {
            if line.starts_with("ERROR:") {
                events.push(Event::error(config.job_id.clone(), line[6..].to_string()));
            } else {
                events.push(Event::log(config.job_id.clone(), line.to_string()));
            }
        }
        events
    }
}
```

### Parsers - Output Structure Extraction

Create custom parsers for structured data extraction:

```rust
use nre_velocity::plugin_sdk::*;

pub fn create_parser(name: &str, patterns: Vec<ParsePattern>) -> Box<dyn OutputParser> {
    Box::new(MyCustomParser::new(name, patterns))
}

#[derive(Debug, Clone)]
pub struct ParsePattern {
    pub name: String,
    pub regex: String,
    pub event_type: EventType,
    pub field_mapping: HashMap<String, String>,
}

pub struct MyCustomParser {
    name: String,
    patterns: Vec<(Regex, ParsePattern)>,
}

impl OutputParser for MyCustomParser {
    fn parse(&self, output: &str, context: &ParseContext) -> Vec<Event> {
        let mut events = Vec::new();
        
        for (regex, pattern) in &self.patterns {
            for captures in regex.captures_iter(output) {
                let event = match pattern.event_type {
                    EventType::Metric => Event::metric(
                        context.job_id.clone(),
                        captures.name("metric_name").unwrap().as_str().to_string(),
                        captures.name("value").unwrap().as_str().parse().unwrap_or(0.0),
                    ),
                    EventType::Status => Event::status(
                        context.job_id.clone(),
                        captures.name("status").unwrap().as_str().to_string(),
                    ),
                    _ => Event::log(context.job_id.clone(), captures.name("message").unwrap().as_str().to_string()),
                };
                events.push(event);
            }
        }
        events
    }
}
```

### AI Providers - Intelligence Integration

Create custom AI providers for different services:

```rust
use nre_velocity::plugin_sdk::*;

pub fn create_ai_provider(provider_type: AIProviderType, config: AIProviderConfig) -> Box<dyn AIService> {
    match provider_type {
        AIProviderType::OpenAI => Box::new(OpenAIProvider::new(config)),
        AIProviderType::Anthropic => Box::new(AnthropicProvider::new(config)),
        AIProviderType::LocalLLM => Box::new(LocalLLMProvider::new(config)),
        AIProviderType::Custom => Box::new(CustomAIProvider::new(config)),
    }
}

pub struct CustomAIProvider {
    config: AIProviderConfig,
    client: reqwest::Client,
}

#[async_trait]
impl AIService for CustomAIProvider {
    async fn suggest_commands(&self, context: &SuggestionContext) -> Result<Vec<CommandSuggestion>, Box<dyn std::error::Error>> {
        let prompt = self.build_suggestion_prompt(context);
        let response = self.call_ai_api(prompt).await?;
        self.parse_suggestions(&response)
    }

    async fn summarize_output(&self, output: &str, context: &SummarizationContext) -> Result<String, Box<dyn std::error::Error>> {
        let prompt = format!("Summarize CLI output:\n\n{}", output);
        let response = self.call_ai_api(prompt).await?;
        Ok(response.content)
    }

    async fn diagnose_error(&self, error: &str, context: &ErrorContext) -> Result<ErrorDiagnosis, Box<dyn std::error::Error>> {
        let prompt = format!("Diagnose CLI error:\n\nCommand: {}\nError: {}", context.command, error);
        let response = self.call_ai_api(prompt).await?;
        self.parse_diagnosis(&response)
    }
}
```

## 🔌 Plugin Package Convention

All plugins must follow the naming convention:

```
nre-velocity-plugin-{name}
```

### Examples

- `nre-velocity-plugin-git`
- `nre-velocity-plugin-kubernetes`
- `nre-velocity-plugin-nmap`
- `nre-velocity-plugin-docker`
- `nre-velocity-plugin-openai`
- `nre-velocity-plugin-ollama`

### Plugin Structure

```
nre-velocity-plugin-mytool/
├── Cargo.toml
├── plugin.toml
├── src/
│   ├── lib.rs
│   ├── adapter.rs
│   └── parser.rs
└── README.md
```

## 📋 Plugin Manifest Specification

Every plugin must include a `plugin.toml` file:

```toml
[plugin]
name = "kubernetes"
version = "1.0.0"
author = "NRE LAB"
description = "Kubernetes CLI adapter for NRE Velocity"
repository = "https://github.com/nre-lab/nre-velocity-plugin-kubernetes"
license = "MIT"

[adapter]
binary = "kubectl"
requires_pty = false
default_args = ["--output=json"]
timeout_seconds = 300

[dependencies]
nre-velocity = "0.1"
tokio = "1.0"
serde = "1.0"

[permissions]
network = true          # Can make network requests
filesystem = false      # Cannot access filesystem
execution = true        # Can execute commands
system_info = false     # Cannot access system information

[ai]
suggestions = true      # Provides command suggestions
summarization = false   # Does not provide output summarization
diagnosis = true        # Provides error diagnosis

[compatibility]
nre_velocity_min = "0.1.0"
nre_velocity_max = "0.2.0"
platforms = ["linux", "macos", "windows"]
```

## 🌐 Distributed Execution (Velocity Grid)

Create distributed execution agents for Velocity Grid:

```rust
use nre_velocity::grid::*;

pub fn create_grid_agent(config: GridAgentConfig) -> Box<dyn GridAgent> {
    Box::new(MyGridAgent::new(config))
}

pub struct MyGridAgent {
    id: String,
    capabilities: Vec<String>,
    endpoint: String,
}

#[async_trait]
impl GridAgent for MyGridAgent {
    async fn execute_job(&self, job: DistributedJob) -> Result<JobResult, Box<dyn std::error::Error>> {
        // Execute job on remote agent
        let result = self.send_to_agent(&job).await?;
        Ok(result)
    }

    async fn get_status(&self) -> AgentStatus {
        // Return agent status
        AgentStatus {
            id: self.id.clone(),
            capabilities: self.capabilities.clone(),
            load: self.get_current_load().await,
            available: self.is_available().await,
        }
    }
}
```

## 🛡️ Security Automation (Velocity ThreatOps)

Create security testing modules for ThreatOps:

```rust
use nre_velocity::threatops::*;

pub fn create_threat_module(config: ThreatModuleConfig) -> Box<dyn ThreatModule> {
    Box::new(MyThreatModule::new(config))
}

pub struct MyThreatModule {
    scanner: VulnerabilityScanner,
    exploit_generator: ExploitGenerator,
}

#[async_trait]
impl ThreatModule for MyThreatModule {
    async fn scan_target(&self, target: &SecurityTarget) -> Result<SecurityAssessment, Box<dyn std::error::Error>> {
        // Perform security scanning
        let vulnerabilities = self.scanner.scan(target).await?;
        let assessment = SecurityAssessment {
            target: target.clone(),
            vulnerabilities,
            risk_score: self.calculate_risk(&vulnerabilities).await,
        };
        Ok(assessment)
    }

    async fn generate_exploit(&self, vulnerability: &Vulnerability) -> Result<Exploit, Box<dyn std::error::Error>> {
        // Generate ethical exploit
        self.exploit_generator.generate(vulnerability).await
    }
}
```

## 🧠 AI Integration (Velocity AI)

Create AI-powered automation modules:

```rust
use nre_velocity::ai::*;

pub fn create_ai_operator(config: OperatorConfig) -> Box<dyn AIOperator> {
    Box::new(MyAIOperator::new(config))
}

pub struct MyAIOperator {
    ai_core: Box<dyn AIService>,
    knowledge_base: KnowledgeBase,
}

#[async_trait]
impl AIOperator for MyAIOperator {
    async fn autonomous_session(&mut self, goal: &str) -> Result<SessionReport, Box<dyn std::error::Error>> {
        // Create execution plan
        let plan = self.ai_core.create_plan(goal).await?;
        
        // Execute plan with learning
        let mut report = SessionReport::new();
        for step in plan.steps {
            let result = self.execute_step(&step).await?;
            self.learn_from_result(&step, &result).await;
            report.add_step_result(step.id, result);
        }
        
        Ok(report)
    }
}
```

## 📚 Advanced Examples

### Multi-Tool Adapter

```rust
pub struct DevOpsAdapter {
    tools: HashMap<String, ToolConfig>,
}

impl DevOpsAdapter {
    pub fn new() -> Self {
        let mut tools = HashMap::new();
        tools.insert("kubectl".to_string(), ToolConfig::new("kubectl"));
        tools.insert("docker".to_string(), ToolConfig::new("docker"));
        tools.insert("helm".to_string(), ToolConfig::new("helm"));
        
        Self { tools }
    }
}

#[async_trait]
impl CliAdapter for DevOpsAdapter {
    async fn validate_command(&self, config: &CommandConfig) -> ValidationResult {
        if self.tools.contains_key(&config.command) {
            ValidationResult::Valid
        } else {
            ValidationResult::Invalid(format!("Unsupported tool: {}", config.command))
        }
    }

    async fn parse_output(&self, output: &str, config: &CommandConfig) -> Vec<Event> {
        match config.command.as_str() {
            "kubectl" => self.parse_kubectl_output(output, config).await,
            "docker" => self.parse_docker_output(output, config).await,
            "helm" => self.parse_helm_output(output, config).await,
            _ => vec![Event::log(config.job_id.clone(), output.to_string())],
        }
    }
}
```

### Real-time Event Processing

```rust
pub struct StreamingParser {
    buffer: String,
    patterns: Vec<ParsePattern>,
}

impl StreamingParser {
    pub fn new(patterns: Vec<ParsePattern>) -> Self {
        Self {
            buffer: String::new(),
            patterns,
        }
    }

    pub fn process_stream(&mut self, chunk: &str, context: &ParseContext) -> Vec<Event> {
        self.buffer.push_str(chunk);
        let mut events = Vec::new();
        
        while let Some(newline_pos) = self.buffer.find('\n') {
            let line = self.buffer[..newline_pos].to_string();
            self.buffer.drain(..=newline_pos);
            
            events.extend(self.parse_line(&line, context));
        }
        
        events
    }
}
```

## 🔧 Development Tools

### Plugin Development CLI

```bash
# Create new plugin
nre-velocity plugin create my-tool --type adapter

# Test plugin locally
nre-velocity plugin test ./my-plugin

# Publish to registry
nre-velocity plugin publish ./my-plugin

# List available plugins
nre-velocity plugin list

# Install plugin
nre-velocity plugin install nre-velocity-plugin-kubernetes
```

### Debugging Support

```rust
#[cfg(debug_assertions)]
impl MyAdapter {
    pub fn enable_debug_logging(&mut self) {
        // Enable detailed logging for debugging
        tracing::info!("Debug logging enabled for {}", self.name);
    }
}
```

## 📖 Reference Documentation

### Core Types

- `CliAdapter` - Interface for CLI tool adapters
- `OutputParser` - Interface for output parsers
- `AIService` - Interface for AI providers
- `GridAgent` - Interface for distributed execution agents
- `ThreatModule` - Interface for security modules

### Event System

- `Event` - Core event type
- `EventType` - Event type enumeration
- `EventBus` - Event distribution system

### Configuration

- `AdapterConfig` - Adapter configuration
- `AIProviderConfig` - AI provider configuration
- `PluginConfig` - Plugin configuration

## 🤝 Contributing

1. Fork the repository
2. Create a feature branch
3. Implement your plugin
4. Add tests and documentation
5. Submit a pull request

## 📄 License

Plugin SDK is licensed under the MIT License. See LICENSE for details.

---

**Extend the operating system for CLI execution.** 🚀

Built with ❤️ by NRE LAB
