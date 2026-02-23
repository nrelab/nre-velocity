use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::sync::Arc;
use std::time::{Duration, SystemTime, UNIX_EPOCH};
use tokio::sync::RwLock;
use tracing::{debug, warn};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CacheEntry {
    pub value: serde_json::Value,
    pub created_at: SystemTime,
    pub expires_at: Option<SystemTime>,
    pub access_count: u64,
    pub last_accessed: SystemTime,
    pub size_bytes: usize,
}

impl CacheEntry {
    pub fn new(value: serde_json::Value, ttl: Option<Duration>) -> Self {
        let now = SystemTime::now();
        let size_bytes = value.to_string().len();
        
        Self {
            value,
            created_at: now,
            expires_at: ttl.map(|duration| now + duration),
            access_count: 0,
            last_accessed: now,
            size_bytes,
        }
    }

    pub fn is_expired(&self) -> bool {
        if let Some(expires_at) = self.expires_at {
            SystemTime::now() > expires_at
        } else {
            false
        }
    }

    pub fn access(&mut self) {
        self.access_count += 1;
        self.last_accessed = SystemTime::now();
    }

    pub fn age(&self) -> Duration {
        SystemTime::now().duration_since(self.created_at).unwrap_or_default()
    }

    pub fn time_since_last_access(&self) -> Duration {
        SystemTime::now().duration_since(self.last_accessed).unwrap_or_default()
    }
}

#[derive(Debug, Clone)]
pub struct CacheConfig {
    pub max_entries: usize,
    pub max_size_bytes: usize,
    pub default_ttl: Option<Duration>,
    pub cleanup_interval: Duration,
    pub eviction_policy: EvictionPolicy,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum EvictionPolicy {
    LRU,          // Least Recently Used
    LFU,          // Least Frequently Used
    FIFO,         // First In First Out
    TTL,          // Time To Live
    Size,         // Largest entries first
}

impl Default for CacheConfig {
    fn default() -> Self {
        Self {
            max_entries: 1000,
            max_size_bytes: 100 * 1024 * 1024, // 100MB
            default_ttl: Some(Duration::from_secs(3600)), // 1 hour
            cleanup_interval: Duration::from_secs(300), // 5 minutes
            eviction_policy: EvictionPolicy::LRU,
        }
    }
}

#[derive(Debug, Clone)]
pub struct CacheMetrics {
    pub hits: u64,
    pub misses: u64,
    pub entries: usize,
    pub size_bytes: usize,
    pub hit_rate: f64,
}

pub struct Cache {
    config: CacheConfig,
    entries: Arc<RwLock<HashMap<String, CacheEntry>>>,
    metrics: Arc<RwLock<CacheMetrics>>,
    access_order: Arc<RwLock<Vec<String>>>,
}

impl Cache {
    pub fn new(config: CacheConfig) -> Self {
        Self {
            config,
            entries: Arc::new(RwLock::new(HashMap::new())),
            metrics: Arc::new(RwLock::new(CacheMetrics {
                hits: 0,
                misses: 0,
                entries: 0,
                size_bytes: 0,
                hit_rate: 0.0,
            })),
            access_order: Arc::new(RwLock::new(Vec::new())),
        }
    }

    pub async fn get(&self, key: &str) -> Option<serde_json::Value> {
        let mut entries = self.entries.write().await;
        
        if let Some(entry) = entries.get_mut(key) {
            if entry.is_expired() {
                // Remove expired entry
                entries.remove(key);
                self.update_metrics_miss().await;
                return None;
            }
            
            // Update access info
            entry.access();
            
            // Update access order for LRU
            self.update_access_order(key).await;
            
            self.update_metrics_hit().await;
            
            debug!("Cache hit for key: {}", key);
            Some(entry.value.clone())
        } else {
            self.update_metrics_miss().await;
            debug!("Cache miss for key: {}", key);
            None
        }
    }

    pub async fn set(&self, key: String, value: serde_json::Value) -> Result<(), Box<dyn std::error::Error>> {
        self.set_with_ttl(key, value, self.config.default_ttl).await
    }

    pub async fn set_with_ttl(
        &self,
        key: String,
        value: serde_json::Value,
        ttl: Option<Duration>,
    ) -> Result<(), Box<dyn std::error::Error>> {
        let entry = CacheEntry::new(value.clone(), ttl);
        
        // Check if we need to evict entries
        self.ensure_capacity(entry.size_bytes).await?;
        
        // Add entry
        {
            let mut entries = self.entries.write().await;
            entries.insert(key.clone(), entry);
        }
        
        // Update access order
        self.update_access_order(&key).await;
        
        // Update metrics
        self.update_metrics_add().await;
        
        debug!("Cache set for key: {}", key);
        
        Ok(())
    }

    pub async fn delete(&self, key: &str) -> Option<serde_json::Value> {
        let mut entries = self.entries.write().await;
        
        if let Some(entry) = entries.remove(key) {
            // Remove from access order
            self.remove_from_access_order(key).await;
            
            // Update metrics
            self.update_metrics_remove(entry.size_bytes).await;
            
            debug!("Cache delete for key: {}", key);
            Some(entry.value)
        } else {
            debug!("Cache delete miss for key: {}", key);
            None
        }
    }

    pub async fn exists(&self, key: &str) -> bool {
        let entries = self.entries.read().await;
        
        if let Some(entry) = entries.get(key) {
            !entry.is_expired()
        } else {
            false
        }
    }

    pub async fn clear(&self) {
        let mut entries = self.entries.write().await;
        entries.clear();
        
        let mut access_order = self.access_order.write().await;
        access_order.clear();
        
        // Reset metrics
        let mut metrics = self.metrics.write().await;
        metrics.entries = 0;
        metrics.size_bytes = 0;
        
        debug!("Cache cleared");
    }

    pub async fn keys(&self) -> Vec<String> {
        let entries = self.entries.read().await;
        entries.keys().cloned().collect()
    }

    pub async fn size(&self) -> usize {
        let entries = self.entries.read().await;
        entries.len()
    }

    pub async fn size_bytes(&self) -> usize {
        let entries = self.entries.read().await;
        entries.values().map(|entry| entry.size_bytes).sum()
    }

    async fn ensure_capacity(&self, new_entry_size: usize) -> Result<(), Box<dyn std::error::Error>> {
        let mut entries = self.entries.write().await;
        let current_size = entries.len();
        let current_bytes = entries.values().map(|e| e.size_bytes).sum::<usize>();
        
        // Check entry limit
        if current_size >= self.config.max_entries {
            let to_remove = current_size - self.config.max_entries + 1;
            self.evict_entries(&mut entries, to_remove, 0).await?;
        }
        
        // Check size limit
        if current_bytes + new_entry_size > self.config.max_size_bytes {
            let bytes_to_remove = (current_bytes + new_entry_size) - self.config.max_size_bytes;
            self.evict_entries(&mut entries, 0, bytes_to_remove).await?;
        }
        
        Ok(())
    }

    async fn evict_entries(
        &self,
        entries: &mut HashMap<String, CacheEntry>,
        count: usize,
        bytes_to_remove: usize,
    ) -> Result<(), Box<dyn std::error::Error>> {
        let mut to_evict = Vec::new();
        
        match self.config.eviction_policy {
            EvictionPolicy::LRU => {
                let mut sorted_entries: Vec<_> = entries.iter().collect();
                sorted_entries.sort_by(|a, b| a.1.last_accessed.cmp(&b.1.last_accessed));
                
                let mut removed_bytes = 0;
                for (key, _) in sorted_entries {
                    to_evict.push(key.clone());
                    removed_bytes += entries[key].size_bytes;
                    
                    if to_evict.len() >= count && removed_bytes >= bytes_to_remove {
                        break;
                    }
                }
            }
            EvictionPolicy::LFU => {
                let mut sorted_entries: Vec<_> = entries.iter().collect();
                sorted_entries.sort_by(|a, b| a.1.access_count.cmp(&b.1.access_count));
                
                let mut removed_bytes = 0;
                for (key, _) in sorted_entries {
                    to_evict.push(key.clone());
                    removed_bytes += entries[key].size_bytes;
                    
                    if to_evict.len() >= count && removed_bytes >= bytes_to_remove {
                        break;
                    }
                }
            }
            EvictionPolicy::FIFO => {
                let mut sorted_entries: Vec<_> = entries.iter().collect();
                sorted_entries.sort_by(|a, b| a.1.created_at.cmp(&b.1.created_at));
                
                let mut removed_bytes = 0;
                for (key, _) in sorted_entries {
                    to_evict.push(key.clone());
                    removed_bytes += entries[key].size_bytes;
                    
                    if to_evict.len() >= count && removed_bytes >= bytes_to_remove {
                        break;
                    }
                }
            }
            EvictionPolicy::TTL => {
                // Remove expired entries first
                for (key, entry) in entries.iter() {
                    if entry.is_expired() {
                        to_evict.push(key.clone());
                    }
                }
                
                // If still need more space, remove oldest entries
                if to_evict.len() < count {
                    let mut sorted_entries: Vec<_> = entries.iter().collect();
                    sorted_entries.sort_by(|a, b| a.1.created_at.cmp(&b.1.created_at));
                    
                    let mut removed_bytes = 0;
                    for (key, _) in sorted_entries {
                        if !to_evict.contains(key) {
                            to_evict.push(key.clone());
                            removed_bytes += entries[key].size_bytes;
                            
                            if to_evict.len() >= count && removed_bytes >= bytes_to_remove {
                                break;
                            }
                        }
                    }
                }
            }
            EvictionPolicy::Size => {
                let mut sorted_entries: Vec<_> = entries.iter().collect();
                sorted_entries.sort_by(|a, b| b.1.size_bytes.cmp(&a.1.size_bytes));
                
                let mut removed_bytes = 0;
                for (key, _) in sorted_entries {
                    to_evict.push(key.clone());
                    removed_bytes += entries[key].size_bytes;
                    
                    if to_evict.len() >= count && removed_bytes >= bytes_to_remove {
                        break;
                    }
                }
            }
        }
        
        // Evict entries
        let mut removed_bytes = 0;
        for key in &to_evict {
            if let Some(entry) = entries.remove(key) {
                removed_bytes += entry.size_bytes;
                self.remove_from_access_order(key).await;
            }
        }
        
        // Update metrics
        self.update_metrics_evict(to_evict.len(), removed_bytes).await;
        
        debug!("Evicted {} entries ({} bytes)", to_evict.len(), removed_bytes);
        
        Ok(())
    }

    async fn update_access_order(&self, key: &str) {
        let mut access_order = self.access_order.write().await;
        
        // Remove key if it exists
        access_order.retain(|k| k != key);
        
        // Add key to the end
        access_order.push(key.to_string());
    }

    async fn remove_from_access_order(&self, key: &str) {
        let mut access_order = self.access_order.write().await;
        access_order.retain(|k| k != key);
    }

    async fn update_metrics_hit(&self) {
        let mut metrics = self.metrics.write().await;
        metrics.hits += 1;
        metrics.hit_rate = metrics.hits as f64 / (metrics.hits + metrics.misses) as f64;
    }

    async fn update_metrics_miss(&self) {
        let mut metrics = self.metrics.write().await;
        metrics.misses += 1;
        metrics.hit_rate = metrics.hits as f64 / (metrics.hits + metrics.misses) as f64;
    }

    async fn update_metrics_add(&self) {
        let mut metrics = self.metrics.write().await;
        metrics.entries = self.entries.read().await.len();
        metrics.size_bytes = self.size_bytes().await;
    }

    async fn update_metrics_remove(&self, removed_bytes: usize) {
        let mut metrics = self.metrics.write().await;
        metrics.entries = self.entries.read().await.len();
        metrics.size_bytes = self.size_bytes().await;
    }

    async fn update_metrics_evict(&self, evicted_count: usize, evicted_bytes: usize) {
        let mut metrics = self.metrics.write().await;
        metrics.entries = self.entries.read().await.len();
        metrics.size_bytes = self.size_bytes().await;
    }

    pub async fn get_metrics(&self) -> CacheMetrics {
        self.metrics.read().await.clone()
    }

    pub async fn cleanup_expired(&self) -> usize {
        let mut entries = self.entries.write().await;
        let mut to_remove = Vec::new();
        
        for (key, entry) in entries.iter() {
            if entry.is_expired() {
                to_remove.push(key.clone());
            }
        }
        
        let removed_count = to_remove.len();
        let mut removed_bytes = 0;
        
        for key in &to_remove {
            if let Some(entry) = entries.remove(key) {
                removed_bytes += entry.size_bytes;
                self.remove_from_access_order(key).await;
            }
        }
        
        // Update metrics
        self.update_metrics_evict(removed_count, removed_bytes).await;
        
        if removed_count > 0 {
            debug!("Cleaned up {} expired entries", removed_count);
        }
        
        removed_count
    }

    pub async fn start_cleanup_task(&self) {
        let cache = self.clone();
        let cleanup_interval = self.config.cleanup_interval;
        
        tokio::spawn(async move {
            let mut interval = tokio::time::interval(cleanup_interval);
            
            loop {
                interval.tick().await;
                cache.cleanup_expired().await;
            }
        });
    }
}

impl Clone for Cache {
    fn clone(&self) -> Self {
        Self {
            config: self.config.clone(),
            entries: Arc::clone(&self.entries),
            metrics: Arc::clone(&self.metrics),
            access_order: Arc::clone(&self.access_order),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::Duration;

    #[tokio::test]
    async fn test_cache_basic() {
        let config = CacheConfig::default();
        let cache = Cache::new(config);
        
        // Test set and get
        cache.set(
            "key1".to_string(),
            serde_json::json!("value1"),
        ).await.unwrap();
        
        let value = cache.get("key1").await;
        assert_eq!(value, Some(serde_json::json!("value1")));
        
        // Test exists
        assert!(cache.exists("key1").await);
        assert!(!cache.exists("nonexistent").await);
        
        // Test delete
        let deleted = cache.delete("key1").await;
        assert_eq!(deleted, Some(serde_json::json!("value1")));
        
        assert!(!cache.exists("key1").await);
    }

    #[tokio::test]
    async fn test_cache_ttl() {
        let config = CacheConfig::default();
        let cache = Cache::new(config);
        
        // Set with TTL
        cache.set_with_ttl(
            "key1".to_string(),
            serde_json::json!("value1"),
            Some(Duration::from_millis(100)),
        ).await.unwrap();
        
        // Should exist immediately
        assert!(cache.exists("key1").await);
        
        // Wait for expiration
        tokio::time::sleep(Duration::from_millis(150)).await;
        
        // Should be expired
        assert!(!cache.exists("key1").await);
        assert_eq!(cache.get("key1").await, None);
    }

    #[tokio::test]
    async fn test_cache_metrics() {
        let config = CacheConfig::default();
        let cache = Cache::new(config);
        
        // Set some values
        cache.set("key1".to_string(), serde_json::json!("value1")).await.unwrap();
        cache.set("key2".to_string(), serde_json::json!("value2")).await.unwrap();
        
        // Get some values
        cache.get("key1").await;
        cache.get("key2").await;
        cache.get("nonexistent").await; // miss
        
        let metrics = cache.get_metrics().await;
        assert_eq!(metrics.hits, 2);
        assert_eq!(metrics.misses, 1);
        assert_eq!(metrics.entries, 2);
        assert!((metrics.hit_rate - 2.0/3.0).abs() < f64::EPSILON);
    }

    #[tokio::test]
    async fn test_cache_eviction() {
        let mut config = CacheConfig::default();
        config.max_entries = 2;
        let cache = Cache::new(config);
        
        // Fill cache beyond capacity
        cache.set("key1".to_string(), serde_json::json!("value1")).await.unwrap();
        cache.set("key2".to_string(), serde_json::json!("value2")).await.unwrap();
        cache.set("key3".to_string(), serde_json::json!("value3")).await.unwrap();
        
        // Should have evicted one entry
        assert_eq!(cache.size().await, 2);
        
        // First entry should be evicted (LRU)
        assert!(!cache.exists("key1").await);
        assert!(cache.exists("key2").await);
        assert!(cache.exists("key3").await);
    }
}
