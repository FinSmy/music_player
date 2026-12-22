use super::Track;

#[derive(Debug, Clone, PartialEq)]
pub struct TracklistTrack {
    pub tlid: u64,
    pub track: Track,
}

impl TracklistTrack {
    pub fn new(tlid: u64, track: Track) -> Self {
        Self { tlid, track }
    }
}
