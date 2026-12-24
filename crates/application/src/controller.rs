use std::sync::Arc;

use player_domain::{ConnectionState, ManagedService};
use tracing::{error, info, warn};

use crate::{
    AppCommand, AppEvent, AppState, ServiceError,
    ports::{MopidyPort, ServiceSupervisor, SnapcastPort},
};

pub struct AppController {
    mopidy: Arc<dyn MopidyPort>,
    snapcast: Option<Arc<dyn SnapcastPort>>,
    supervisor: Option<Arc<dyn ServiceSupervisor>>,
    state_tx: tokio::sync::watch::Sender<AppState>,
    event_tx: tokio::sync::broadcast::Sender<AppEvent>,
}

impl AppController {
    pub fn new(
        mopidy: Arc<dyn MopidyPort>,
        snapcast: Option<Arc<dyn SnapcastPort>>,
        supervisor: Option<Arc<dyn ServiceSupervisor>>,
        state_tx: tokio::sync::watch::Sender<AppState>,
        event_tx: tokio::sync::broadcast::Sender<AppEvent>,
    ) -> Self {
        Self {
            mopidy,
            snapcast,
            supervisor,
            state_tx,
            event_tx,
        }
    }

    pub async fn run(self, mut command_rx: tokio::sync::mpsc::UnboundedReceiver<AppCommand>) {
        while let Some(command) = command_rx.recv().await {
            if matches!(command, AppCommand::Shutdown) {
                break;
            }

            if let Err(error) = self.handle(command).await {
                let message = error.to_string();
                self.update_state(|state| state.last_error = Some(message.clone()));
                let _ = self.event_tx.send(AppEvent::Error(message));
            }
        }
    }

    async fn handle(&self, command: AppCommand) -> Result<(), ServiceError> {
        match command {
            AppCommand::Play => {
                info!("received a play command");
                self.mopidy.play().await?
            }
            AppCommand::Pause => self.mopidy.pause().await?,
            AppCommand::Stop => self.mopidy.stop().await?,
            AppCommand::Next => self.mopidy.next().await?,
            AppCommand::Previous => self.mopidy.previous().await?,
            AppCommand::Seek(position) => self.mopidy.seek(position).await?,
            AppCommand::RefreshPlayback => {
                let playback = self.mopidy.get_playback_state().await?;
                self.update_state(|state| state.playback = playback.clone());
                let _ = self.event_tx.send(AppEvent::PlaybackUpdated(playback));
            }
            AppCommand::Search(query) => {
                info!("Searching for: {}", query);
                let results = self.mopidy.search(query).await?;
                self.update_state(|state| {
                    state.search_results = results.clone();
                });
            }
            AppCommand::PlayUri(uri) => {
                let results = self.mopidy.play_uri(uri).await?;
            }
            AppCommand::SetGroupVolume { group_id, volume } => {
                if let Some(snapcast) = &self.snapcast {
                    snapcast.set_group_volume(group_id, volume).await?;
                } else {
                    return Err(ServiceError::Unsupported("Snapcast is not configured"));
                }
            }
            AppCommand::SetClientVolume { client_id, volume } => {
                if let Some(snapcast) = &self.snapcast {
                    snapcast.set_client_volume(client_id, volume).await?;
                } else {
                    return Err(ServiceError::Unsupported("Snapcast is not configured"));
                }
            }
            AppCommand::SetClientMute { client_id, muted } => {
                if let Some(snapcast) = &self.snapcast {
                    snapcast.set_client_mute(client_id, muted).await?;
                } else {
                    return Err(ServiceError::Unsupported("Snapcast is not configured"));
                }
            }
            AppCommand::MoveClient {
                client_id,
                group_id,
            } => {
                if let Some(snapcast) = &self.snapcast {
                    snapcast.move_client(client_id, group_id).await?;
                } else {
                    return Err(ServiceError::Unsupported("Snapcast is not configured"));
                }
            }
            AppCommand::StartService(service) => self.manage_service(service, 0).await?,
            AppCommand::StopService(service) => self.manage_service(service, 1).await?,
            AppCommand::RestartService(service) => self.manage_service(service, 2).await?,
            AppCommand::Shutdown => {}
        }
        Ok(())
    }

    async fn manage_service(
        &self,
        service: ManagedService,
        action: u8,
    ) -> Result<(), ServiceError> {
        let Some(supervisor) = &self.supervisor else {
            return Err(ServiceError::Unsupported(
                "service management is not configured",
            ));
        };

        match action {
            0 => supervisor.start(service).await?,
            1 => supervisor.stop(service).await?,
            _ => supervisor.restart(service).await?,
        }
        let status = supervisor.status(service).await?;
        self.update_state(|state| match service {
            ManagedService::Mopidy => state.mopidy_service = status.clone(),
            ManagedService::Snapserver => state.snapserver_service = status.clone(),
        });
        Ok(())
    }

    pub fn set_mopidy_connection(&self, connected: bool) {
        self.update_state(|state| {
            state.mopidy_connection = if connected {
                ConnectionState::Connected
            } else {
                ConnectionState::Disconnected
            };
        });
        let _ = self
            .event_tx
            .send(AppEvent::MopidyConnectionChanged(connected));
    }

    fn update_state(&self, update: impl FnOnce(&mut AppState)) {
        self.state_tx.send_modify(update);
    }
}
