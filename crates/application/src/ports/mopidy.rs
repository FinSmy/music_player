use async_trait::async_trait;
use player_domain::{PlaybackState, Track};

use crate::ServiceError;

#[async_trait]
pub trait MopidyPort: Send + Sync {
    async fn play(&self) -> Result<(), ServiceError>;
    async fn pause(&self) -> Result<(), ServiceError>;
    async fn stop(&self) -> Result<(), ServiceError>;
    async fn next(&self) -> Result<(), ServiceError>;
    async fn previous(&self) -> Result<(), ServiceError>;
    async fn seek(&self, position_ms: u64) -> Result<(), ServiceError>;
    async fn get_playback_state(&self) -> Result<PlaybackState, ServiceError>;
    async fn search(&self, query: String) -> Result<Vec<Track>, ServiceError>;
    async fn play_uri(&self, uri: String) -> Result<(), ServiceError>;
}
