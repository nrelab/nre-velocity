use engine::event::Event;
use std::collections::HashMap;
use std::sync::Arc;
use tokio::sync::{broadcast, RwLock};
use tracing::{debug, error, info, warn};
use uuid::Uuid;

pub type EventSubscriber = broadcast::Receiver<Event>;
pub type EventPublisher = broadcast::Sender<Event>;

#[derive(Debug, Clone)]
pub struct EventBusConfig {
    pub capacity: usize,
    pub max_subscribers: usize,
}

impl Default for EventBusConfig {
    fn default() -> Self {
        Self {
            capacity: 10000,
            max_subscribers: 100,
        }
    }
}

pub struct EventBus {
    config: EventBusConfig,
    publisher: EventPublisher,
    subscribers: Arc<RwLock<HashMap<Uuid, SubscriberInfo>>>,
    event_handlers: Arc<RwLock<HashMap<String, Vec<EventHandler>>>>,
    metrics: Arc<RwLock<EventBusMetrics>>,
}

#[derive(Debug, Clone)]
struct SubscriberInfo {
    id: Uuid,
    name: String,
    created_at: std::time::Instant,
    events_received: u64,
    last_activity: std::time::Instant,
}

#[derive(Debug, Clone)]
pub struct EventHandler {
    id: Uuid,
    name: String,
    handler: Arc<dyn Fn(&Event) + Send + Sync>,
    filter: Option<EventFilter>,
}

#[derive(Debug, Clone)]
pub struct EventFilter {
    pub source_pattern: Option<String>,
    pub event_types: Option<Vec<engine::event::EventType>>,
    pub custom_filter: Option<Arc<dyn Fn(&Event) -> bool + Send + Sync>>,
}

#[derive(Debug, Clone, Default)]
pub struct EventBusMetrics {
    pub events_published: u64,
    pub events_delivered: u64,
    pub events_dropped: u64,
    pub active_subscribers: usize,
    pub active_handlers: usize,
}

impl EventBus {
    pub fn new(config: EventBusConfig) -> Self {
        let (publisher, _) = broadcast::channel(config.capacity);
        
        Self {
            config,
            publisher,
            subscribers: Arc::new(RwLock::new(HashMap::new())),
            event_handlers: Arc::new(RwLock::new(HashMap::new())),
            metrics: Arc::new(RwLock::new(EventBusMetrics::default())),
        }
    }

    pub async fn subscribe(&self) -> Result<EventBusHandle, Box<dyn std::error::Error>> {
        let subscriber_id = Uuid::new_v4();
        let receiver = self.publisher.subscribe();
        
        let subscriber_info = SubscriberInfo {
            id: subscriber_id,
            name: format!("subscriber-{}", subscriber_id),
            created_at: std::time::Instant::now(),
            events_received: 0,
            last_activity: std::time::Instant::now(),
        };

        {
            let mut subscribers = self.subscribers.write().await;
            if subscribers.len() >= self.config.max_subscribers {
                return Err("Maximum subscribers reached".into());
            }
            subscribers.insert(subscriber_id, subscriber_info);
        }

        self.update_metrics().await;
        
        info!("New subscriber added: {}", subscriber_id);
        
        Ok(EventBusHandle {
            id: subscriber_id,
            receiver,
            event_bus: self.clone(),
        })
    }

    pub async fn publish(&self, event: Event) -> Result<(), Box<dyn std::error::Error>> {
        debug!("Publishing event: {:?}", event);
        
        // Update metrics
        {
            let mut metrics = self.metrics.write().await;
            metrics.events_published += 1;
        }

        // Publish to subscribers
        match self.publisher.send(event.clone()) {
            Ok(count) => {
                debug!("Event delivered to {} subscribers", count);
                
                let mut metrics = self.metrics.write().await;
                metrics.events_delivered += count as u64;
            }
            Err(broadcast::error::SendError(_)) => {
                warn!("No active subscribers for event");
                
                let mut metrics = self.metrics.write().await;
                metrics.events_dropped += 1;
            }
        }

        // Run event handlers
        self.run_event_handlers(&event).await?;

        Ok(())
    }

    async fn run_event_handlers(&self, event: &Event) -> Result<(), Box<dyn std::error::Error>> {
        let handlers = {
            let handlers_map = self.event_handlers.read().await;
            let mut matching_handlers = Vec::new();

            // Get global handlers
            if let Some(global_handlers) = handlers_map.get("*") {
                matching_handlers.extend(global_handlers.clone());
            }

            // Get source-specific handlers
            if let Some(source_handlers) = handlers_map.get(&event.source) {
                matching_handlers.extend(source_handlers.clone());
            }

            matching_handlers
        };

        for handler in handlers {
            if let Some(filter) = &handler.filter {
                if !self.apply_filter(filter, event) {
                    continue;
                }
            }

            // Run handler
            let handler_fn = handler.handler.clone();
            let event_clone = event.clone();
            
            tokio::spawn(async move {
                handler_fn(&event_clone);
            });
        }

        Ok(())
    }

    fn apply_filter(&self, filter: &EventFilter, event: &Event) -> bool {
        // Source pattern filter
        if let Some(pattern) = &filter.source_pattern {
            if !event.source.contains(pattern) {
                return false;
            }
        }

        // Event type filter
        if let Some(types) = &filter.event_types {
            if !types.contains(&event.event_type) {
                return false;
            }
        }

        // Custom filter
        if let Some(custom_filter) = &filter.custom_filter {
            if !custom_filter(event) {
                return false;
            }
        }

        true
    }

    pub async fn add_handler(
        &self,
        source: String,
        handler: impl Fn(&Event) + Send + Sync + 'static,
        filter: Option<EventFilter>,
    ) -> Uuid {
        let handler_id = Uuid::new_v4();
        let event_handler = EventHandler {
            id: handler_id,
            name: format!("handler-{}", handler_id),
            handler: Arc::new(handler),
            filter,
        };

        {
            let mut handlers = self.event_handlers.write().await;
            handlers.entry(source).or_insert_with(Vec::new).push(event_handler);
        }

        self.update_metrics().await;
        
        info!("Event handler added: {} for source: {}", handler_id, source);
        
        handler_id
    }

    pub async fn remove_handler(&self, handler_id: Uuid) -> Result<(), Box<dyn std::error::Error>> {
        let mut handlers = self.event_handlers.write().await;
        
        for (_, handler_list) in handlers.iter_mut() {
            handler_list.retain(|h| h.id != handler_id);
        }

        self.update_metrics().await;
        
        info!("Event handler removed: {}", handler_id);
        
        Ok(())
    }

    pub async fn get_metrics(&self) -> EventBusMetrics {
        self.metrics.read().await.clone()
    }

    async fn update_metrics(&self) {
        let mut metrics = self.metrics.write().await;
        metrics.active_subscribers = self.subscribers.read().await.len();
        metrics.active_handlers = self.event_handlers.read().await.values().map(|h| h.len()).sum();
    }

    pub async fn cleanup_inactive_subscribers(&self, timeout: std::time::Duration) {
        let mut subscribers = self.subscribers.write().await;
        let now = std::time::Instant::now();
        
        subscribers.retain(|_, info| {
            let is_active = now.duration_since(info.last_activity) < timeout;
            if !is_active {
                info!("Removing inactive subscriber: {}", info.id);
            }
            is_active
        });

        self.update_metrics().await;
    }

    pub async fn shutdown(&self) {
        info!("Shutting down event bus");
        
        // Clear all subscribers
        self.subscribers.write().await.clear();
        
        // Clear all handlers
        self.event_handlers.write().await.clear();
        
        // Update metrics
        self.update_metrics().await;
        
        info!("Event bus shutdown complete");
    }
}

impl Clone for EventBus {
    fn clone(&self) -> Self {
        Self {
            config: self.config.clone(),
            publisher: self.publisher.clone(),
            subscribers: Arc::clone(&self.subscribers),
            event_handlers: Arc::clone(&self.event_handlers),
            metrics: Arc::clone(&self.metrics),
        }
    }
}

pub struct EventBusHandle {
    id: Uuid,
    receiver: EventSubscriber,
    event_bus: EventBus,
}

impl EventBusHandle {
    pub async fn recv(&mut self) -> Result<Event, broadcast::error::RecvError> {
        let event = self.receiver.recv().await?;
        
        // Update subscriber activity
        {
            let mut subscribers = self.event_bus.subscribers.write().await;
            if let Some(subscriber) = subscribers.get_mut(&self.id) {
                subscriber.events_received += 1;
                subscriber.last_activity = std::time::Instant::now();
            }
        }
        
        Ok(event)
    }

    pub async fn try_recv(&mut self) -> Result<Event, broadcast::error::TryRecvError> {
        let event = self.receiver.try_recv()?;
        
        // Update subscriber activity
        {
            let mut subscribers = self.event_bus.subscribers.write().await;
            if let Some(subscriber) = subscribers.get_mut(&self.id) {
                subscriber.events_received += 1;
                subscriber.last_activity = std::time::Instant::now();
            }
        }
        
        Ok(event)
    }

    pub fn id(&self) -> Uuid {
        self.id
    }
}

impl Drop for EventBusHandle {
    fn drop(&mut self) {
        let id = self.id;
        let event_bus = self.event_bus.clone();
        
        tokio::spawn(async move {
            let mut subscribers = event_bus.subscribers.write().await;
            subscribers.remove(&id);
            event_bus.update_metrics().await;
            info!("Subscriber removed: {}", id);
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use engine::event::EventType;

    #[tokio::test]
    async fn test_event_bus_basic() {
        let config = EventBusConfig::default();
        let event_bus = EventBus::new(config);
        
        let mut subscriber = event_bus.subscribe().await.unwrap();
        
        let test_event = Event::log("test".to_string(), "test message".to_string());
        event_bus.publish(test_event.clone()).await.unwrap();
        
        let received_event = subscriber.try_recv().unwrap();
        assert_eq!(received_event.source, test_event.source);
        assert_eq!(received_event.event_type, test_event.event_type);
    }

    #[tokio::test]
    async fn test_event_handler() {
        let config = EventBusConfig::default();
        let event_bus = EventBus::new(config);
        
        let (tx, mut rx) = tokio::sync::mpsc::channel(1);
        
        event_bus.add_handler(
            "test".to_string(),
            move |event| {
                let tx = tx.clone();
                tokio::spawn(async move {
                    let _ = tx.send(event.clone()).await;
                });
            },
            None,
        ).await;
        
        let test_event = Event::log("test".to_string(), "test message".to_string());
        event_bus.publish(test_event).await.unwrap();
        
        let received_event = rx.recv().await.unwrap();
        assert_eq!(received_event.source, "test");
    }
}
