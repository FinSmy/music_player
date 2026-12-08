use async_trait::async_trait;
use player_domain::AudioGroup;

use crate::ServiceError;

#[async_trait]
pub trait SnapcastPort: Send + Sync {
    async fn get_groups(&self) -> Result<Vec<AudioGroup>, ServiceError>;
    async fn set_group_volume(&self, group_id: String, volume: u8)
        -> Result<(), ServiceError>;
    async fn set_client_volume(&self, client_id: String, volume: u8)
        -> Result<(), ServiceError>;
    async fn set_client_mute(&self, client_id: String, muted: bool)
        -> Result<(), ServiceError>;
    async fn move_client(&self, client_id: String, group_id: String)
        -> Result<(), ServiceError>;
}
