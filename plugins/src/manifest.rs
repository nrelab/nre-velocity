//! Plugin Manifest System
//! 
//! Standardized plugin manifest format and validation for NRE Velocity plugins.

use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::path::Path;
use tokio::fs;
use tracing::{debug, error, info, warn};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PluginManifest {
    pub plugin: PluginInfo,
    pub adapter: Option<AdapterConfig>,
    pub dependencies: Option<DependencyConfig>,
    pub permissions: PermissionConfig,
    pub ai: Option<AIConfig>,
    pub compatibility: CompatibilityConfig,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PluginInfo {
    pub name: String,
    pub version: String,
    pub author: String,
    pub description: String,
    pub repository: Option<String>,
    pub license: Option<String>,
    pub homepage: Option<String>,
    pub keywords: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AdapterConfig {
    pub binary: String,
    pub requires_pty: bool,
    pub default_args: Vec<String>,
    pub timeout_seconds: u64,
    pub supported_platforms: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DependencyConfig {
    pub nre_velocity: String,
    pub rust: Option<String>,
    pub system: Vec<String>,
    pub plugins: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PermissionConfig {
    pub network: bool,
    pub filesystem: bool,
    pub execution: bool,
    pub system_info: bool,
    pub environment: bool,
    pub custom_permissions: HashMap<String, bool>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AIConfig {
    pub suggestions: bool,
    pub summarization: bool,
    pub diagnosis: bool,
    pub custom_models: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CompatibilityConfig {
    pub nre_velocity_min: String,
    pub nre_velocity_max: Option<String>,
    pub platforms: Vec<String>,
    pub features: Vec<String>,
}

impl PluginManifest {
    /// Load plugin manifest from file
    pub async fn load_from_file<P: AsRef<Path>>(path: P) -> Result<Self, Box<dyn std::error::Error>> {
        let content = fs::read_to_string(path).await?;
        let manifest: PluginManifest = toml::from_str(&content)?;
        
        // Validate manifest
        manifest.validate()?;
        
        info!("Loaded plugin manifest: {}", manifest.plugin.name);
        Ok(manifest)
    }

    /// Save plugin manifest to file
    pub async fn save_to_file<P: AsRef<Path>>(&self, path: P) -> Result<(), Box<dyn std::error::Error>> {
        let content = toml::to_string_pretty(self)?;
        fs::write(path, content).await?;
        Ok(())
    }

    /// Validate plugin manifest
    pub fn validate(&self) -> Result<(), Box<dyn std::error::Error>> {
        // Validate plugin info
        if self.plugin.name.is_empty() {
            return Err("Plugin name cannot be empty".into());
        }

        if self.plugin.version.is_empty() {
            return Err("Plugin version cannot be empty".into());
        }

        if self.plugin.author.is_empty() {
            return Err("Plugin author cannot be empty".into());
        }

        // Validate name format (should follow nre-velocity-plugin-name convention)
        if !self.plugin.name.starts_with("nre-velocity-plugin-") {
            warn!("Plugin name '{}' does not follow convention 'nre-velocity-plugin-<name>'", self.plugin.name);
        }

        // Validate version format (semantic versioning)
        if !self.is_valid_version(&self.plugin.version) {
            return Err("Invalid version format. Expected semantic versioning (x.y.z)".into());
        }

        // Validate adapter config if present
        if let Some(adapter) = &self.adapter {
            if adapter.binary.is_empty() {
                return Err("Adapter binary cannot be empty".into());
            }
        }

        // Validate compatibility
        if !self.is_valid_version(&self.compatibility.nre_velocity_min) {
            return Err("Invalid minimum NRE Velocity version format".into());
        }

        if let Some(max_version) = &self.compatibility.nre_velocity_max {
            if !self.is_valid_version(max_version) {
                return Err("Invalid maximum NRE Velocity version format".into());
            }
        }

        Ok(())
    }

    /// Check if plugin is compatible with given NRE Velocity version
    pub fn is_compatible_with_version(&self, version: &str) -> bool {
        if !self.is_valid_version(version) {
            return false;
        }

        let plugin_min = &self.compatibility.nre_velocity_min;
        if self.version_compare(version, plugin_min) == std::cmp::Ordering::Less {
            return false;
        }

        if let Some(plugin_max) = &self.compatibility.nre_velocity_max {
            if self.version_compare(version, plugin_max) == std::cmp::Ordering::Greater {
                return false;
            }
        }

        true
    }

    /// Check if plugin is compatible with current platform
    pub fn is_compatible_with_platform(&self, platform: &str) -> bool {
        if self.compatibility.platforms.is_empty() {
            return true; // No platform restrictions
        }

        self.compatibility.platforms.contains(&platform.to_string())
    }

    /// Get plugin display name
    pub fn display_name(&self) -> String {
        format!("{} v{}", self.plugin.name, self.plugin.version)
    }

    /// Get plugin description
    pub fn description(&self) -> &str {
        &self.plugin.description
    }

    /// Check if plugin has AI capabilities
    pub fn has_ai_capabilities(&self) -> bool {
        self.ai.is_some()
    }

    /// Check if plugin requires network access
    pub fn requires_network(&self) -> bool {
        self.permissions.network
    }

    /// Check if plugin requires filesystem access
    pub fn requires_filesystem(&self) -> bool {
        self.permissions.filesystem
    }

    /// Check if plugin requires execution permissions
    pub fn requires_execution(&self) -> bool {
        self.permissions.execution
    }

    // Helper methods

    fn is_valid_version(&self, version: &str) -> bool {
        // Simple semantic version validation
        let parts: Vec<&str> = version.split('.').collect();
        if parts.len() != 3 {
            return false;
        }

        parts.iter().all(|part| part.parse::<u32>().is_ok())
    }

    fn version_compare(&self, a: &str, b: &str) -> std::cmp::Ordering {
        let a_parts: Vec<u32> = a.split('.').filter_map(|s| s.parse().ok()).collect();
        let b_parts: Vec<u32> = b.split('.').filter_map(|s| s.parse().ok()).collect();

        for (a_part, b_part) in a_parts.iter().zip(b_parts.iter()) {
            match a_part.cmp(b_part) {
                std::cmp::Ordering::Equal => continue,
                ordering => return ordering,
            }
        }

        a_parts.len().cmp(&b_parts.len())
    }
}

/// Plugin manifest builder
pub struct PluginManifestBuilder {
    manifest: PluginManifest,
}

impl PluginManifestBuilder {
    pub fn new(name: String, version: String, author: String) -> Self {
        Self {
            manifest: PluginManifest {
                plugin: PluginInfo {
                    name,
                    version,
                    author,
                    description: String::new(),
                    repository: None,
                    license: None,
                    homepage: None,
                    keywords: Vec::new(),
                },
                adapter: None,
                dependencies: None,
                permissions: PermissionConfig {
                    network: false,
                    filesystem: false,
                    execution: true,
                    system_info: false,
                    environment: false,
                    custom_permissions: HashMap::new(),
                },
                ai: None,
                compatibility: CompatibilityConfig {
                    nre_velocity_min: "0.1.0".to_string(),
                    nre_velocity_max: None,
                    platforms: vec!["linux".to_string(), "macos".to_string(), "windows".to_string()],
                    features: Vec::new(),
                },
            },
        }
    }

    pub fn description(mut self, description: String) -> Self {
        self.manifest.plugin.description = description;
        self
    }

    pub fn repository(mut self, repository: String) -> Self {
        self.manifest.plugin.repository = Some(repository);
        self
    }

    pub fn license(mut self, license: String) -> Self {
        self.manifest.plugin.license = Some(license);
        self
    }

    pub fn homepage(mut self, homepage: String) -> Self {
        self.manifest.plugin.homepage = Some(homepage);
        self
    }

    pub fn keywords(mut self, keywords: Vec<String>) -> Self {
        self.manifest.plugin.keywords = keywords;
        self
    }

    pub fn adapter(mut self, binary: String, requires_pty: bool) -> Self {
        self.manifest.adapter = Some(AdapterConfig {
            binary,
            requires_pty,
            default_args: Vec::new(),
            timeout_seconds: 300,
            supported_platforms: vec!["linux".to_string(), "macos".to_string(), "windows".to_string()],
        });
        self
    }

    pub fn adapter_args(mut self, args: Vec<String>) -> Self {
        if let Some(adapter) = &mut self.manifest.adapter {
            adapter.default_args = args;
        }
        self
    }

    pub fn adapter_timeout(mut self, timeout_seconds: u64) -> Self {
        if let Some(adapter) = &mut self.manifest.adapter {
            adapter.timeout_seconds = timeout_seconds;
        }
        self
    }

    pub fn dependencies(mut self, nre_velocity: String) -> Self {
        self.manifest.dependencies = Some(DependencyConfig {
            nre_velocity,
            rust: None,
            system: Vec::new(),
            plugins: Vec::new(),
        });
        self
    }

    pub fn network_permission(mut self, allowed: bool) -> Self {
        self.manifest.permissions.network = allowed;
        self
    }

    pub fn filesystem_permission(mut self, allowed: bool) -> Self {
        self.manifest.permissions.filesystem = allowed;
        self
    }

    pub fn execution_permission(mut self, allowed: bool) -> Self {
        self.manifest.permissions.execution = allowed;
        self
    }

    pub fn system_info_permission(mut self, allowed: bool) -> Self {
        self.manifest.permissions.system_info = allowed;
        self
    }

    pub fn environment_permission(mut self, allowed: bool) -> Self {
        self.manifest.permissions.environment = allowed;
        self
    }

    pub fn custom_permission(mut self, name: String, allowed: bool) -> Self {
        self.manifest.permissions.custom_permissions.insert(name, allowed);
        self
    }

    pub fn ai_capabilities(mut self, suggestions: bool, summarization: bool, diagnosis: bool) -> Self {
        self.manifest.ai = Some(AIConfig {
            suggestions,
            summarization,
            diagnosis,
            custom_models: Vec::new(),
        });
        self
    }

    pub fn compatibility(mut self, min_version: String, max_version: Option<String>) -> Self {
        self.manifest.compatibility.nre_velocity_min = min_version;
        self.manifest.compatibility.nre_velocity_max = max_version;
        self
    }

    pub fn platforms(mut self, platforms: Vec<String>) -> Self {
        self.manifest.compatibility.platforms = platforms;
        self
    }

    pub fn features(mut self, features: Vec<String>) -> Self {
        self.manifest.compatibility.features = features;
        self
    }

    pub fn build(self) -> PluginManifest {
        self.manifest
    }
}

/// Plugin manifest validator and checker
pub struct ManifestValidator {
    current_nre_version: String,
    current_platform: String,
}

impl ManifestValidator {
    pub fn new(nre_version: String, platform: String) -> Self {
        Self {
            current_nre_version: nre_version,
            current_platform: platform,
        }
    }

    /// Validate manifest for current environment
    pub fn validate_for_environment(&self, manifest: &PluginManifest) -> ValidationResult {
        let mut issues = Vec::new();

        // Check version compatibility
        if !manifest.is_compatible_with_version(&self.current_nre_version) {
            issues.push(format!(
                "Plugin requires NRE Velocity {}-{}, current version is {}",
                manifest.compatibility.nre_velocity_min,
                manifest.compatibility.nre_velocity_max.as_deref().unwrap_or("∞"),
                self.current_nre_version
            ));
        }

        // Check platform compatibility
        if !manifest.is_compatible_with_platform(&self.current_platform) {
            issues.push(format!(
                "Plugin does not support platform '{}', supported: {:?}",
                self.current_platform,
                manifest.compatibility.platforms
            ));
        }

        // Check required permissions
        if manifest.permissions.network {
            issues.push("Plugin requires network access".to_string());
        }

        if manifest.permissions.filesystem {
            issues.push("Plugin requires filesystem access".to_string());
        }

        if manifest.permissions.execution {
            issues.push("Plugin requires execution permissions".to_string());
        }

        if issues.is_empty() {
            ValidationResult::Valid
        } else if issues.len() == 1 && issues[0].starts_with("Plugin requires") {
            ValidationResult::Warning(issues.remove(0))
        } else {
            ValidationResult::Invalid(issues.join("; "))
        }
    }

    /// Check manifest security
    pub fn check_security(&self, manifest: &PluginManifest) -> SecurityAssessment {
        let mut risk_level = SecurityRiskLevel::Low;
        let mut concerns = Vec::new();

        // Check for risky permissions
        if manifest.permissions.network && manifest.permissions.execution {
            risk_level = SecurityRiskLevel::Medium;
            concerns.push("Plugin has both network and execution permissions".to_string());
        }

        if manifest.permissions.filesystem && manifest.permissions.network {
            risk_level = SecurityRiskLevel::Medium;
            concerns.push("Plugin can access filesystem and network".to_string());
        }

        // Check for unknown repository
        if manifest.plugin.repository.is_none() {
            concerns.push("No repository URL provided".to_string());
        }

        // Check for AI capabilities with network access
        if manifest.has_ai_capabilities() && manifest.permissions.network {
            risk_level = SecurityRiskLevel::High;
            concerns.push("AI plugin with network access - potential data exfiltration risk".to_string());
        }

        SecurityAssessment {
            risk_level,
            concerns,
            recommendations: self.generate_security_recommendations(manifest),
        }
    }

    fn generate_security_recommendations(&self, manifest: &PluginManifest) -> Vec<String> {
        let mut recommendations = Vec::new();

        if manifest.plugin.repository.is_none() {
            recommendations.push("Add a repository URL for transparency".to_string());
        }

        if manifest.permissions.network && !manifest.plugin.license.as_ref().map_or(false, |l| l == "MIT") {
            recommendations.push("Consider using a permissive license for network-enabled plugins".to_string());
        }

        if manifest.has_ai_capabilities() && manifest.permissions.network {
            recommendations.push("Review AI provider configuration and data handling".to_string());
        }

        if manifest.custom_permissions.is_empty() && (manifest.permissions.network || manifest.permissions.filesystem) {
            recommendations.push("Consider using custom permissions for more granular control".to_string());
        }

        recommendations
    }
}

#[derive(Debug, Clone)]
pub enum ValidationResult {
    Valid,
    Warning(String),
    Invalid(String),
}

#[derive(Debug, Clone)]
pub struct SecurityAssessment {
    pub risk_level: SecurityRiskLevel,
    pub concerns: Vec<String>,
    pub recommendations: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub enum SecurityRiskLevel {
    Low,
    Medium,
    High,
    Critical,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn test_manifest_builder() {
        let manifest = PluginManifestBuilder::new(
            "nre-velocity-plugin-test".to_string(),
            "1.0.0".to_string(),
            "Test Author".to_string(),
        )
        .description("Test plugin".to_string())
        .repository("https://github.com/test/plugin".to_string())
        .license("MIT".to_string())
        .adapter("test".to_string(), false)
        .network_permission(true)
        .build();

        assert_eq!(manifest.plugin.name, "nre-velocity-plugin-test");
        assert_eq!(manifest.plugin.version, "1.0.0");
        assert_eq!(manifest.plugin.description, "Test plugin");
        assert!(manifest.adapter.is_some());
        assert!(manifest.permissions.network);
    }

    #[test]
    fn test_version_validation() {
        let manifest = PluginManifestBuilder::new(
            "nre-velocity-plugin-test".to_string(),
            "1.0.0".to_string(),
            "Test Author".to_string(),
        ).build();

        assert!(manifest.validate().is_ok());

        let invalid_manifest = PluginManifestBuilder::new(
            "nre-velocity-plugin-test".to_string(),
            "invalid".to_string(),
            "Test Author".to_string(),
        ).build();

        assert!(invalid_manifest.validate().is_err());
    }

    #[test]
    fn test_compatibility_check() {
        let manifest = PluginManifestBuilder::new(
            "nre-velocity-plugin-test".to_string(),
            "1.0.0".to_string(),
            "Test Author".to_string(),
        )
        .compatibility("0.1.0".to_string(), Some("0.2.0".to_string()))
        .build();

        assert!(manifest.is_compatible_with_version("0.1.5"));
        assert!(manifest.is_compatible_with_version("0.2.0"));
        assert!(!manifest.is_compatible_with_version("0.0.9"));
        assert!(!manifest.is_compatible_with_version("0.2.1"));
    }

    #[test]
    fn test_security_assessment() {
        let validator = ManifestValidator::new("0.1.0".to_string(), "linux".to_string());

        let safe_manifest = PluginManifestBuilder::new(
            "nre-velocity-plugin-safe".to_string(),
            "1.0.0".to_string(),
            "Test Author".to_string(),
        )
        .repository("https://github.com/test/safe".to_string())
        .build();

        let assessment = validator.check_security(&safe_manifest);
        assert_eq!(assessment.risk_level, SecurityRiskLevel::Low);

        let risky_manifest = PluginManifestBuilder::new(
            "nre-velocity-plugin-risky".to_string(),
            "1.0.0".to_string(),
            "Test Author".to_string(),
        )
        .network_permission(true)
        .execution_permission(true)
        .ai_capabilities(true, true, true)
        .build();

        let assessment = validator.check_security(&risky_manifest);
        assert_eq!(assessment.risk_level, SecurityRiskLevel::High);
    }
}
