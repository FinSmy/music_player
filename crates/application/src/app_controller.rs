use async_trait::async_trait;

use crate::domain::*;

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
}

#[async_trait]
pub trait SnapcastPort: Send + Sync {
    async fn get_groups(&self) -> Result<Vec<AudioGroup>, ServiceError>;

    async fn set_group_volume(&self, group_id: String, volume: u8) -> Result<(), ServiceError>;

    async fn set_client_volume(&self, client_id: String, volume: u8) -> Result<(), ServiceError>;

    async fn set_client_mute(&self, client_id: String, muted: bool) -> Result<(), ServiceError>;

    async fn move_client(&self, client_id: String, group_id: String) -> Result<(), ServiceError>;
}

#[async_trait]
pub trait ServiceSupervisor: Send + Sync {
    async fn start(&self, service: ManagedService) -> Result<(), ServiceError>;

    async fn stop(&self, service: ManagedService) -> Result<(), ServiceError>;

    async fn restart(&self, service: ManagedService) -> Result<(), ServiceError>;

    async fn status(&self, service: ManagedService) -> Result<ServiceStatus, ServiceError>;
}

pub enum ManagedService {
    Mopidy,
    Snapserver,
}
