use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::path::PathBuf;
use tokio::fs;
use tracing::{debug, error, info, warn};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Theme {
    pub name: String,
    pub display_name: String,
    pub colors: ColorPalette,
    pub fonts: FontSettings,
    pub spacing: SpacingSettings,
    pub borders: BorderSettings,
    pub animations: AnimationSettings,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ColorPalette {
    // Base colors
    pub primary: String,
    pub secondary: String,
    pub background: String,
    pub surface: String,
    pub text: String,
    pub text_secondary: String,
    pub text_inverse: String,
    
    // Status colors
    pub success: String,
    pub warning: String,
    pub error: String,
    pub info: String,
    
    // Interactive colors
    pub accent: String,
    pub hover: String,
    pub active: String,
    pub focus: String,
    pub disabled: String,
    
    // Border colors
    pub border: String,
    pub border_light: String,
    pub border_dark: String,
    
    // Shadow colors
    pub shadow_light: String,
    pub shadow_medium: String,
    pub shadow_dark: String,
    
    // Syntax highlighting (for code output)
    pub syntax: SyntaxColors,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SyntaxColors {
    pub keyword: String,
    pub string: String,
    pub comment: String,
    pub number: String,
    pub function: String,
    pub variable: String,
    pub type_name: String,
    pub operator: String,
    pub punctuation: String,
    pub error: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FontSettings {
    pub family: String,
    pub size: u16,
    pub weight: String,
    pub line_height: f32,
    pub letter_spacing: f32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SpacingSettings {
    pub xs: u16,  // 4px
    pub sm: u16,  // 8px
    pub md: u16,  // 16px
    pub lg: u16,  // 24px
    pub xl: u16,  // 32px
    pub xxl: u16, // 48px
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BorderSettings {
    pub radius: u16,
    pub width: u16,
    pub style: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AnimationSettings {
    pub duration: u16,      // in milliseconds
    pub easing: String,
    pub enabled: bool,
    pub reduce_motion: bool,
}

impl Theme {
    pub fn dark() -> Self {
        Self {
            name: "dark".to_string(),
            display_name: "Dark".to_string(),
            colors: ColorPalette {
                primary: "#00ff88".to_string(),
                secondary: "#4488ff".to_string(),
                background: "#1a1a1a".to_string(),
                surface: "#2a2a2a".to_string(),
                text: "#e0e0e0".to_string(),
                text_secondary: "#a0a0a0".to_string(),
                text_inverse: "#1a1a1a".to_string(),
                success: "#00ff88".to_string(),
                warning: "#ffa500".to_string(),
                error: "#ff4444".to_string(),
                info: "#4488ff".to_string(),
                accent: "#00ff88".to_string(),
                hover: "#333333".to_string(),
                active: "#00cc6a".to_string(),
                focus: "#00ff88".to_string(),
                disabled: "#555555".to_string(),
                border: "#3a3a3a".to_string(),
                border_light: "#4a4a4a".to_string(),
                border_dark: "#2a2a2a".to_string(),
                shadow_light: "rgba(0, 0, 0, 0.1)".to_string(),
                shadow_medium: "rgba(0, 0, 0, 0.3)".to_string(),
                shadow_dark: "rgba(0, 0, 0, 0.5)".to_string(),
                syntax: SyntaxColors {
                    keyword: "#ff79c6".to_string(),
                    string: "#f1fa8c".to_string(),
                    comment: "#6272a4".to_string(),
                    number: "#bd93f9".to_string(),
                    function: "#50fa7b".to_string(),
                    variable: "#8be9fd".to_string(),
                    type_name: "#ff79c6".to_string(),
                    operator: "#ff79c6".to_string(),
                    punctuation: "#f8f8f2".to_string(),
                    error: "#ff5555".to_string(),
                },
            },
            fonts: FontSettings {
                family: "SF Mono, Monaco, Inconsolata, Fira Code, monospace".to_string(),
                size: 14,
                weight: "400".to_string(),
                line_height: 1.4,
                letter_spacing: 0.0,
            },
            spacing: SpacingSettings {
                xs: 4,
                sm: 8,
                md: 16,
                lg: 24,
                xl: 32,
                xxl: 48,
            },
            borders: BorderSettings {
                radius: 6,
                width: 1,
                style: "solid".to_string(),
            },
            animations: AnimationSettings {
                duration: 200,
                easing: "ease-out".to_string(),
                enabled: true,
                reduce_motion: false,
            },
        }
    }

    pub fn light() -> Self {
        Self {
            name: "light".to_string(),
            display_name: "Light".to_string(),
            colors: ColorPalette {
                primary: "#00cc66".to_string(),
                secondary: "#0066cc".to_string(),
                background: "#ffffff".to_string(),
                surface: "#f5f5f5".to_string(),
                text: "#333333".to_string(),
                text_secondary: "#666666".to_string(),
                text_inverse: "#ffffff".to_string(),
                success: "#00cc66".to_string(),
                warning: "#ff8800".to_string(),
                error: "#cc0000".to_string(),
                info: "#0066cc".to_string(),
                accent: "#00cc66".to_string(),
                hover: "#f0f0f0".to_string(),
                active: "#00aa55".to_string(),
                focus: "#00cc66".to_string(),
                disabled: "#cccccc".to_string(),
                border: "#dddddd".to_string(),
                border_light: "#eeeeee".to_string(),
                border_dark: "#cccccc".to_string(),
                shadow_light: "rgba(0, 0, 0, 0.05)".to_string(),
                shadow_medium: "rgba(0, 0, 0, 0.1)".to_string(),
                shadow_dark: "rgba(0, 0, 0, 0.2)".to_string(),
                syntax: SyntaxColors {
                    keyword: "#0000ff".to_string(),
                    string: "#008000".to_string(),
                    comment: "#808080".to_string(),
                    number: "#ff0000".to_string(),
                    function: "#795da3".to_string(),
                    variable: "#001080".to_string(),
                    type_name: "#0000ff".to_string(),
                    operator: "#000000".to_string(),
                    punctuation: "#000000".to_string(),
                    error: "#ff0000".to_string(),
                },
            },
            fonts: FontSettings {
                family: "SF Mono, Monaco, Inconsolata, Fira Code, monospace".to_string(),
                size: 14,
                weight: "400".to_string(),
                line_height: 1.4,
                letter_spacing: 0.0,
            },
            spacing: SpacingSettings {
                xs: 4,
                sm: 8,
                md: 16,
                lg: 24,
                xl: 32,
                xxl: 48,
            },
            borders: BorderSettings {
                radius: 6,
                width: 1,
                style: "solid".to_string(),
            },
            animations: AnimationSettings {
                duration: 200,
                easing: "ease-out".to_string(),
                enabled: true,
                reduce_motion: false,
            },
        }
    }

    pub fn cyberpunk() -> Self {
        let mut theme = Self::dark();
        theme.name = "cyberpunk".to_string();
        theme.display_name = "Cyberpunk".to_string();
        theme.colors.primary = "#00ffff".to_string();
        theme.colors.secondary = "#ff00ff".to_string();
        theme.colors.accent = "#00ffff".to_string();
        theme.colors.focus = "#00ffff".to_string();
        theme.colors.syntax.keyword = "#ff00ff".to_string();
        theme.colors.syntax.string = "#00ffff".to_string();
        theme.colors.syntax.function = "#00ff00".to_string();
        theme
    }

    pub fn dracula() -> Self {
        Self {
            name: "dracula".to_string(),
            display_name: "Dracula".to_string(),
            colors: ColorPalette {
                primary: "#bd93f9".to_string(),
                secondary: "#8be9fd".to_string(),
                background: "#282a36".to_string(),
                surface: "#44475a".to_string(),
                text: "#f8f8f2".to_string(),
                text_secondary: "#6272a4".to_string(),
                text_inverse: "#282a36".to_string(),
                success: "#50fa7b".to_string(),
                warning: "#ffb86c".to_string(),
                error: "#ff5555".to_string(),
                info: "#8be9fd".to_string(),
                accent: "#bd93f9".to_string(),
                hover: "#44475a".to_string(),
                active: "#bd93f9".to_string(),
                focus: "#bd93f9".to_string(),
                disabled: "#6272a4".to_string(),
                border: "#6272a4".to_string(),
                border_light: "#44475a".to_string(),
                border_dark: "#282a36".to_string(),
                shadow_light: "rgba(40, 42, 54, 0.1)".to_string(),
                shadow_medium: "rgba(40, 42, 54, 0.3)".to_string(),
                shadow_dark: "rgba(40, 42, 54, 0.5)".to_string(),
                syntax: SyntaxColors {
                    keyword: "#ff79c6".to_string(),
                    string: "#f1fa8c".to_string(),
                    comment: "#6272a4".to_string(),
                    number: "#bd93f9".to_string(),
                    function: "#50fa7b".to_string(),
                    variable: "#8be9fd".to_string(),
                    type_name: "#ff79c6".to_string(),
                    operator: "#ff79c6".to_string(),
                    punctuation: "#f8f8f2".to_string(),
                    error: "#ff5555".to_string(),
                },
            },
            fonts: FontSettings {
                family: "SF Mono, Monaco, Inconsolata, Fira Code, monospace".to_string(),
                size: 14,
                weight: "400".to_string(),
                line_height: 1.4,
                letter_spacing: 0.0,
            },
            spacing: SpacingSettings {
                xs: 4,
                sm: 8,
                md: 16,
                lg: 24,
                xl: 32,
                xxl: 48,
            },
            borders: BorderSettings {
                radius: 8,
                width: 1,
                style: "solid".to_string(),
            },
            animations: AnimationSettings {
                duration: 150,
                easing: "ease-out".to_string(),
                enabled: true,
                reduce_motion: false,
            },
        }
    }

    pub fn monokai() -> Self {
        Self {
            name: "monokai".to_string(),
            display_name: "Monokai".to_string(),
            colors: ColorPalette {
                primary: "#a6e22e".to_string(),
                secondary: "#66d9ef".to_string(),
                background: "#272822".to_string(),
                surface: "#3e3d32".to_string(),
                text: "#f8f8f2".to_string(),
                text_secondary: "#75715e".to_string(),
                text_inverse: "#272822".to_string(),
                success: "#a6e22e".to_string(),
                warning: "#fd971f".to_string(),
                error: "#f92672".to_string(),
                info: "#66d9ef".to_string(),
                accent: "#a6e22e".to_string(),
                hover: "#3e3d32".to_string(),
                active: "#a6e22e".to_string(),
                focus: "#a6e22e".to_string(),
                disabled: "#75715e".to_string(),
                border: "#75715e".to_string(),
                border_light: "#3e3d32".to_string(),
                border_dark: "#272822".to_string(),
                shadow_light: "rgba(39, 40, 34, 0.1)".to_string(),
                shadow_medium: "rgba(39, 40, 34, 0.3)".to_string(),
                shadow_dark: "rgba(39, 40, 34, 0.5)".to_string(),
                syntax: SyntaxColors {
                    keyword: "#f92672".to_string(),
                    string: "#e6db74".to_string(),
                    comment: "#75715e".to_string(),
                    number: "#ae81ff".to_string(),
                    function: "#a6e22e".to_string(),
                    variable: "#f8f8f2".to_string(),
                    type_name: "#66d9ef".to_string(),
                    operator: "#f92672".to_string(),
                    punctuation: "#f8f8f2".to_string(),
                    error: "#f92672".to_string(),
                },
            },
            fonts: FontSettings {
                family: "SF Mono, Monaco, Inconsolata, Fira Code, monospace".to_string(),
                size: 14,
                weight: "400".to_string(),
                line_height: 1.4,
                letter_spacing: 0.0,
            },
            spacing: SpacingSettings {
                xs: 4,
                sm: 8,
                md: 16,
                lg: 24,
                xl: 32,
                xxl: 48,
            },
            borders: BorderSettings {
                radius: 4,
                width: 1,
                style: "solid".to_string(),
            },
            animations: AnimationSettings {
                duration: 200,
                easing: "ease-out".to_string(),
                enabled: true,
                reduce_motion: false,
            },
        }
    }
}

pub struct ThemeManager {
    themes: HashMap<String, Theme>,
    current_theme: String,
    themes_dir: PathBuf,
}

impl ThemeManager {
    pub fn new() -> Self {
        let mut manager = Self {
            themes: HashMap::new(),
            current_theme: "dark".to_string(),
            themes_dir: dirs::config_dir()
                .unwrap_or_else(|| PathBuf::from("."))
                .join("cli-accelerator")
                .join("themes"),
        };

        // Load built-in themes
        manager.load_builtin_themes();
        
        manager
    }

    fn load_builtin_themes(&mut self) {
        self.themes.insert("dark".to_string(), Theme::dark());
        self.themes.insert("light".to_string(), Theme::light());
        self.themes.insert("cyberpunk".to_string(), Theme::cyberpunk());
        self.themes.insert("dracula".to_string(), Theme::dracula());
        self.themes.insert("monokai".to_string(), Theme::monokai());
    }

    pub async fn load_custom_themes(&mut self) -> Result<(), Box<dyn std::error::Error>> {
        if !self.themes_dir.exists() {
            fs::create_dir_all(&self.themes_dir).await?;
            return Ok(());
        }

        let mut entries = fs::read_dir(&self.themes_dir).await?;
        
        while let Some(entry) = entries.next_entry().await? {
            let path = entry.path();
            
            if path.extension().and_then(|s| s.to_str()) == Some("toml") {
                if let Err(e) = self.load_theme_from_file(&path).await {
                    error!("Failed to load theme from {:?}: {}", path, e);
                }
            }
        }

        info!("Loaded {} custom themes", self.themes.len() - 5); // Subtract built-in themes
        Ok(())
    }

    async fn load_theme_from_file(&mut self, path: &PathBuf) -> Result<(), Box<dyn std::error::Error>> {
        let content = fs::read_to_string(path).await?;
        let theme: Theme = toml::from_str(&content)?;
        
        self.themes.insert(theme.name.clone(), theme);
        info!("Loaded theme: {}", path.display());
        
        Ok(())
    }

    pub async fn save_theme(&self, theme: &Theme) -> Result<(), Box<dyn std::error::Error>> {
        fs::create_dir_all(&self.themes_dir).await?;
        
        let theme_path = self.themes_dir.join(format!("{}.toml", theme.name));
        let content = toml::to_string_pretty(theme)?;
        
        fs::write(&theme_path, content).await?;
        info!("Saved theme: {}", theme.name);
        
        Ok(())
    }

    pub fn get_theme(&self, name: &str) -> Option<&Theme> {
        self.themes.get(name)
    }

    pub fn get_current_theme(&self) -> Option<&Theme> {
        self.themes.get(&self.current_theme)
    }

    pub fn set_current_theme(&mut self, name: &str) -> Result<(), Box<dyn std::error::Error>> {
        if !self.themes.contains_key(name) {
            return Err(format!("Theme not found: {}", name).into());
        }
        
        self.current_theme = name.to_string();
        info!("Switched to theme: {}", name);
        
        Ok(())
    }

    pub fn list_themes(&self) -> Vec<&Theme> {
        self.themes.values().collect()
    }

    pub fn get_theme_names(&self) -> Vec<String> {
        self.themes.keys().cloned().collect()
    }

    pub fn remove_theme(&mut self, name: &str) -> Result<(), Box<dyn std::error::Error>> {
        // Don't allow removing built-in themes
        if matches!(name, "dark" | "light" | "cyberpunk" | "dracula" | "monokai") {
            return Err("Cannot remove built-in theme".into());
        }
        
        self.themes.remove(name);
        
        // Remove theme file
        let theme_path = self.themes_dir.join(format!("{}.toml", name));
        if theme_path.exists() {
            fs::remove_file(theme_path).await?;
        }
        
        // If this was the current theme, switch to dark
        if self.current_theme == name {
            self.current_theme = "dark".to_string();
        }
        
        info!("Removed theme: {}", name);
        Ok(())
    }

    pub fn export_theme(&self, name: &str) -> Result<String, Box<dyn std::error::Error>> {
        let theme = self.themes.get(name)
            .ok_or_else(|| format!("Theme not found: {}", name))?;
        
        toml::to_string_pretty(theme).map_err(Into::into)
    }

    pub fn import_theme(&mut self, theme_str: &str) -> Result<String, Box<dyn std::error::Error>> {
        let theme: Theme = toml::from_str(theme_str)?;
        let name = theme.name.clone();
        
        self.themes.insert(name.clone(), theme);
        
        info!("Imported theme: {}", name);
        Ok(name)
    }

    pub fn create_custom_theme(&mut self, name: String, base_theme: &str) -> Result<(), Box<dyn std::error::Error>> {
        let base = self.themes.get(base_theme)
            .ok_or_else(|| format!("Base theme not found: {}", base_theme))?
            .clone();
        
        let mut custom_theme = base;
        custom_theme.name = name.clone();
        custom_theme.display_name = format!("Custom {}", name);
        
        self.themes.insert(name, custom_theme);
        
        Ok(())
    }

    pub fn to_css(&self, theme_name: &str) -> Result<String, Box<dyn std::error::Error>> {
        let theme = self.themes.get(theme_name)
            .ok_or_else(|| format!("Theme not found: {}", theme_name))?;
        
        let css = format!(
            r#"
:root {{
    --color-primary: {};
    --color-secondary: {};
    --color-background: {};
    --color-surface: {};
    --color-text: {};
    --color-text-secondary: {};
    --color-text-inverse: {};
    --color-success: {};
    --color-warning: {};
    --color-error: {};
    --color-info: {};
    --color-accent: {};
    --color-hover: {};
    --color-active: {};
    --color-focus: {};
    --color-disabled: {};
    --color-border: {};
    --color-border-light: {};
    --color-border-dark: {};
    --color-shadow-light: {};
    --color-shadow-medium: {};
    --color-shadow-dark: {};
    
    --font-family: {};
    --font-size: {}px;
    --font-weight: {};
    --line-height: {};
    --letter-spacing: {};
    
    --spacing-xs: {}px;
    --spacing-sm: {}px;
    --spacing-md: {}px;
    --spacing-lg: {}px;
    --spacing-xl: {}px;
    --spacing-xxl: {}px;
    
    --border-radius: {}px;
    --border-width: {}px;
    --border-style: {};
    
    --animation-duration: {}ms;
    --animation-easing: {};
}}
"#,
            theme.colors.primary,
            theme.colors.secondary,
            theme.colors.background,
            theme.colors.surface,
            theme.colors.text,
            theme.colors.text_secondary,
            theme.colors.text_inverse,
            theme.colors.success,
            theme.colors.warning,
            theme.colors.error,
            theme.colors.info,
            theme.colors.accent,
            theme.colors.hover,
            theme.colors.active,
            theme.colors.focus,
            theme.colors.disabled,
            theme.colors.border,
            theme.colors.border_light,
            theme.colors.border_dark,
            theme.colors.shadow_light,
            theme.colors.shadow_medium,
            theme.colors.shadow_dark,
            theme.fonts.family,
            theme.fonts.size,
            theme.fonts.weight,
            theme.fonts.line_height,
            theme.fonts.letter_spacing,
            theme.spacing.xs,
            theme.spacing.sm,
            theme.spacing.md,
            theme.spacing.lg,
            theme.spacing.xl,
            theme.spacing.xxl,
            theme.borders.radius,
            theme.borders.width,
            theme.borders.style,
            theme.animations.duration,
            theme.animations.easing,
        );

        Ok(css)
    }
}

impl Default for ThemeManager {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_dark_theme() {
        let theme = Theme::dark();
        assert_eq!(theme.name, "dark");
        assert_eq!(theme.colors.background, "#1a1a1a");
        assert_eq!(theme.colors.text, "#e0e0e0");
    }

    #[test]
    fn test_light_theme() {
        let theme = Theme::light();
        assert_eq!(theme.name, "light");
        assert_eq!(theme.colors.background, "#ffffff");
        assert_eq!(theme.colors.text, "#333333");
    }

    #[test]
    fn test_theme_manager() {
        let mut manager = ThemeManager::new();
        
        assert!(manager.get_theme("dark").is_some());
        assert!(manager.get_theme("light").is_some());
        assert!(manager.get_theme("nonexistent").is_none());
        
        assert_eq!(manager.get_current_theme().unwrap().name, "dark");
        
        manager.set_current_theme("light").unwrap();
        assert_eq!(manager.get_current_theme().unwrap().name, "light");
    }

    #[test]
    fn test_theme_to_css() {
        let manager = ThemeManager::new();
        let css = manager.to_css("dark").unwrap();
        
        assert!(css.contains("--color-primary: #00ff88"));
        assert!(css.contains("--color-background: #1a1a1a"));
        assert!(css.contains("--font-size: 14px"));
    }

    #[test]
    fn test_cyberpunk_theme() {
        let theme = Theme::cyberpunk();
        assert_eq!(theme.name, "cyberpunk");
        assert_eq!(theme.colors.primary, "#00ffff");
        assert_eq!(theme.colors.secondary, "#ff00ff");
    }

    #[test]
    fn test_theme_export_import() {
        let manager = ThemeManager::new();
        let theme = manager.get_theme("dark").unwrap();
        
        let exported = manager.export_theme("dark").unwrap();
        let mut new_manager = ThemeManager::new();
        let imported_name = new_manager.import_theme(&exported).unwrap();
        
        assert_eq!(imported_name, "dark");
    }
}
