use serde::{Deserialize, Serialize};
use std::time::SystemTime;
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Event {
    pub id: Uuid,
    pub timestamp: SystemTime,
    pub source: String,
    pub event_type: EventType,
    pub payload: serde_json::Value,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum EventType {
    Log,
    Error,
    Progress,
    Result,
    Status,
    Metric,
}

impl Event {
    pub fn new(source: String, event_type: EventType, payload: serde_json::Value) -> Self {
        Self {
            id: Uuid::new_v4(),
            timestamp: SystemTime::now(),
            source,
            event_type,
            payload,
        }
    }

    pub fn log(source: String, message: String) -> Self {
        Self::new(
            source,
            EventType::Log,
            serde_json::json!({ "message": message }),
        )
    }

    pub fn error(source: String, error: String) -> Self {
        Self::new(
            source,
            EventType::Error,
            serde_json::json!({ "error": error }),
        )
    }

    pub fn progress(source: String, current: u64, total: u64, message: String) -> Self {
        Self::new(
            source,
            EventType::Progress,
            serde_json::json!({
                "current": current,
                "total": total,
                "message": message
            }),
        )
    }

    pub fn result(source: String, data: serde_json::Value) -> Self {
        Self::new(source, EventType::Result, data)
    }

    pub fn status(source: String, status: String) -> Self {
        Self::new(
            source,
            EventType::Status,
            serde_json::json!({ "status": status }),
        )
    }

    pub fn metric(source: String, name: String, value: f64) -> Self {
        Self::new(
            source,
            EventType::Metric,
            serde_json::json!({
                "name": name,
                "value": value
            }),
        )
    }
}
