use player_domain::{PlaybackState, PlaybackStatus, Track};
use serde_json::Value;

use crate::models::MopidyTlTrack;

#[derive(Debug, Clone)]
pub enum MopidyEvent {
    TrackPlaybackStarted(Option<Track>),
    TrackPlaybackEnded(Option<Track>),
    PlaybackStateChanged(PlaybackStatus),
    Other { method: String, params: Value },
}

pub(crate) fn parse_notification(method: &str, params: Value) -> MopidyEvent {
    match method {
        "event:track_playback_started" => {
            let track = params
                .get("tl_track")
                .cloned()
                .and_then(|value| serde_json::from_value::<MopidyTlTrack>(value).ok())
                .map(|tl| tl.track.into());
            MopidyEvent::TrackPlaybackStarted(track)
        }
        "event:track_playback_ended" => {
            let track = params
                .get("tl_track")
                .cloned()
                .and_then(|value| serde_json::from_value::<MopidyTlTrack>(value).ok())
                .map(|tl| tl.track.into());
            MopidyEvent::TrackPlaybackEnded(track)
        }
        "event:playback_state_changed" => {
            let state = params
                .get("new_state")
                .and_then(Value::as_str)
                .unwrap_or("stopped");
            let status = match state {
                "playing" => PlaybackStatus::Playing,
                "paused" => PlaybackStatus::Paused,
                _ => PlaybackStatus::Stopped,
            };
            MopidyEvent::PlaybackStateChanged(status)
        }
        _ => MopidyEvent::Other {
            method: method.to_owned(),
            params,
        },
    }
}

pub(crate) fn apply_event_to_playback(current: &mut PlaybackState, event: &MopidyEvent) {
    match event {
        MopidyEvent::TrackPlaybackStarted(track) => {
            current.status = PlaybackStatus::Playing;
            current.current_track = track.clone();
            current.position_ms = 0;
            current.duration_ms = track.as_ref().and_then(|t| t.duration_ms);
        }
        MopidyEvent::TrackPlaybackEnded(_) => {
            current.position_ms = 0;
        }
        MopidyEvent::PlaybackStateChanged(status) => current.status = *status,
        MopidyEvent::Other { .. } => {}
    }
}
