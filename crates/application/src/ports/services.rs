use async_trait::async_trait;
use player_domain::{ManagedService, ServiceStatus};

use crate::ServiceError;

#[async_trait]
pub trait ServiceSupervisor: Send + Sync {
    async fn start(&self, service: ManagedService) -> Result<(), ServiceError>;
    async fn stop(&self, service: ManagedService) -> Result<(), ServiceError>;
    async fn restart(&self, service: ManagedService) -> Result<(), ServiceError>;
    async fn status(&self, service: ManagedService) -> Result<ServiceStatus, ServiceError>;
}
