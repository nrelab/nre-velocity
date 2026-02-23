use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::sync::Arc;
use tokio::sync::{RwLock, broadcast};
use tracing::{debug, error, info, warn};
use uuid::Uuid;

pub type StateChangeNotifier = broadcast::Sender<StateChange>;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StateChange {
    pub key: String,
    pub old_value: Option<serde_json::Value>,
    pub new_value: serde_json::Value,
    pub timestamp: std::time::SystemTime,
    pub source: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StateSnapshot {
    pub data: HashMap<String, serde_json::Value>,
    pub timestamp: std::time::SystemTime,
    pub version: u64,
}

#[derive(Debug, Clone)]
pub struct StateConfig {
    pub max_history: usize,
    pub auto_save: bool,
    pub persistence_enabled: bool,
    pub persistence_path: Option<String>,
}

impl Default for StateConfig {
    fn default() -> Self {
        Self {
            max_history: 1000,
            auto_save: true,
            persistence_enabled: false,
            persistence_path: None,
        }
    }
}

pub struct StateManager {
    config: StateConfig,
    state: Arc<RwLock<HashMap<String, serde_json::Value>>>,
    history: Arc<RwLock<Vec<StateChange>>>,
    subscribers: Arc<RwLock<HashMap<Uuid, StateSubscriber>>>,
    change_notifier: StateChangeNotifier,
    version: Arc<RwLock<u64>>,
}

#[derive(Debug, Clone)]
struct StateSubscriber {
    id: Uuid,
    name: String,
    key_pattern: Option<String>,
    created_at: std::time::SystemTime,
    changes_received: u64,
}

impl StateManager {
    pub fn new(config: StateConfig) -> Self {
        let (change_notifier, _) = broadcast::channel(1000);
        
        Self {
            config,
            state: Arc::new(RwLock::new(HashMap::new())),
            history: Arc::new(RwLock::new(Vec::new())),
            subscribers: Arc::new(RwLock::new(HashMap::new())),
            change_notifier,
            version: Arc::new(RwLock::new(0)),
        }
    }

    pub async fn get(&self, key: &str) -> Option<serde_json::Value> {
        let state = self.state.read().await;
        state.get(key).cloned()
    }

    pub async fn set(&self, key: String, value: serde_json::Value, source: String) -> Result<(), Box<dyn std::error::Error>> {
        let old_value = self.get(&key).await;
        
        // Update state
        {
            let mut state = self.state.write().await;
            state.insert(key.clone(), value.clone());
        }

        // Update version
        {
            let mut version = self.version.write().await;
            *version += 1;
        }

        // Create state change
        let change = StateChange {
            key: key.clone(),
            old_value,
            new_value: value.clone(),
            timestamp: std::time::SystemTime::now(),
            source,
        };

        // Add to history
        {
            let mut history = self.history.write().await;
            history.push(change.clone());
            
            // Limit history size
            if history.len() > self.config.max_history {
                history.remove(0);
            }
        }

        // Notify subscribers
        if let Err(e) = self.change_notifier.send(change.clone()) {
            warn!("Failed to notify subscribers: {}", e);
        }

        // Notify key-specific subscribers
        self.notify_key_subscribers(&key, &change).await;

        debug!("State updated: {} = {:?}", key, value);

        // Auto-save if enabled
        if self.config.auto_save && self.config.persistence_enabled {
            if let Err(e) = self.save_state().await {
                error!("Failed to auto-save state: {}", e);
            }
        }

        Ok(())
    }

    pub async fn delete(&self, key: &str, source: String) -> Result<Option<serde_json::Value>, Box<dyn std::error::Error>> {
        let old_value = self.get(key).await;
        
        if old_value.is_some() {
            // Remove from state
            {
                let mut state = self.state.write().await;
                state.remove(key);
            }

            // Update version
            {
                let mut version = self.version.write().await;
                *version += 1;
            }

            // Create state change
            let change = StateChange {
                key: key.to_string(),
                old_value: old_value.clone(),
                new_value: serde_json::Value::Null,
                timestamp: std::time::SystemTime::now(),
                source,
            };

            // Add to history
            {
                let mut history = self.history.write().await;
                history.push(change.clone());
                
                // Limit history size
                if history.len() > self.config.max_history {
                    history.remove(0);
                }
            }

            // Notify subscribers
            if let Err(e) = self.change_notifier.send(change.clone()) {
                warn!("Failed to notify subscribers: {}", e);
            }

            // Notify key-specific subscribers
            self.notify_key_subscribers(key, &change).await;

            debug!("State deleted: {}", key);

            // Auto-save if enabled
            if self.config.auto_save && self.config.persistence_enabled {
                if let Err(e) = self.save_state().await {
                    error!("Failed to auto-save state: {}", e);
                }
            }
        }

        Ok(old_value)
    }

    pub async fn exists(&self, key: &str) -> bool {
        let state = self.state.read().await;
        state.contains_key(key)
    }

    pub async fn keys(&self) -> Vec<String> {
        let state = self.state.read().await;
        state.keys().cloned().collect()
    }

    pub async fn clear(&self, source: String) -> Result<(), Box<dyn std::error::Error>> {
        let keys: Vec<String> = self.keys().await;
        
        for key in keys {
            self.delete(&key, source.clone()).await?;
        }

        info!("State cleared");

        Ok(())
    }

    pub async fn get_snapshot(&self) -> StateSnapshot {
        let state = self.state.read().await;
        let version = *self.version.read().await;
        
        StateSnapshot {
            data: state.clone(),
            timestamp: std::time::SystemTime::now(),
            version,
        }
    }

    pub async fn restore_snapshot(&self, snapshot: StateSnapshot, source: String) -> Result<(), Box<dyn std::error::Error>> {
        // Clear current state
        self.clear(source.clone()).await?;

        // Restore state from snapshot
        for (key, value) in snapshot.data {
            self.set(key, value, source.clone()).await?;
        }

        // Update version
        {
            let mut version = self.version.write().await;
            *version = snapshot.version;
        }

        info!("State restored from snapshot version {}", snapshot.version);

        Ok(())
    }

    pub async fn subscribe(&self) -> broadcast::Receiver<StateChange> {
        self.change_notifier.subscribe()
    }

    pub async fn subscribe_key(&self, key: String, name: String) -> Uuid {
        let subscriber_id = Uuid::new_v4();
        
        let subscriber = StateSubscriber {
            id: subscriber_id,
            name,
            key_pattern: Some(key),
            created_at: std::time::SystemTime::now(),
            changes_received: 0,
        };

        {
            let mut subscribers = self.subscribers.write().await;
            subscribers.insert(subscriber_id, subscriber);
        }

        info!("Key subscriber added: {} for key: {}", subscriber_id, key);

        subscriber_id
    }

    async fn notify_key_subscribers(&self, key: &str, change: &StateChange) {
        let subscribers = self.subscribers.read().await;
        
        for subscriber in subscribers.values() {
            if let Some(pattern) = &subscriber.key_pattern {
                if key.contains(pattern) {
                    // In a real implementation, you would send the change to the subscriber
                    // For now, we just update their metrics
                    debug!("Notifying subscriber {} of key change", subscriber.id);
                }
            }
        }
    }

    pub async fn get_history(&self, limit: Option<usize>) -> Vec<StateChange> {
        let history = self.history.read().await;
        
        match limit {
            Some(limit) => history.iter().rev().take(limit).cloned().collect(),
            None => history.clone(),
        }
    }

    pub async fn get_key_history(&self, key: &str, limit: Option<usize>) -> Vec<StateChange> {
        let history = self.history.read().await;
        
        let key_history: Vec<StateChange> = history
            .iter()
            .filter(|change| change.key == key)
            .cloned()
            .collect();

        match limit {
            Some(limit) => key_history.into_iter().rev().take(limit).collect(),
            None => key_history,
        }
    }

    pub async fn get_version(&self) -> u64 {
        *self.version.read().await
    }

    async fn save_state(&self) -> Result<(), Box<dyn std::error::Error>> {
        if let Some(path) = &self.config.persistence_path {
            let snapshot = self.get_snapshot().await;
            let json = serde_json::to_string_pretty(&snapshot)?;
            
            tokio::fs::write(path, json).await?;
            
            debug!("State saved to: {}", path);
        }
        
        Ok(())
    }

    pub async fn load_state(&self) -> Result<(), Box<dyn std::error::Error>> {
        if let Some(path) = &self.config.persistence_path {
            if tokio::fs::metadata(path).await.is_ok() {
                let content = tokio::fs::read_to_string(path).await?;
                let snapshot: StateSnapshot = serde_json::from_str(&content)?;
                
                self.restore_snapshot(snapshot, "persistence".to_string()).await?;
                
                info!("State loaded from: {}", path);
            }
        }
        
        Ok(())
    }

    pub async fn get_metrics(&self) -> StateMetrics {
        let state = self.state.read().await;
        let history = self.history.read().await;
        let subscribers = self.subscribers.read().await;
        let version = *self.version.read().await;
        
        StateMetrics {
            keys_count: state.len(),
            history_size: history.len(),
            subscribers_count: subscribers.len(),
            version,
            last_change: history.last().map(|c| c.timestamp),
        }
    }

    pub async fn cleanup(&self) {
        info!("Cleaning up state manager");
        
        // Save state if auto-save is enabled
        if self.config.auto_save && self.config.persistence_enabled {
            if let Err(e) = self.save_state().await {
                error!("Failed to save state during cleanup: {}", e);
            }
        }
        
        // Clear subscribers
        self.subscribers.write().await.clear();
        
        info!("State manager cleanup complete");
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StateMetrics {
    pub keys_count: usize,
    pub history_size: usize,
    pub subscribers_count: usize,
    pub version: u64,
    pub last_change: Option<std::time::SystemTime>,
}

pub trait State: Send + Sync {
    async fn get(&self, key: &str) -> Option<serde_json::Value>;
    async fn set(&self, key: String, value: serde_json::Value, source: String) -> Result<(), Box<dyn std::error::Error>>;
    async fn delete(&self, key: &str, source: String) -> Result<Option<serde_json::Value>, Box<dyn std::error::Error>>;
    async fn exists(&self, key: &str) -> bool;
    async fn keys(&self) -> Vec<String>;
    async fn clear(&self, source: String) -> Result<(), Box<dyn std::error::Error>>;
}

impl State for StateManager {
    async fn get(&self, key: &str) -> Option<serde_json::Value> {
        self.get(key).await
    }

    async fn set(&self, key: String, value: serde_json::Value, source: String) -> Result<(), Box<dyn std::error::Error>> {
        self.set(key, value, source).await
    }

    async fn delete(&self, key: &str, source: String) -> Result<Option<serde_json::Value>, Box<dyn std::error::Error>> {
        self.delete(key, source).await
    }

    async fn exists(&self, key: &str) -> bool {
        self.exists(key).await
    }

    async fn keys(&self) -> Vec<String> {
        self.keys().await
    }

    async fn clear(&self, source: String) -> Result<(), Box<dyn std::error::Error>> {
        self.clear(source).await
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn test_state_manager_basic() {
        let config = StateConfig::default();
        let state_manager = StateManager::new(config);
        
        // Test set and get
        state_manager.set(
            "test_key".to_string(),
            serde_json::json!("test_value"),
            "test".to_string(),
        ).await.unwrap();
        
        let value = state_manager.get("test_key").await;
        assert_eq!(value, Some(serde_json::json!("test_value")));
        
        // Test exists
        assert!(state_manager.exists("test_key").await);
        assert!(!state_manager.exists("nonexistent").await);
        
        // Test delete
        let deleted = state_manager.delete("test_key", "test".to_string()).await.unwrap();
        assert_eq!(deleted, Some(serde_json::json!("test_value")));
        
        assert!(!state_manager.exists("test_key").await);
    }

    #[tokio::test]
    async fn test_state_history() {
        let config = StateConfig::default();
        let state_manager = StateManager::new(config);
        
        // Make some changes
        state_manager.set(
            "key1".to_string(),
            serde_json::json!("value1"),
            "test".to_string(),
        ).await.unwrap();
        
        state_manager.set(
            "key1".to_string(),
            serde_json::json!("value2"),
            "test".to_string(),
        ).await.unwrap();
        
        // Check history
        let history = state_manager.get_history(None).await;
        assert_eq!(history.len(), 2);
        
        let key_history = state_manager.get_key_history("key1", None).await;
        assert_eq!(key_history.len(), 2);
    }

    #[tokio::test]
    async fn test_state_snapshot() {
        let config = StateConfig::default();
        let state_manager = StateManager::new(config);
        
        // Add some data
        state_manager.set(
            "key1".to_string(),
            serde_json::json!("value1"),
            "test".to_string(),
        ).await.unwrap();
        
        state_manager.set(
            "key2".to_string(),
            serde_json::json!("value2"),
            "test".to_string(),
        ).await.unwrap();
        
        // Create snapshot
        let snapshot = state_manager.get_snapshot().await;
        assert_eq!(snapshot.data.len(), 2);
        assert!(snapshot.data.contains_key("key1"));
        assert!(snapshot.data.contains_key("key2"));
        
        // Clear and restore
        state_manager.clear("test".to_string()).await.unwrap();
        assert_eq!(state_manager.keys().await.len(), 0);
        
        state_manager.restore_snapshot(snapshot, "test".to_string()).await.unwrap();
        assert_eq!(state_manager.keys().await.len(), 2);
    }
}
