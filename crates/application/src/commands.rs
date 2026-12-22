use player_domain::ManagedService;

#[derive(Debug, Clone)]
pub enum AppCommand {
    Play,
    Pause,
    Stop,
    Next,
    Previous,
    Seek(u64),
    Search(String),
    PlayUri(String),

    SetGroupVolume { group_id: String, volume: u8 },
    SetClientVolume { client_id: String, volume: u8 },
    SetClientMute { client_id: String, muted: bool },
    MoveClient { client_id: String, group_id: String },

    StartService(ManagedService),
    StopService(ManagedService),
    RestartService(ManagedService),

    RefreshPlayback,
    Shutdown,
}
