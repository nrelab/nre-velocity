use crate::ai::{AIServiceManager, SummarizationContext, AIConfig};
use std::collections::HashMap;
use tracing::{debug, error, info, warn};

pub struct OutputSummarizer {
    ai_service: Option<AIServiceManager>,
    fallback_summarizer: FallbackSummarizer,
    cache: HashMap<String, String>,
    cache_ttl: std::time::Duration,
}

impl OutputSummarizer {
    pub fn new(ai_config: Option<AIConfig>) -> Self {
        let ai_service = ai_config.and_then(|config| {
            AIServiceManager::new(config).ok()
        });

        Self {
            ai_service,
            fallback_summarizer: FallbackSummarizer::new(),
            cache: HashMap::new(),
            cache_ttl: std::time::Duration::from_secs(300), // 5 minutes
        }
    }

    pub async fn summarize_output(&mut self, output: &str, context: &SummarizationContext) -> Result<String, Box<dyn std::error::Error>> {
        // Don't summarize very short outputs
        if output.len() < 200 {
            return Ok(output.to_string());
        }

        let cache_key = format!("{}:{}:{}", 
            context.command, 
            output.len(), 
            context.max_summary_length
        );
        
        // Check cache first
        if let Some(cached) = self.cache.get(&cache_key) {
            debug!("Using cached summary for: {}", context.command);
            return Ok(cached.clone());
        }

        let summary = if let Some(ai_service) = &self.ai_service {
            // Try AI service first
            match ai_service.summarize_output(output, context).await {
                Ok(ai_summary) => {
                    debug!("Got AI summary for: {}", context.command);
                    ai_summary
                }
                Err(e) => {
                    warn!("AI summarization failed: {}, using fallback", e);
                    self.fallback_summarizer.summarize_output(output, context).await?
                }
            }
        } else {
            // Use fallback only
            self.fallback_summarizer.summarize_output(output, context).await?
        };

        // Cache the result
        self.cache.insert(cache_key, summary.clone());

        Ok(summary)
    }

    pub fn clear_cache(&mut self) {
        self.cache.clear();
        debug!("Output summarizer cache cleared");
    }

    pub fn cleanup_expired_cache(&mut self) {
        // In a real implementation, you'd track timestamps and remove expired entries
        if self.cache.len() > 100 {
            self.cache.clear();
        }
    }
}

pub struct FallbackSummarizer {
    patterns: Vec<SummaryPattern>,
}

impl FallbackSummarizer {
    pub fn new() -> Self {
        Self {
            patterns: Self::load_summary_patterns(),
        }
    }

    fn load_summary_patterns() -> Vec<SummaryPattern> {
        vec![
            // Git patterns
            SummaryPattern {
                command_pattern: "git".to_string(),
                extractors: vec![
                    Box::new(GitStatusExtractor),
                    Box::new(GitCommitExtractor),
                    Box::new(GitDiffExtractor),
                ],
            },
            // Docker patterns
            SummaryPattern {
                command_pattern: "docker".to_string(),
                extractors: vec![
                    Box::new(DockerBuildExtractor),
                    Box::new(DockerRunExtractor),
                    Box::new(DockerPsExtractor),
                ],
            },
            // Cargo patterns
            SummaryPattern {
                command_pattern: "cargo".to_string(),
                extractors: vec![
                    Box::new(CargoBuildExtractor),
                    Box::new(CargoTestExtractor),
                    Box::new(CargoRunExtractor),
                ],
            },
            // Test patterns
            SummaryPattern {
                command_pattern: "test".to_string(),
                extractors: vec![
                    Box::new(TestResultExtractor),
                ],
            },
            // Generic patterns
            SummaryPattern {
                command_pattern: "*".to_string(),
                extractors: vec![
                    Box::new(ErrorExtractor),
                    Box::new(ProgressExtractor),
                    Box::new(FileListExtractor),
                ],
            },
        ]
    }

    pub async fn summarize_output(&self, output: &str, context: &SummarizationContext) -> Result<String, Box<dyn std::error::Error>> {
        // Find matching patterns
        let matching_patterns: Vec<_> = self.patterns.iter()
            .filter(|p| p.command_pattern == "*" || 
                       context.command.contains(&p.command_pattern) ||
                       p.command_pattern.contains(&context.command))
            .collect();

        let mut summary_parts = Vec::new();

        // Apply extractors
        for pattern in &matching_patterns {
            for extractor in &pattern.extractors {
                if let Some(extracted) = extractor.extract(output, context) {
                    summary_parts.push(extracted);
                }
            }
        }

        // If no specific extraction worked, use generic summarization
        if summary_parts.is_empty() {
            summary_parts.push(self.generic_summary(output, context));
        }

        // Combine and limit length
        let combined_summary = summary_parts.join(" | ");
        let limited_summary = self.limit_length(&combined_summary, context.max_summary_length);

        Ok(limited_summary)
    }

    fn generic_summary(&self, output: &str, context: &SummarizationContext) -> String {
        let lines: Vec<&str> = output.lines().collect();
        let line_count = lines.len();
        
        if line_count <= 5 {
            // Short output, return as-is
            output.to_string()
        } else {
            // Take first and last few lines
            let first_lines = lines.iter().take(2).collect::<Vec<_>>();
            let last_lines = lines.iter().rev().take(2).collect::<Vec<_>>();
            
            format!("{} ... ({} lines total) ... {}", 
                first_lines.join(" "),
                line_count,
                last_lines.iter().rev().collect::<Vec<_>>().join(" ")
            )
        }
    }

    fn limit_length(&self, text: &str, max_length: usize) -> String {
        if text.len() <= max_length {
            text.to_string()
        } else {
            format!("{}...", &text[..max_length.saturating_sub(3)])
        }
    }
}

trait OutputExtractor: Send + Sync {
    fn extract(&self, output: &str, context: &SummarizationContext) -> Option<String>;
}

#[derive(Debug, Clone)]
struct SummaryPattern {
    command_pattern: String,
    extractors: Vec<Box<dyn OutputExtractor>>,
}

// Git extractors
struct GitStatusExtractor;

impl OutputExtractor for GitStatusExtractor {
    fn extract(&self, output: &str, _context: &SummarizationContext) -> Option<String> {
        let lines: Vec<&str> = output.lines().collect();
        
        let mut modified = 0;
        let mut added = 0;
        let mut deleted = 0;
        let mut untracked = 0;
        
        for line in lines {
            if line.starts_with('\t') {
                let status = line.chars().nth(1)?;
                match status {
                    'M' => modified += 1,
                    'A' => added += 1,
                    'D' => deleted += 1,
                    '?' => untracked += 1,
                    _ => {}
                }
            }
        }
        
        if modified + added + deleted + untracked > 0 {
            let mut parts = Vec::new();
            if modified > 0 { parts.push(format!("{} modified", modified)); }
            if added > 0 { parts.push(format!("{} added", added)); }
            if deleted > 0 { parts.push(format!("{} deleted", deleted)); }
            if untracked > 0 { parts.push(format!("{} untracked", untracked)); }
            
            Some(format!("Git status: {}", parts.join(", ")))
        } else {
            Some("Working tree clean".to_string())
        }
    }
}

struct GitCommitExtractor;

impl OutputExtractor for GitCommitExtractor {
    fn extract(&self, output: &str, _context: &SummarizationContext) -> Option<String> {
        if output.contains("files changed") {
            // Extract commit summary
            for line in output.lines() {
                if line.contains("files changed") || line.contains("file changed") {
                    return Some(line.trim().to_string());
                }
            }
        }
        
        if output.contains("Created commit") {
            for line in output.lines() {
                if line.contains("Created commit") {
                    return Some(line.trim().to_string());
                }
            }
        }
        
        None
    }
}

struct GitDiffExtractor;

impl OutputExtractor for GitDiffExtractor {
    fn extract(&self, output: &str, _context: &SummarizationContext) -> Option<String> {
        let lines: Vec<&str> = output.lines().collect();
        
        let mut additions = 0;
        let mut deletions = 0;
        
        for line in lines {
            if line.starts_with('+') && !line.starts_with("+++") {
                additions += 1;
            } else if line.starts_with('-') && !line.starts_with("---") {
                deletions += 1;
            }
        }
        
        if additions > 0 || deletions > 0 {
            Some(format!("Diff: +{} -{}", additions, deletions))
        } else {
            None
        }
    }
}

// Docker extractors
struct DockerBuildExtractor;

impl OutputExtractor for DockerBuildExtractor {
    fn extract(&self, output: &str, _context: &SummarizationContext) -> Option<String> {
        for line in output.lines() {
            if line.contains("Successfully built") {
                let parts: Vec<&str> = line.split_whitespace().collect();
                if let Some(image_id) = parts.last() {
                    return Some(format!("Built image: {}", image_id));
                }
            }
        }
        None
    }
}

struct DockerRunExtractor;

impl OutputExtractor for DockerRunExtractor {
    fn extract(&self, output: &str, _context: &SummarizationContext) -> Option<String> {
        for line in output.lines() {
            if line.len() == 64 && line.chars().all(|c| c.is_ascii_hexdigit()) {
                return Some(format!("Container started: {}", line));
            }
        }
        None
    }
}

struct DockerPsExtractor;

impl OutputExtractor for DockerPsExtractor {
    fn extract(&self, output: &str, _context: &SummarizationContext) -> Option<String> {
        let lines: Vec<&str> = output.lines().collect();
        let container_count = lines.len().saturating_sub(1); // Subtract header
        
        if container_count > 0 {
            Some(format!("{} containers running", container_count))
        } else {
            Some("No containers running".to_string())
        }
    }
}

// Cargo extractors
struct CargoBuildExtractor;

impl OutputExtractor for CargoBuildExtractor {
    fn extract(&self, output: &str, _context: &SummarizationContext) -> Option<String> {
        for line in output.lines() {
            if line.contains("Finished dev") {
                return Some("Build successful".to_string());
            } else if line.contains("error") {
                return Some("Build failed".to_string());
            } else if line.contains("warning") {
                return Some("Build completed with warnings".to_string());
            }
        }
        None
    }
}

struct CargoTestExtractor;

impl OutputExtractor for CargoTestExtractor {
    fn extract(&self, output: &str, _context: &SummarizationContext) -> Option<String> {
        for line in output.lines() {
            if line.contains("test result:") {
                return Some(line.trim().to_string());
            }
        }
        None
    }
}

struct CargoRunExtractor;

impl OutputExtractor for CargoRunExtractor {
    fn extract(&self, output: &str, _context: &SummarizationContext) -> Option<String> {
        // For cargo run, just return the last non-empty line as it's usually the program output
        let lines: Vec<&str> = output.lines()
            .filter(|line| !line.trim().is_empty())
            .collect();
        
        if let Some(last_line) = lines.last() {
            Some(last_line.to_string())
        } else {
            None
        }
    }
}

// Generic extractors
struct TestResultExtractor;

impl OutputExtractor for TestResultExtractor {
    fn extract(&self, output: &str, _context: &SummarizationContext) -> Option<String> {
        let lines: Vec<&str> = output.lines().collect();
        
        let mut passed = 0;
        let mut failed = 0;
        let mut total = 0;
        
        for line in lines {
            if line.contains("PASSED") || line.contains("passed") {
                passed += 1;
            } else if line.contains("FAILED") || line.contains("failed") {
                failed += 1;
            }
            total += 1;
        }
        
        if total > 0 {
            Some(format!("Tests: {} passed, {} failed, {} total", passed, failed, total))
        } else {
            None
        }
    }
}

struct ErrorExtractor;

impl OutputExtractor for ErrorExtractor {
    fn extract(&self, output: &str, _context: &SummarizationContext) -> Option<String> {
        let lines: Vec<&str> = output.lines().collect();
        let error_lines: Vec<String> = lines.iter()
            .filter(|line| {
                let line_lower = line.to_lowercase();
                line_lower.contains("error") || 
                line_lower.contains("failed") || 
                line_lower.contains("cannot") ||
                line_lower.contains("permission denied")
            })
            .map(|line| line.trim().to_string())
            .collect();
        
        if !error_lines.is_empty() {
            Some(format!("Errors: {}", error_lines.join("; ")))
        } else {
            None
        }
    }
}

struct ProgressExtractor;

impl OutputExtractor for ProgressExtractor {
    fn extract(&self, output: &str, _context: &SummarizationContext) -> Option<String> {
        let lines: Vec<&str> = output.lines().collect();
        
        for line in lines.iter().rev() {
            // Look for percentage
            if let Some(percent) = extract_percentage(line) {
                return Some(format!("Progress: {}%", percent));
            }
            
            // Look for progress indicators
            if line.contains("Processing") || line.contains("Building") || line.contains("Downloading") {
                return Some(line.trim().to_string());
            }
        }
        
        None
    }
}

struct FileListExtractor;

impl OutputExtractor for FileListExtractor {
    fn extract(&self, output: &str, _context: &SummarizationContext) -> Option<String> {
        let lines: Vec<&str> = output.lines().collect();
        let file_count = lines.len();
        
        if file_count > 10 {
            Some(format!("Listed {} items", file_count))
        } else if file_count > 0 {
            Some(format!("Listed: {}", lines.join(", ")))
        } else {
            Some("No items found".to_string())
        }
    }
}

fn extract_percentage(line: &str) -> Option<u32> {
    use regex::Regex;
    lazy_static::lazy_static! {
        static ref PERCENT_REGEX: Regex = Regex::new(r"(\d+)%").unwrap();
    }
    
    if let Some(caps) = PERCENT_REGEX.captures(line) {
        caps.get(1)?.as_str().parse().ok()
    } else {
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn test_fallback_summarizer() {
        let summarizer = FallbackSummarizer::new();
        
        let context = SummarizationContext {
            command: "git status".to_string(),
            output_length: 100,
            execution_time: Some(100),
            exit_code: Some(0),
            include_errors: true,
            max_summary_length: 200,
        };

        let output = "On branch main\nYour branch is up to date with 'origin/main'.\n\
                     nothing to commit, working tree clean";
        
        let summary = summarizer.summarize_output(output, &context).await.unwrap();
        assert!(summary.contains("clean"));
    }

    #[tokio::test]
    async fn test_summarizer_without_ai() {
        let mut summarizer = OutputSummarizer::new(None);
        
        let context = SummarizationContext {
            command: "docker ps".to_string(),
            output_length: 500,
            execution_time: Some(200),
            exit_code: Some(0),
            include_errors: true,
            max_summary_length: 100,
        };

        let output = "CONTAINER ID   IMAGE     COMMAND   CREATED   STATUS    PORTS     NAMES\n\
                     abc123     nginx     nginx     2h ago    Up 2h    80/tcp    web\n\
                     def456     redis     redis     1h ago    Up 1h    6379/tcp  cache";
        
        let summary = summarizer.summarize_output(output, &context).await.unwrap();
        assert!(summary.contains("containers"));
    }

    #[test]
    fn test_git_status_extractor() {
        let extractor = GitStatusExtractor;
        let context = SummarizationContext {
            command: "git status".to_string(),
            output_length: 100,
            execution_time: None,
            exit_code: None,
            include_errors: true,
            max_summary_length: 200,
        };

        let output = "On branch main\n\tM file1.txt\n\tA file2.txt\n\tD file3.txt";
        let summary = extractor.extract(output, &context);
        assert!(summary.is_some());
        assert!(summary.unwrap().contains("1 modified"));
    }

    #[test]
    fn test_docker_ps_extractor() {
        let extractor = DockerPsExtractor;
        let context = SummarizationContext {
            command: "docker ps".to_string(),
            output_length: 100,
            execution_time: None,
            exit_code: None,
            include_errors: true,
            max_summary_length: 200,
        };

        let output = "CONTAINER ID   IMAGE     COMMAND   CREATED   STATUS    PORTS     NAMES\n\
                     abc123     nginx     nginx     2h ago    Up 2h    80/tcp    web";
        let summary = extractor.extract(output, &context);
        assert!(summary.is_some());
        assert!(summary.unwrap().contains("1 containers"));
    }
}
