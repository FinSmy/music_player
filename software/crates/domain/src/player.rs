use core::time::Duration;

enum PlaybackState {
    Playing,
    Paused,
    Stopped,
    Buffering,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PlaybackStatus {
    pub playback_state: PlaybackState,
    pub position: Option<PlaybackPosition>,
}

impl PlaybackStatus {
    pub fn get_state(&self) -> PlaybackState {
        self.playback_state
    }

    pub fn progress(&self) -> Option<f32> {
        let position = self.position.as_ref()?;
        let duration = position.duration?;

        if duration.is_zero() {
            return None;
        }

        Some((position.position.as_secs_f32() / duration.as_secs_f32()).clamp(0.0, 1.0))
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct PlaybackPosition {
    pub position: Duration,
    pub duration: Option<Duration>,
}
