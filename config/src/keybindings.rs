use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::path::PathBuf;
use tokio::fs;
use tracing::{debug, error, info, warn};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct KeyBinding {
    pub name: String,
    pub key: KeyCombo,
    pub action: String,
    pub description: String,
    pub context: KeyContext,
    pub enabled: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct KeyCombo {
    pub modifiers: Vec<Modifier>,
    pub key: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum Modifier {
    Ctrl,
    Alt,
    Shift,
    Meta, // Cmd on Mac, Windows key on Windows
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum KeyContext {
    Global,
    CommandInput,
    OutputPanel,
    JobList,
    Settings,
    Help,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct KeyBindingProfile {
    pub name: String,
    pub display_name: String,
    pub description: String,
    pub bindings: Vec<KeyBinding>,
}

impl KeyCombo {
    pub fn new(modifiers: Vec<Modifier>, key: &str) -> Self {
        Self {
            modifiers,
            key: key.to_uppercase(),
        }
    }

    pub fn from_string(combo: &str) -> Result<Self, Box<dyn std::error::Error>> {
        let parts: Vec<&str> = combo.split('+').collect();
        if parts.is_empty() {
            return Err("Invalid key combo".into());
        }

        let mut modifiers = Vec::new();
        let key = parts.last().unwrap().to_uppercase();

        for part in parts.iter().take(parts.len() - 1) {
            match part.to_lowercase().as_str() {
                "ctrl" | "control" => modifiers.push(Modifier::Ctrl),
                "alt" => modifiers.push(Modifier::Alt),
                "shift" => modifiers.push(Modifier::Shift),
                "meta" | "cmd" | "super" => modifiers.push(Modifier::Meta),
                _ => return Err(format!("Unknown modifier: {}", part).into()),
            }
        }

        Ok(Self { modifiers, key })
    }

    pub fn to_string(&self) -> String {
        let mut parts = Vec::new();
        
        for modifier in &self.modifiers {
            parts.push(match modifier {
                Modifier::Ctrl => "Ctrl".to_string(),
                Modifier::Alt => "Alt".to_string(),
                Modifier::Shift => "Shift".to_string(),
                Modifier::Meta => "Meta".to_string(),
            });
        }
        
        parts.push(self.key.clone());
        parts.join("+")
    }

    pub fn matches(&self, modifiers: &[Modifier], key: &str) -> bool {
        if self.key != key.to_uppercase() {
            return false;
        }

        // Check if all required modifiers are present
        for required_modifier in &self.modifiers {
            if !modifiers.contains(required_modifier) {
                return false;
            }
        }

        // Check if no extra modifiers are present
        for present_modifier in modifiers {
            if !self.modifiers.contains(present_modifier) {
                return false;
            }
        }

        true
    }
}

impl KeyBinding {
    pub fn new(name: String, combo: KeyCombo, action: String, description: String, context: KeyContext) -> Self {
        Self {
            name,
            key: combo,
            action,
            description,
            context,
            enabled: true,
        }
    }

    pub fn with_enabled(mut self, enabled: bool) -> Self {
        self.enabled = enabled;
        self
    }
}

pub struct KeyBindingManager {
    profiles: HashMap<String, KeyBindingProfile>,
    current_profile: String,
    global_bindings: HashMap<String, Vec<KeyBinding>>,
    context_bindings: HashMap<KeyContext, Vec<KeyBinding>>,
    profiles_dir: PathBuf,
}

impl KeyBindingManager {
    pub fn new() -> Self {
        let mut manager = Self {
            profiles: HashMap::new(),
            current_profile: "default".to_string(),
            global_bindings: HashMap::new(),
            context_bindings: HashMap::new(),
            profiles_dir: dirs::config_dir()
                .unwrap_or_else(|| PathBuf::from("."))
                .join("cli-accelerator")
                .join("keybindings"),
        };

        // Load built-in profiles
        manager.load_builtin_profiles();
        
        manager
    }

    fn load_builtin_profiles(&mut self) {
        self.profiles.insert("default".to_string(), Self::default_profile());
        self.profiles.insert("vim".to_string(), Self::vim_profile());
        self.profiles.insert("emacs".to_string(), Self::emacs_profile());
        self.profiles.insert("vscode".to_string(), Self::vscode_profile());
    }

    fn default_profile() -> KeyBindingProfile {
        KeyBindingProfile {
            name: "default".to_string(),
            display_name: "Default".to_string(),
            description: "Default key bindings".to_string(),
            bindings: vec![
                // Global bindings
                KeyBinding::new(
                    "quit".to_string(),
                    KeyCombo::from_string("Ctrl+C").unwrap(),
                    "quit".to_string(),
                    "Quit the application".to_string(),
                    KeyContext::Global,
                ),
                KeyBinding::new(
                    "clear_output".to_string(),
                    KeyCombo::from_string("Ctrl+L").unwrap(),
                    "clear_output".to_string(),
                    "Clear output panel".to_string(),
                    KeyContext::Global,
                ),
                KeyBinding::new(
                    "save_session".to_string(),
                    KeyCombo::from_string("Ctrl+S").unwrap(),
                    "save_session".to_string(),
                    "Save current session".to_string(),
                    KeyContext::Global,
                ),
                KeyBinding::new(
                    "load_session".to_string(),
                    KeyCombo::from_string("Ctrl+O").unwrap(),
                    "load_session".to_string(),
                    "Load saved session".to_string(),
                    KeyContext::Global,
                ),
                KeyBinding::new(
                    "search".to_string(),
                    KeyCombo::from_string("/").unwrap(),
                    "toggle_search".to_string(),
                    "Toggle search bar".to_string(),
                    KeyContext::Global,
                ),
                KeyBinding::new(
                    "help".to_string(),
                    KeyCombo::from_string("F1").unwrap(),
                    "toggle_help".to_string(),
                    "Show/hide help".to_string(),
                    KeyContext::Global,
                ),
                KeyBinding::new(
                    "command_palette".to_string(),
                    KeyCombo::from_string("F2").unwrap(),
                    "toggle_command_palette".to_string(),
                    "Show command palette".to_string(),
                    KeyContext::Global,
                ),
                
                // Tab switching
                KeyBinding::new(
                    "tab_output".to_string(),
                    KeyCombo::from_string("F3").unwrap(),
                    "switch_tab_output".to_string(),
                    "Switch to output tab".to_string(),
                    KeyContext::Global,
                ),
                KeyBinding::new(
                    "tab_jobs".to_string(),
                    KeyCombo::from_string("F4").unwrap(),
                    "switch_tab_jobs".to_string(),
                    "Switch to jobs tab".to_string(),
                    KeyContext::Global,
                ),
                KeyBinding::new(
                    "tab_history".to_string(),
                    KeyCombo::from_string("F5").unwrap(),
                    "switch_tab_history".to_string(),
                    "Switch to history tab".to_string(),
                    KeyContext::Global,
                ),
                KeyBinding::new(
                    "tab_settings".to_string(),
                    KeyCombo::from_string("F6").unwrap(),
                    "switch_tab_settings".to_string(),
                    "Switch to settings tab".to_string(),
                    KeyContext::Global,
                ),
                KeyBinding::new(
                    "next_tab".to_string(),
                    KeyCombo::from_string("Tab").unwrap(),
                    "next_tab".to_string(),
                    "Switch to next tab".to_string(),
                    KeyContext::Global,
                ),
                KeyBinding::new(
                    "prev_tab".to_string(),
                    KeyCombo::from_string("Shift+Tab").unwrap(),
                    "prev_tab".to_string(),
                    "Switch to previous tab".to_string(),
                    KeyContext::Global,
                ),
                
                // Navigation
                KeyBinding::new(
                    "scroll_up".to_string(),
                    KeyCombo::from_string("Up").unwrap(),
                    "scroll_up".to_string(),
                    "Scroll up".to_string(),
                    KeyContext::OutputPanel,
                ),
                KeyBinding::new(
                    "scroll_down".to_string(),
                    KeyCombo::from_string("Down").unwrap(),
                    "scroll_down".to_string(),
                    "Scroll down".to_string(),
                    KeyContext::OutputPanel,
                ),
                KeyBinding::new(
                    "page_up".to_string(),
                    KeyCombo::from_string("PageUp").unwrap(),
                    "page_up".to_string(),
                    "Page up".to_string(),
                    KeyContext::OutputPanel,
                ),
                KeyBinding::new(
                    "page_down".to_string(),
                    KeyCombo::from_string("PageDown").unwrap(),
                    "page_down".to_string(),
                    "Page down".to_string(),
                    KeyContext::OutputPanel,
                ),
                KeyBinding::new(
                    "home".to_string(),
                    KeyCombo::from_string("Home").unwrap(),
                    "scroll_to_top".to_string(),
                    "Scroll to top".to_string(),
                    KeyContext::OutputPanel,
                ),
                KeyBinding::new(
                    "end".to_string(),
                    KeyCombo::from_string("End").unwrap(),
                    "scroll_to_bottom".to_string(),
                    "Scroll to bottom".to_string(),
                    KeyContext::OutputPanel,
                ),
                
                // Job management
                KeyBinding::new(
                    "cancel_job".to_string(),
                    KeyCombo::from_string("Ctrl+K").unwrap(),
                    "cancel_selected_job".to_string(),
                    "Cancel selected job".to_string(),
                    KeyContext::Global,
                ),
                KeyBinding::new(
                    "focus_jobs".to_string(),
                    KeyCombo::from_string("Ctrl+J").unwrap(),
                    "focus_job_list".to_string(),
                    "Focus job list".to_string(),
                    KeyContext::Global,
                ),
                KeyBinding::new(
                    "toggle_job_details".to_string(),
                    KeyCombo::from_string("Ctrl+D").unwrap(),
                    "toggle_job_details".to_string(),
                    "Toggle job details".to_string(),
                    KeyContext::JobList,
                ),
                
                // Command input
                KeyBinding::new(
                    "execute_command".to_string(),
                    KeyCombo::from_string("Enter").unwrap(),
                    "execute_command".to_string(),
                    "Execute command".to_string(),
                    KeyContext::CommandInput,
                ),
                KeyBinding::new(
                    "command_history_up".to_string(),
                    KeyCombo::from_string("Up").unwrap(),
                    "command_history_up".to_string(),
                    "Previous command in history".to_string(),
                    KeyContext::CommandInput,
                ),
                KeyBinding::new(
                    "command_history_down".to_string(),
                    KeyCombo::from_string("Down").unwrap(),
                    "command_history_down".to_string(),
                    "Next command in history".to_string(),
                    KeyContext::CommandInput,
                ),
                KeyBinding::new(
                    "autocomplete".to_string(),
                    KeyCombo::from_string("Tab").unwrap(),
                    "toggle_autocomplete".to_string(),
                    "Toggle autocomplete".to_string(),
                    KeyContext::CommandInput,
                ),
            ],
        }
    }

    fn vim_profile() -> KeyBindingProfile {
        KeyBindingProfile {
            name: "vim".to_string(),
            display_name: "Vim".to_string(),
            description: "Vim-inspired key bindings".to_string(),
            bindings: vec![
                KeyBinding::new(
                    "quit".to_string(),
                    KeyCombo::from_string("Ctrl+C").unwrap(),
                    "quit".to_string(),
                    "Quit the application".to_string(),
                    KeyContext::Global,
                ),
                KeyBinding::new(
                    "scroll_up".to_string(),
                    KeyCombo::from_string("K").unwrap(),
                    "scroll_up".to_string(),
                    "Scroll up".to_string(),
                    KeyContext::OutputPanel,
                ),
                KeyBinding::new(
                    "scroll_down".to_string(),
                    KeyCombo::from_string("J").unwrap(),
                    "scroll_down".to_string(),
                    "Scroll down".to_string(),
                    KeyContext::OutputPanel,
                ),
                KeyBinding::new(
                    "page_up".to_string(),
                    KeyCombo::from_string("Ctrl+U").unwrap(),
                    "page_up".to_string(),
                    "Page up".to_string(),
                    KeyContext::OutputPanel,
                ),
                KeyBinding::new(
                    "page_down".to_string(),
                    KeyCombo::from_string("Ctrl+D").unwrap(),
                    "page_down".to_string(),
                    "Page down".to_string(),
                    KeyContext::OutputPanel,
                ),
                KeyBinding::new(
                    "search".to_string(),
                    KeyCombo::from_string("/").unwrap(),
                    "toggle_search".to_string(),
                    "Search forward".to_string(),
                    KeyContext::Global,
                ),
                KeyBinding::new(
                    "search_reverse".to_string(),
                    KeyCombo::from_string("?").unwrap(),
                    "toggle_search_reverse".to_string(),
                    "Search backward".to_string(),
                    KeyContext::Global,
                ),
                KeyBinding::new(
                    "next_result".to_string(),
                    KeyCombo::from_string("N").unwrap(),
                    "next_search_result".to_string(),
                    "Next search result".to_string(),
                    KeyContext::Global,
                ),
                KeyBinding::new(
                    "prev_result".to_string(),
                    KeyCombo::from_string("Shift+N").unwrap(),
                    "prev_search_result".to_string(),
                    "Previous search result".to_string(),
                    KeyContext::Global,
                ),
            ],
        }
    }

    fn emacs_profile() -> KeyBindingProfile {
        KeyBindingProfile {
            name: "emacs".to_string(),
            display_name: "Emacs".to_string(),
            description: "Emacs-inspired key bindings".to_string(),
            bindings: vec![
                KeyBinding::new(
                    "quit".to_string(),
                    KeyCombo::from_string("Ctrl+X Ctrl+C").unwrap(),
                    "quit".to_string(),
                    "Quit the application".to_string(),
                    KeyContext::Global,
                ),
                KeyBinding::new(
                    "scroll_up".to_string(),
                    KeyCombo::from_string("Ctrl+P").unwrap(),
                    "scroll_up".to_string(),
                    "Scroll up".to_string(),
                    KeyContext::OutputPanel,
                ),
                KeyBinding::new(
                    "scroll_down".to_string(),
                    KeyCombo::from_string("Ctrl+N").unwrap(),
                    "scroll_down".to_string(),
                    "Scroll down".to_string(),
                    KeyContext::OutputPanel,
                ),
                KeyBinding::new(
                    "page_up".to_string(),
                    KeyCombo::from_string("Alt+V").unwrap(),
                    "page_up".to_string(),
                    "Page up".to_string(),
                    KeyContext::OutputPanel,
                ),
                KeyBinding::new(
                    "page_down".to_string(),
                    KeyCombo::from_string("Ctrl+V").unwrap(),
                    "page_down".to_string(),
                    "Page down".to_string(),
                    KeyContext::OutputPanel,
                ),
                KeyBinding::new(
                    "search".to_string(),
                    KeyCombo::from_string("Ctrl+S").unwrap(),
                    "toggle_search".to_string(),
                    "Search forward".to_string(),
                    KeyContext::Global,
                ),
                KeyBinding::new(
                    "beginning_of_line".to_string(),
                    KeyCombo::from_string("Ctrl+A").unwrap(),
                    "beginning_of_line".to_string(),
                    "Go to beginning of line".to_string(),
                    KeyContext::CommandInput,
                ),
                KeyBinding::new(
                    "end_of_line".to_string(),
                    KeyCombo::from_string("Ctrl+E").unwrap(),
                    "end_of_line".to_string(),
                    "Go to end of line".to_string(),
                    KeyContext::CommandInput,
                ),
            ],
        }
    }

    fn vscode_profile() -> KeyBindingProfile {
        KeyBindingProfile {
            name: "vscode".to_string(),
            display_name: "VS Code".to_string(),
            description: "VS Code-inspired key bindings".to_string(),
            bindings: vec![
                KeyBinding::new(
                    "quit".to_string(),
                    KeyCombo::from_string("Ctrl+Q").unwrap(),
                    "quit".to_string(),
                    "Quit the application".to_string(),
                    KeyContext::Global,
                ),
                KeyBinding::new(
                    "command_palette".to_string(),
                    KeyCombo::from_string("Ctrl+Shift+P").unwrap(),
                    "toggle_command_palette".to_string(),
                    "Show command palette".to_string(),
                    KeyContext::Global,
                ),
                KeyBinding::new(
                    "search".to_string(),
                    KeyCombo::from_string("Ctrl+F").unwrap(),
                    "toggle_search".to_string(),
                    "Find".to_string(),
                    KeyContext::Global,
                ),
                KeyBinding::new(
                    "save".to_string(),
                    KeyCombo::from_string("Ctrl+S").unwrap(),
                    "save_session".to_string(),
                    "Save session".to_string(),
                    KeyContext::Global,
                ),
                KeyBinding::new(
                    "open".to_string(),
                    KeyCombo::from_string("Ctrl+O").unwrap(),
                    "load_session".to_string(),
                    "Load session".to_string(),
                    KeyContext::Global,
                ),
                KeyBinding::new(
                    "toggle_terminal".to_string(),
                    KeyCombo::from_string("Ctrl+`").unwrap(),
                    "focus_command_input".to_string(),
                    "Focus command input".to_string(),
                    KeyContext::Global,
                ),
            ],
        }
    }

    pub async fn load_profiles(&mut self) -> Result<(), Box<dyn std::error::Error>> {
        if !self.profiles_dir.exists() {
            fs::create_dir_all(&self.profiles_dir).await?;
            return Ok(());
        }

        let mut entries = fs::read_dir(&self.profiles_dir).await?;
        
        while let Some(entry) = entries.next_entry().await? {
            let path = entry.path();
            
            if path.extension().and_then(|s| s.to_str()) == Some("toml") {
                if let Err(e) = self.load_profile_from_file(&path).await {
                    error!("Failed to load keybinding profile from {:?}: {}", path, e);
                }
            }
        }

        info!("Loaded custom keybinding profiles");
        Ok(())
    }

    async fn load_profile_from_file(&mut self, path: &PathBuf) -> Result<(), Box<dyn std::error::Error>> {
        let content = fs::read_to_string(path).await?;
        let profile: KeyBindingProfile = toml::from_str(&content)?;
        
        self.profiles.insert(profile.name.clone(), profile);
        info!("Loaded keybinding profile: {}", path.display());
        
        Ok(())
    }

    pub async fn save_profile(&self, profile: &KeyBindingProfile) -> Result<(), Box<dyn std::error::Error>> {
        fs::create_dir_all(&self.profiles_dir).await?;
        
        let profile_path = self.profiles_dir.join(format!("{}.toml", profile.name));
        let content = toml::to_string_pretty(profile)?;
        
        fs::write(&profile_path, content).await?;
        info!("Saved keybinding profile: {}", profile.name);
        
        Ok(())
    }

    pub fn set_current_profile(&mut self, profile_name: &str) -> Result<(), Box<dyn std::error::Error>> {
        if !self.profiles.contains_key(profile_name) {
            return Err(format!("Keybinding profile not found: {}", profile_name).into());
        }
        
        self.current_profile = profile_name.to_string();
        self.rebuild_bindings();
        
        info!("Switched to keybinding profile: {}", profile_name);
        Ok(())
    }

    fn rebuild_bindings(&mut self) {
        self.global_bindings.clear();
        self.context_bindings.clear();

        if let Some(profile) = self.profiles.get(&self.current_profile) {
            for binding in &profile.bindings {
                if !binding.enabled {
                    continue;
                }

                match &binding.context {
                    KeyContext::Global => {
                        self.global_bindings
                            .entry(binding.action.clone())
                            .or_insert_with(Vec::new)
                            .push(binding.clone());
                    }
                    context => {
                        self.context_bindings
                            .entry(context.clone())
                            .or_insert_with(Vec::new)
                            .push(binding.clone());
                    }
                }
            }
        }
    }

    pub fn get_binding_for_action(&self, action: &str, context: Option<&KeyContext>) -> Option<&KeyBinding> {
        // Check context-specific bindings first
        if let Some(context) = context {
            if let Some(bindings) = self.context_bindings.get(context) {
                if let Some(binding) = bindings.iter().find(|b| b.action == action) {
                    return Some(binding);
                }
            }
        }

        // Fall back to global bindings
        self.global_bindings.get(action).and_then(|bindings| bindings.first())
    }

    pub fn get_action_for_key(&self, modifiers: &[Modifier], key: &str, context: Option<&KeyContext>) -> Option<String> {
        // Check context-specific bindings first
        if let Some(context) = context {
            if let Some(bindings) = self.context_bindings.get(context) {
                if let Some(binding) = bindings.iter().find(|b| b.key.matches(modifiers, key)) {
                    return Some(binding.action.clone());
                }
            }
        }

        // Fall back to global bindings
        for bindings in self.global_bindings.values() {
            if let Some(binding) = bindings.iter().find(|b| b.key.matches(modifiers, key)) {
                return Some(binding.action.clone());
            }
        }

        None
    }

    pub fn list_profiles(&self) -> Vec<&KeyBindingProfile> {
        self.profiles.values().collect()
    }

    pub fn get_current_profile(&self) -> Option<&KeyBindingProfile> {
        self.profiles.get(&self.current_profile)
    }

    pub fn add_binding(&mut self, binding: KeyBinding) -> Result<(), Box<dyn std::error::Error>> {
        if let Some(profile) = self.profiles.get_mut(&self.current_profile) {
            profile.bindings.push(binding);
            self.rebuild_bindings();
            Ok(())
        } else {
            Err("Current profile not found".into())
        }
    }

    pub fn remove_binding(&mut self, action: &str) -> Result<(), Box<dyn std::error::Error>> {
        if let Some(profile) = self.profiles.get_mut(&self.current_profile) {
            profile.bindings.retain(|b| b.action != action);
            self.rebuild_bindings();
            Ok(())
        } else {
            Err("Current profile not found".into())
        }
    }

    pub fn create_custom_profile(&mut self, name: String, base_profile: &str) -> Result<(), Box<dyn std::error::Error>> {
        let base = self.profiles.get(base_profile)
            .ok_or_else(|| format!("Base profile not found: {}", base_profile))?
            .clone();
        
        let mut custom_profile = base;
        custom_profile.name = name.clone();
        custom_profile.display_name = format!("Custom {}", name);
        custom_profile.description = format!("Custom profile based on {}", base_profile);
        
        self.profiles.insert(name, custom_profile);
        
        Ok(())
    }

    pub fn export_profile(&self, profile_name: &str) -> Result<String, Box<dyn std::error::Error>> {
        let profile = self.profiles.get(profile_name)
            .ok_or_else(|| format!("Profile not found: {}", profile_name))?;
        
        toml::to_string_pretty(profile).map_err(Into::into)
    }

    pub fn import_profile(&mut self, profile_str: &str) -> Result<String, Box<dyn std::error::Error>> {
        let profile: KeyBindingProfile = toml::from_str(profile_str)?;
        let name = profile.name.clone();
        
        self.profiles.insert(name.clone(), profile);
        
        info!("Imported keybinding profile: {}", name);
        Ok(name)
    }
}

impl Default for KeyBindingManager {
    fn default() -> Self {
        let mut manager = Self::new();
        manager.rebuild_bindings();
        manager
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_key_combo_from_string() {
        let combo = KeyCombo::from_string("Ctrl+C").unwrap();
        assert_eq!(combo.modifiers, vec![Modifier::Ctrl]);
        assert_eq!(combo.key, "C");
        assert_eq!(combo.to_string(), "Ctrl+C");

        let combo = KeyCombo::from_string("Ctrl+Shift+Alt+X").unwrap();
        assert_eq!(combo.modifiers.len(), 3);
        assert_eq!(combo.key, "X");
    }

    #[test]
    fn test_key_combo_matches() {
        let combo = KeyCombo::from_string("Ctrl+C").unwrap();
        
        assert!(combo.matches(&[Modifier::Ctrl], "C"));
        assert!(!combo.matches(&[Modifier::Ctrl], "c")); // Case insensitive for key
        assert!(!combo.matches(&[Modifier::Alt], "C"));
        assert!(!combo.matches(&[Modifier::Ctrl, Modifier::Alt], "C"));
    }

    #[test]
    fn test_default_profile() {
        let profile = KeyBindingManager::default_profile();
        assert_eq!(profile.name, "default");
        assert!(!profile.bindings.is_empty());
        
        // Check for specific bindings
        let quit_binding = profile.bindings.iter().find(|b| b.action == "quit");
        assert!(quit_binding.is_some());
        assert_eq!(quit_binding.unwrap().key.to_string(), "Ctrl+C");
    }

    #[test]
    fn test_key_binding_manager() {
        let mut manager = KeyBindingManager::new();
        
        assert!(manager.get_current_profile().is_some());
        assert_eq!(manager.get_current_profile().unwrap().name, "default");
        
        // Test action lookup
        let binding = manager.get_binding_for_action("quit", None);
        assert!(binding.is_some());
        assert_eq!(binding.unwrap().key.to_string(), "Ctrl+C");
        
        // Test key lookup
        let action = manager.get_action_for_key(&[Modifier::Ctrl], "C", None);
        assert_eq!(action, Some("quit".to_string()));
    }

    #[test]
    fn test_profile_switching() {
        let mut manager = KeyBindingManager::new();
        
        manager.set_current_profile("vim").unwrap();
        assert_eq!(manager.get_current_profile().unwrap().name, "vim");
        
        // Check vim-specific binding
        let binding = manager.get_binding_for_action("scroll_up", Some(&KeyContext::OutputPanel));
        assert!(binding.is_some());
        assert_eq!(binding.unwrap().key.to_string(), "K");
    }

    #[test]
    fn test_profile_export_import() {
        let manager = KeyBindingManager::new();
        let profile = manager.get_current_profile().unwrap();
        
        let exported = manager.export_profile("default").unwrap();
        let mut new_manager = KeyBindingManager::new();
        let imported_name = new_manager.import_profile(&exported).unwrap();
        
        assert_eq!(imported_name, "default");
    }
}
