use player_domain::{AudioGroup, ConnectionState, PlaybackState, ServiceStatus, Track};

#[derive(Debug, Clone, Default)]
pub struct AppState {
    pub playback: PlaybackState,
    pub snapcast_groups: Vec<AudioGroup>,
    pub mopidy_connection: ConnectionState,
    pub snapcast_connection: ConnectionState,
    pub mopidy_service: ServiceStatus,
    pub snapserver_service: ServiceStatus,
    pub last_error: Option<String>,
    pub search_results: Vec<Track>,
}
