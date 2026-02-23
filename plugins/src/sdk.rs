//! NRE Velocity Plugin SDK
//! 
//! The official SDK for building NRE Velocity plugins.
//! Provides APIs for adapters, parsers, AI providers, and distributed execution.

pub mod adapter;
pub mod parser;
pub mod ai;
pub mod grid;
pub mod threatops;
pub mod manifest;

pub use adapter::*;
pub use parser::*;
pub use ai::*;
pub use grid::*;
pub use threatops::*;
pub use manifest::*;

use async_trait::async_trait;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use uuid::Uuid;

// Core SDK Functions with idiomatic Rust naming

/// Create a new CLI adapter for integrating external tools
pub fn create_adapter(name: &str, config: AdapterConfig) -> Box<dyn CliAdapter> {
    Box::new(adapter::BaseAdapter::new(name, config))
}

/// Create a new output parser for structured data extraction
pub fn create_parser(name: &str, patterns: Vec<ParsePattern>) -> Box<dyn OutputParser> {
    Box::new(parser::BaseParser::new(name, patterns))
}

/// Create a new AI provider for intelligent assistance
pub fn create_ai_provider(provider_type: AIProviderType, config: AIProviderConfig) -> Box<dyn AIService> {
    match provider_type {
        AIProviderType::OpenAI => Box::new(ai::OpenAIProvider::new(config)),
        AIProviderType::Anthropic => Box::new(ai::AnthropicProvider::new(config)),
        AIProviderType::LocalLLM => Box::new(ai::LocalLLMProvider::new(config)),
        AIProviderType::Custom => Box::new(ai::CustomProvider::new(config)),
    }
}

/// Create a new Grid agent for distributed execution
pub fn create_grid_agent(config: GridAgentConfig) -> Box<dyn GridAgent> {
    Box::new(grid::BaseGridAgent::new(config))
}

/// Create a new ThreatOps module for security automation
pub fn create_threat_module(config: ThreatModuleConfig) -> Box<dyn ThreatModule> {
    Box::new(threatops::BaseThreatModule::new(config))
}

// Core Types

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CommandConfig {
    pub job_id: String,
    pub command: String,
    pub args: Vec<String>,
    pub working_dir: Option<String>,
    pub env: HashMap<String, String>,
    pub use_pty: bool,
    pub timeout_seconds: Option<u64>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AdapterConfig {
    pub name: String,
    pub version: String,
    pub binary_path: Option<String>,
    pub default_args: Vec<String>,
    pub environment: HashMap<String, String>,
    pub timeout_seconds: u64,
    pub requires_pty: bool,
    pub capabilities: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ParsePattern {
    pub name: String,
    pub regex: String,
    pub event_type: EventType,
    pub field_mapping: HashMap<String, String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AIProviderConfig {
    pub endpoint: String,
    pub api_key: Option<String>,
    pub model: String,
    pub max_tokens: u32,
    pub temperature: f32,
    pub timeout_seconds: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GridAgentConfig {
    pub id: String,
    pub endpoint: String,
    pub capabilities: Vec<String>,
    pub max_concurrent_jobs: usize,
    pub auth_token: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ThreatModuleConfig {
    pub name: String,
    pub module_type: ThreatModuleType,
    pub capabilities: Vec<ThreatCapability>,
    pub rules_path: Option<String>,
    pub ethical_mode: bool,
}

// Enums

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum AIProviderType {
    OpenAI,
    Anthropic,
    LocalLLM,
    Custom,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum EventType {
    Log,
    Error,
    Warning,
    Progress,
    Status,
    Metric,
    Result,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum ThreatModuleType {
    VulnerabilityScanner,
    ExploitGenerator,
    NetworkAnalyzer,
    CredentialTester,
    ComplianceChecker,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum ThreatCapability {
    PortScanning,
    WebScanning,
    NetworkDiscovery,
    VulnerabilityAssessment,
    ExploitSimulation,
    ReportGeneration,
}

// Result Types

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum ValidationResult {
    Valid,
    Invalid(String),
    Warning(String),
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ParseResult {
    pub events: Vec<Event>,
    pub remaining_data: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CommandSuggestion {
    pub command: String,
    pub description: String,
    pub confidence: f32,
    pub estimated_time: Option<u64>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ErrorDiagnosis {
    pub likely_cause: String,
    pub suggested_fixes: Vec<String>,
    pub related_commands: Vec<String>,
    pub confidence: f32,
}

// Context Types

#[derive(Debug, Clone)]
pub struct ParseContext {
    pub job_id: String,
    pub command: String,
    pub start_time: std::time::Instant,
    pub metadata: HashMap<String, String>,
}

#[derive(Debug, Clone)]
pub struct SuggestionContext {
    pub current_input: String,
    pub recent_commands: Vec<String>,
    pub working_directory: Option<String>,
    pub environment: HashMap<String, String>,
    pub user_preferences: HashMap<String, String>,
}

#[derive(Debug, Clone)]
pub struct SummarizationContext {
    pub command: String,
    pub output_length: usize,
    pub execution_time: Option<u64>,
    pub exit_code: Option<i32>,
    pub max_summary_length: usize,
}

#[derive(Debug, Clone)]
pub struct ErrorContext {
    pub command: String,
    pub error_message: String,
    pub exit_code: Option<i32>,
    pub recent_commands: Vec<String>,
    pub environment: HashMap<String, String>,
}

// Event System

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Event {
    pub id: String,
    pub job_id: String,
    pub event_type: EventType,
    pub payload: serde_json::Value,
    pub timestamp: std::time::SystemTime,
    pub source: String,
}

impl Event {
    pub fn log(job_id: String, message: String) -> Self {
        Self {
            id: Uuid::new_v4().to_string(),
            job_id,
            event_type: EventType::Log,
            payload: serde_json::json!({ "message": message }),
            timestamp: std::time::SystemTime::now(),
            source: "adapter".to_string(),
        }
    }

    pub fn error(job_id: String, error: String) -> Self {
        Self {
            id: Uuid::new_v4().to_string(),
            job_id,
            event_type: EventType::Error,
            payload: serde_json::json!({ "error": error }),
            timestamp: std::time::SystemTime::now(),
            source: "adapter".to_string(),
        }
    }

    pub fn progress(job_id: String, current: f64, total: f64) -> Self {
        Self {
            id: Uuid::new_v4().to_string(),
            job_id,
            event_type: EventType::Progress,
            payload: serde_json::json!({ "current": current, "total": total }),
            timestamp: std::time::SystemTime::now(),
            source: "adapter".to_string(),
        }
    }

    pub fn status(job_id: String, status: String) -> Self {
        Self {
            id: Uuid::new_v4().to_string(),
            job_id,
            event_type: EventType::Status,
            payload: serde_json::json!({ "status": status }),
            timestamp: std::time::SystemTime::now(),
            source: "adapter".to_string(),
        }
    }

    pub fn metric(job_id: String, name: String, value: f64) -> Self {
        Self {
            id: Uuid::new_v4().to_string(),
            job_id,
            event_type: EventType::Metric,
            payload: serde_json::json!({ "name": name, "value": value }),
            timestamp: std::time::SystemTime::now(),
            source: "adapter".to_string(),
        }
    }

    pub fn result(job_id: String, data: serde_json::Value) -> Self {
        Self {
            id: Uuid::new_v4().to_string(),
            job_id,
            event_type: EventType::Result,
            payload: data,
            timestamp: std::time::SystemTime::now(),
            source: "adapter".to_string(),
        }
    }
}

// Core Traits

#[async_trait]
pub trait CliAdapter: Send + Sync {
    fn name(&self) -> &str;
    fn version(&self) -> &str;
    async fn validate_command(&self, config: &CommandConfig) -> ValidationResult;
    async fn prepare_command(&self, config: &CommandConfig) -> Result<CommandConfig, Box<dyn std::error::Error>>;
    async fn parse_output(&self, output: &str, config: &CommandConfig) -> Vec<Event>;
    fn get_supported_commands(&self) -> Vec<String>;
    fn get_suggested_commands(&self) -> Vec<String>;
}

#[async_trait]
pub trait OutputParser: Send + Sync {
    fn name(&self) -> &str;
    fn parse(&self, output: &str, context: &ParseContext) -> Vec<Event>;
    fn parse_stream(&mut self, chunk: &str, context: &ParseContext) -> Vec<Event>;
}

#[async_trait]
pub trait AIService: Send + Sync {
    async fn suggest_commands(&self, context: &SuggestionContext) -> Result<Vec<CommandSuggestion>, Box<dyn std::error::Error>>;
    async fn summarize_output(&self, output: &str, context: &SummarizationContext) -> Result<String, Box<dyn std::error::Error>>;
    async fn diagnose_error(&self, error: &str, context: &ErrorContext) -> Result<ErrorDiagnosis, Box<dyn std::error::Error>>;
}

#[async_trait]
pub trait GridAgent: Send + Sync {
    fn id(&self) -> &str;
    async fn execute_job(&self, job: DistributedJob) -> Result<JobResult, Box<dyn std::error::Error>>;
    async fn get_status(&self) -> AgentStatus;
    async fn get_capabilities(&self) -> Vec<String>;
}

#[async_trait]
pub trait ThreatModule: Send + Sync {
    fn name(&self) -> &str;
    fn module_type(&self) -> ThreatModuleType;
    async fn scan_target(&self, target: &SecurityTarget) -> Result<SecurityAssessment, Box<dyn std::error::Error>>;
    async fn generate_report(&self, assessment: &SecurityAssessment) -> Result<SecurityReport, Box<dyn std::error::Error>>;
}

// Additional Types for Advanced Features

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DistributedJob {
    pub id: String,
    pub command: String,
    pub args: Vec<String>,
    pub requirements: JobRequirements,
    pub priority: JobPriority,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct JobRequirements {
    pub min_memory_mb: u64,
    pub min_cpu_cores: u8,
    pub required_capabilities: Vec<String>,
    pub estimated_duration_seconds: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum JobPriority {
    Low,
    Medium,
    High,
    Critical,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct JobResult {
    pub job_id: String,
    pub success: bool,
    pub output: String,
    pub error: Option<String>,
    pub execution_time_ms: u64,
    pub events: Vec<Event>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AgentStatus {
    pub id: String,
    pub capabilities: Vec<String>,
    pub current_jobs: usize,
    pub max_jobs: usize,
    pub memory_usage_mb: u64,
    pub cpu_usage_percent: f64,
    pub available: bool,
    pub last_heartbeat: std::time::SystemTime,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SecurityTarget {
    pub target_type: String,
    pub address: String,
    pub port_range: Option<String>,
    pub metadata: HashMap<String, String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SecurityAssessment {
    pub target: SecurityTarget,
    pub vulnerabilities: Vec<Vulnerability>,
    pub risk_score: f64,
    pub scan_time: std::time::SystemTime,
    pub recommendations: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Vulnerability {
    pub id: String,
    pub severity: Severity,
    pub description: String,
    pub affected_component: String,
    pub cve_id: Option<String>,
    pub exploit_available: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum Severity {
    Low,
    Medium,
    High,
    Critical,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SecurityReport {
    pub assessment: SecurityAssessment,
    pub detailed_findings: Vec<Finding>,
    pub remediation_steps: Vec<RemediationStep>,
    pub executive_summary: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Finding {
    pub title: String,
    pub description: String,
    pub severity: Severity,
    pub evidence: Vec<String>,
    pub impact: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RemediationStep {
    pub step_number: u32,
    pub description: String,
    pub command: Option<String>,
    pub estimated_time_minutes: u32,
}

// Plugin Registry

pub struct PluginRegistry {
    adapters: HashMap<String, Box<dyn CliAdapter>>,
    parsers: HashMap<String, Box<dyn OutputParser>>,
    ai_providers: HashMap<String, Box<dyn AIService>>,
    grid_agents: HashMap<String, Box<dyn GridAgent>>,
    threat_modules: HashMap<String, Box<dyn ThreatModule>>,
}

impl PluginRegistry {
    pub fn new() -> Self {
        Self {
            adapters: HashMap::new(),
            parsers: HashMap::new(),
            ai_providers: HashMap::new(),
            grid_agents: HashMap::new(),
            threat_modules: HashMap::new(),
        }
    }

    pub fn register_adapter(&mut self, name: String, adapter: Box<dyn CliAdapter>) {
        self.adapters.insert(name, adapter);
    }

    pub fn register_parser(&mut self, name: String, parser: Box<dyn OutputParser>) {
        self.parsers.insert(name, parser);
    }

    pub fn register_ai_provider(&mut self, name: String, provider: Box<dyn AIService>) {
        self.ai_providers.insert(name, provider);
    }

    pub fn register_grid_agent(&mut self, name: String, agent: Box<dyn GridAgent>) {
        self.grid_agents.insert(name, agent);
    }

    pub fn register_threat_module(&mut self, name: String, module: Box<dyn ThreatModule>) {
        self.threat_modules.insert(name, module);
    }

    // Getters
    pub fn get_adapter(&self, name: &str) -> Option<&dyn CliAdapter> {
        self.adapters.get(name).map(|a| a.as_ref())
    }

    pub fn get_parser(&self, name: &str) -> Option<&dyn OutputParser> {
        self.parsers.get(name).map(|p| p.as_ref())
    }

    pub fn get_ai_provider(&self, name: &str) -> Option<&dyn AIService> {
        self.ai_providers.get(name).map(|p| p.as_ref())
    }

    pub fn get_grid_agent(&self, name: &str) -> Option<&dyn GridAgent> {
        self.grid_agents.get(name).map(|a| a.as_ref())
    }

    pub fn get_threat_module(&self, name: &str) -> Option<&dyn ThreatModule> {
        self.threat_modules.get(name).map(|m| m.as_ref())
    }
}

impl Default for PluginRegistry {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_event_creation() {
        let job_id = "test-job".to_string();
        
        let log_event = Event::log(job_id.clone(), "Test message".to_string());
        assert_eq!(log_event.event_type, EventType::Log);
        
        let error_event = Event::error(job_id.clone(), "Test error".to_string());
        assert_eq!(error_event.event_type, EventType::Error);
        
        let progress_event = Event::progress(job_id.clone(), 50.0, 100.0);
        assert_eq!(progress_event.event_type, EventType::Progress);
    }

    #[test]
    fn test_plugin_registry() {
        let mut registry = PluginRegistry::new();
        
        // Test empty registry
        assert!(registry.get_adapter("test").is_none());
        assert!(registry.get_parser("test").is_none());
        
        // Registry should be empty by default
        assert_eq!(registry.adapters.len(), 0);
        assert_eq!(registry.parsers.len(), 0);
    }

    #[test]
    fn test_validation_result() {
        let valid = ValidationResult::Valid;
        let invalid = ValidationResult::Invalid("Error".to_string());
        let warning = ValidationResult::Warning("Warning".to_string());
        
        match valid {
            ValidationResult::Valid => assert!(true),
            _ => assert!(false),
        }
        
        match invalid {
            ValidationResult::Invalid(msg) => assert_eq!(msg, "Error"),
            _ => assert!(false),
        }
        
        match warning {
            ValidationResult::Warning(msg) => assert_eq!(msg, "Warning"),
            _ => assert!(false),
        }
    }
}
