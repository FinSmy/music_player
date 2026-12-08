use player_domain::{AudioGroup, PlaybackState, Track};

#[derive(Debug, Clone)]
pub enum AppEvent {
    PlaybackUpdated(PlaybackState),
    TrackChanged(Option<Track>),
    SnapcastGroupsUpdated(Vec<AudioGroup>),
    MopidyConnectionChanged(bool),
    SnapcastConnectionChanged(bool),
    Error(String),
}
