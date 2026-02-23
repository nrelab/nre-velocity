use async_trait::async_trait;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use tracing::{debug, error, info, warn};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AIConfig {
    pub provider: AIProvider,
    pub api_key: Option<String>,
    pub model: String,
    pub max_tokens: u32,
    pub temperature: f32,
    pub timeout: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum AIProvider {
    OpenAI,
    Anthropic,
    LocalLLM,
    Custom(String),
}

impl Default for AIConfig {
    fn default() -> Self {
        Self {
            provider: AIProvider::OpenAI,
            api_key: None,
            model: "gpt-3.5-turbo".to_string(),
            max_tokens: 1000,
            temperature: 0.7,
            timeout: 30,
        }
    }
}

#[async_trait]
pub trait AIService: Send + Sync {
    async fn suggest_commands(&self, context: &SuggestionContext) -> Result<Vec<CommandSuggestion>, Box<dyn std::error::Error>>;
    async fn summarize_output(&self, output: &str, context: &SummarizationContext) -> Result<String, Box<dyn std::error::Error>>;
    async fn diagnose_error(&self, error: &str, context: &ErrorContext) -> Result<ErrorDiagnosis, Box<dyn std::error::Error>>;
    async fn explain_command(&self, command: &str) -> Result<CommandExplanation, Box<dyn std::error::Error>>;
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SuggestionContext {
    pub current_input: String,
    pub recent_commands: Vec<String>,
    pub working_directory: Option<String>,
    pub environment: HashMap<String, String>,
    pub user_preferences: HashMap<String, String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CommandSuggestion {
    pub command: String,
    pub description: String,
    pub confidence: f32,
    pub reasoning: Option<String>,
    pub estimated_time: Option<u64>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SummarizationContext {
    pub command: String,
    pub output_length: usize,
    pub execution_time: Option<u64>,
    pub exit_code: Option<i32>,
    pub include_errors: bool,
    pub max_summary_length: usize,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ErrorContext {
    pub command: String,
    pub error_message: String,
    pub exit_code: Option<i32>,
    pub recent_commands: Vec<String>,
    pub environment: HashMap<String, String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ErrorDiagnosis {
    pub likely_cause: String,
    pub suggested_fixes: Vec<String>,
    pub related_commands: Vec<String>,
    pub confidence: f32,
    pub explanation: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CommandExplanation {
    pub command: String,
    pub purpose: String,
    pub breakdown: Vec<CommandPart>,
    pub examples: Vec<String>,
    pub related_commands: Vec<String>,
    pub risks: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CommandPart {
    pub part: String,
    pub explanation: String,
    pub optional: bool,
    pub alternatives: Vec<String>,
}

pub struct OpenAIService {
    config: AIConfig,
    client: reqwest::Client,
}

impl OpenAIService {
    pub fn new(config: AIConfig) -> Self {
        Self {
            config,
            client: reqwest::Client::new(),
        }
    }

    async fn make_request(&self, messages: Vec<ChatMessage>) -> Result<ChatResponse, Box<dyn std::error::Error>> {
        let api_key = self.config.api_key.as_ref()
            .ok_or("OpenAI API key not configured")?;

        let request_body = ChatRequest {
            model: self.config.model.clone(),
            messages,
            max_tokens: Some(self.config.max_tokens),
            temperature: Some(self.config.temperature),
        };

        let response = self.client
            .post("https://api.openai.com/v1/chat/completions")
            .header("Authorization", format!("Bearer {}", api_key))
            .header("Content-Type", "application/json")
            .json(&request_body)
            .timeout(std::time::Duration::from_secs(self.config.timeout))
            .send()
            .await?;

        if !response.status().is_success() {
            let error_text = response.text().await?;
            return Err(format!("OpenAI API error: {}", error_text).into());
        }

        let chat_response: ChatResponse = response.json().await?;
        Ok(chat_response)
    }
}

#[async_trait]
impl AIService for OpenAIService {
    async fn suggest_commands(&self, context: &SuggestionContext) -> Result<Vec<CommandSuggestion>, Box<dyn std::error::Error>> {
        let prompt = format!(
            "Based on the following context, suggest relevant CLI commands:
            
Current input: {}
Recent commands: {:?}
Working directory: {:?}

Suggest 5 commands that would be most relevant. For each suggestion, provide:
1. The command
2. A brief description
3. Confidence score (0-1)
4. Brief reasoning

Respond in JSON format with this structure:
{{
  \"suggestions\": [
    {{
      \"command\": \"command here\",
      \"description\": \"description\",
      \"confidence\": 0.8,
      \"reasoning\": \"reasoning\",
      \"estimated_time\": 30
    }}
  ]
}}",
            context.current_input,
            context.recent_commands,
            context.working_directory
        );

        let messages = vec![
            ChatMessage {
                role: "system".to_string(),
                content: "You are a CLI expert assistant. Provide helpful, accurate command suggestions in JSON format.".to_string(),
            },
            ChatMessage {
                role: "user".to_string(),
                content: prompt,
            },
        ];

        let response = self.make_request(messages).await?;
        let content = response.choices.first()
            .and_then(|choice| choice.message.content.as_ref())
            .ok_or("No response from AI")?;

        let suggestions_response: SuggestionResponse = serde_json::from_str(content)?;
        Ok(suggestions_response.suggestions)
    }

    async fn summarize_output(&self, output: &str, context: &SummarizationContext) -> Result<String, Box<dyn std::error::Error>> {
        let prompt = format!(
            "Summarize the following CLI output:

Command: {}
Output length: {} characters
Execution time: {:?}ms
Exit code: {:?}

Output:
{}

Provide a concise summary (max {} characters) that captures the key information and any important results or errors.",
            context.command,
            context.output_length,
            context.execution_time,
            context.exit_code,
            output,
            context.max_summary_length
        );

        let messages = vec![
            ChatMessage {
                role: "system".to_string(),
                content: "You are a CLI output summarization expert. Provide clear, concise summaries of command outputs.".to_string(),
            },
            ChatMessage {
                role: "user".to_string(),
                content: prompt,
            },
        ];

        let response = self.make_request(messages).await?;
        let summary = response.choices.first()
            .and_then(|choice| choice.message.content.as_ref())
            .ok_or("No response from AI")?;

        Ok(summary.trim().to_string())
    }

    async fn diagnose_error(&self, error: &str, context: &ErrorContext) -> Result<ErrorDiagnosis, Box<dyn std::error::Error>> {
        let prompt = format!(
            "Diagnose the following CLI error:

Command: {}
Error message: {}
Exit code: {:?}
Recent commands: {:?}

Provide a diagnosis in JSON format:
{{
  \"likely_cause\": \"most likely cause\",
  \"suggested_fixes\": [\"fix1\", \"fix2\"],
  \"related_commands\": [\"cmd1\", \"cmd2\"],
  \"confidence\": 0.8,
  \"explanation\": \"detailed explanation\"
}}",
            context.command,
            context.error_message,
            context.exit_code,
            context.recent_commands
        );

        let messages = vec![
            ChatMessage {
                role: "system".to_string(),
                content: "You are a CLI troubleshooting expert. Provide accurate error diagnoses in JSON format.".to_string(),
            },
            ChatMessage {
                role: "user".to_string(),
                content: prompt,
            },
        ];

        let response = self.make_request(messages).await?;
        let content = response.choices.first()
            .and_then(|choice| choice.message.content.as_ref())
            .ok_or("No response from AI")?;

        let diagnosis: ErrorDiagnosis = serde_json::from_str(content)?;
        Ok(diagnosis)
    }

    async fn explain_command(&self, command: &str) -> Result<CommandExplanation, Box<dyn std::error::Error>> {
        let prompt = format!(
            "Explain the following CLI command in detail:

{}

Provide an explanation in JSON format:
{{
  \"command\": \"the command\",
  \"purpose\": \"what the command does\",
  \"breakdown\": [
    {{
      \"part\": \"command part\",
      \"explanation\": \"what this part does\",
      \"optional\": false,
      \"alternatives\": [\"alt1\", \"alt2\"]
    }}
  ],
  \"examples\": [\"example1\", \"example2\"],
  \"related_commands\": [\"cmd1\", \"cmd2\"],
  \"risks\": [\"risk1\", \"risk2\"]
}}",
            command
        );

        let messages = vec![
            ChatMessage {
                role: "system".to_string(),
                content: "You are a CLI expert. Provide detailed command explanations in JSON format.".to_string(),
            },
            ChatMessage {
                role: "user".to_string(),
                content: prompt,
            },
        ];

        let response = self.make_request(messages).await?;
        let content = response.choices.first()
            .and_then(|choice| choice.message.content.as_ref())
            .ok_or("No response from AI")?;

        let explanation: CommandExplanation = serde_json::from_str(content)?;
        Ok(explanation)
    }
}

#[derive(Debug, Serialize)]
struct ChatRequest {
    model: String,
    messages: Vec<ChatMessage>,
    max_tokens: Option<u32>,
    temperature: Option<f32>,
}

#[derive(Debug, Serialize)]
struct ChatMessage {
    role: String,
    content: String,
}

#[derive(Debug, Deserialize)]
struct ChatResponse {
    choices: Vec<ChatChoice>,
}

#[derive(Debug, Deserialize)]
struct ChatChoice {
    message: ChatMessageResponse,
}

#[derive(Debug, Deserialize)]
struct ChatMessageResponse {
    content: Option<String>,
}

#[derive(Debug, Deserialize)]
struct SuggestionResponse {
    suggestions: Vec<CommandSuggestion>,
}

pub struct LocalLLMService {
    config: AIConfig,
    endpoint: String,
}

impl LocalLLMService {
    pub fn new(config: AIConfig, endpoint: String) -> Self {
        Self { config, endpoint }
    }
}

#[async_trait]
impl AIService for LocalLLMService {
    async fn suggest_commands(&self, _context: &SuggestionContext) -> Result<Vec<CommandSuggestion>, Box<dyn std::error::Error>> {
        // Implementation for local LLM
        Ok(vec![])
    }

    async fn summarize_output(&self, _output: &str, _context: &SummarizationContext) -> Result<String, Box<dyn std::error::Error>> {
        // Implementation for local LLM
        Ok("Summary not available with local LLM".to_string())
    }

    async fn diagnose_error(&self, _error: &str, _context: &ErrorContext) -> Result<ErrorDiagnosis, Box<dyn std::error::Error>> {
        // Implementation for local LLM
        Ok(ErrorDiagnosis {
            likely_cause: "Local LLM diagnosis not implemented".to_string(),
            suggested_fixes: vec!["Check logs".to_string()],
            related_commands: vec![],
            confidence: 0.0,
            explanation: "Local LLM diagnosis not implemented".to_string(),
        })
    }

    async fn explain_command(&self, _command: &str) -> Result<CommandExplanation, Box<dyn std::error::Error>> {
        // Implementation for local LLM
        Ok(CommandExplanation {
            command: _command.to_string(),
            purpose: "Local LLM explanation not implemented".to_string(),
            breakdown: vec![],
            examples: vec![],
            related_commands: vec![],
            risks: vec![],
        })
    }
}

pub struct AIServiceManager {
    service: Box<dyn AIService>,
    config: AIConfig,
}

impl AIServiceManager {
    pub fn new(config: AIConfig) -> Result<Self, Box<dyn std::error::Error>> {
        let service: Box<dyn AIService> = match config.provider {
            AIProvider::OpenAI => Box::new(OpenAIService::new(config.clone())),
            AIProvider::Anthropic => {
                // Implementation for Anthropic Claude
                return Err("Anthropic provider not yet implemented".into());
            }
            AIProvider::LocalLLM => {
                Box::new(LocalLLMService::new(config.clone(), "http://localhost:11434".to_string()))
            }
            AIProvider::Custom(_) => {
                return Err("Custom provider not yet implemented".into());
            }
        };

        Ok(Self { service, config })
    }

    pub async fn suggest_commands(&self, context: &SuggestionContext) -> Result<Vec<CommandSuggestion>, Box<dyn std::error::Error>> {
        self.service.suggest_commands(context).await
    }

    pub async fn summarize_output(&self, output: &str, context: &SummarizationContext) -> Result<String, Box<dyn std::error::Error>> {
        self.service.summarize_output(output, context).await
    }

    pub async fn diagnose_error(&self, error: &str, context: &ErrorContext) -> Result<ErrorDiagnosis, Box<dyn std::error::Error>> {
        self.service.diagnose_error(error, context).await
    }

    pub async fn explain_command(&self, command: &str) -> Result<CommandExplanation, Box<dyn std::error::Error>> {
        self.service.explain_command(command).await
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn test_ai_config_default() {
        let config = AIConfig::default();
        assert!(matches!(config.provider, AIProvider::OpenAI));
        assert_eq!(config.model, "gpt-3.5-turbo");
        assert_eq!(config.max_tokens, 1000);
    }

    #[tokio::test]
    async fn test_local_llm_service() {
        let config = AIConfig::default();
        let service = LocalLLMService::new(config, "http://localhost:11434".to_string());
        
        let context = SuggestionContext {
            current_input: "git".to_string(),
            recent_commands: vec![],
            working_directory: None,
            environment: HashMap::new(),
            user_preferences: HashMap::new(),
        };

        let suggestions = service.suggest_commands(&context).await.unwrap();
        assert!(suggestions.is_empty()); // Not implemented
    }
}
