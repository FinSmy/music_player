use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Track {
    /// Backend URI, for example `spotify:track:...` or a file URI.
    pub uri: String,
    pub title: String,
    pub artists: Vec<String>,
    pub album: Option<String>,
    pub artwork_uri: Option<String>,
    pub duration_ms: Option<u64>,
}

impl Track {
    pub fn new(uri: impl Into<String>, title: impl Into<String>) -> Self {
        Self {
            uri: uri.into(),
            title: title.into(),
            artists: Vec::new(),
            album: None,
            artwork_uri: None,
            duration_ms: None,
        }
    }
}
