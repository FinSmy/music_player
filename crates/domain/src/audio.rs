use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AudioClient {
    pub id: String,
    pub name: String,
    pub connected: bool,
    pub muted: bool,
    pub volume: u8,
    pub latency_ms: i32,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AudioGroup {
    pub id: String,
    pub name: String,
    pub clients: Vec<AudioClient>,
    pub muted: bool,
    pub volume: u8,
}
