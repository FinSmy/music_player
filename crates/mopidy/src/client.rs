use async_trait::async_trait;
use player_application::{MopidyPort, ServiceError};
use player_domain::{PlaybackState, PlaybackStatus, Track};
use serde_json::{Value, json};
use tokio::sync::broadcast;
use tracing::debug;

use crate::{
    events::{MopidyEvent, apply_event_to_playback},
    models::{MopidyTlTrack, MopidyTrack},
    rpc::RpcClient,
};

#[derive(Clone)]
pub struct MopidyClient {
    rpc: std::sync::Arc<RpcClient>,
}

impl MopidyClient {
    pub async fn connect(endpoint: &str) -> Result<Self, ServiceError> {
        let rpc = RpcClient::connect(endpoint)
            .await
            .map_err(ServiceError::Connection)?;
        Ok(Self {
            rpc: std::sync::Arc::new(rpc),
        })
    }

    pub fn subscribe_events(&self) -> broadcast::Receiver<MopidyEvent> {
        self.rpc.subscribe()
    }

    pub async fn get_current_track(&self) -> Result<Option<Track>, ServiceError> {
        let value = self
            .rpc
            .call("core.playback.get_current_tl_track", json!({}))
            .await
            .map_err(ServiceError::Remote)?;
        if value.is_null() {
            return Ok(None);
        }
        let tl: MopidyTlTrack =
            serde_json::from_value(value).map_err(|e| ServiceError::Protocol(e.to_string()))?;
        Ok(Some(tl.track.into()))
    }

    async fn call_no_result(&self, method: &str, params: Value) -> Result<(), ServiceError> {
        self.rpc
            .call(method, params)
            .await
            .map(|_| ())
            .map_err(ServiceError::Remote)
    }

    pub async fn play_uri(&self, uri: String) -> Result<(), ServiceError> {
        let result = self
            .rpc
            .call(
                "core.tracklist.add",
                serde_json::json!({
                    "uris": [uri]
                }),
            )
            .await
            .map_err(ServiceError::OperationFailed)?;

        let tracks: Vec<MopidyTlTrack> = serde_json::from_value(result)
            .map_err(|e| ServiceError::OperationFailed(e.to_string()))?;

        let track = tracks.first().ok_or_else(|| {
            ServiceError::OperationFailed("Mopidy did not add the requested track".to_string())
        })?;

        self.rpc
            .call(
                "core.playback.play",
                serde_json::json!({
                    "tlid": track.tlid
                }),
            )
            .await
            .map_err(ServiceError::OperationFailed)?;

        Ok(())
    }
}

#[async_trait]
impl MopidyPort for MopidyClient {
    async fn play(&self) -> Result<(), ServiceError> {
        self.call_no_result("core.playback.play", json!({})).await
    }

    async fn pause(&self) -> Result<(), ServiceError> {
        self.call_no_result("core.playback.pause", json!({})).await
    }

    async fn stop(&self) -> Result<(), ServiceError> {
        self.call_no_result("core.playback.stop", json!({})).await
    }

    async fn next(&self) -> Result<(), ServiceError> {
        self.call_no_result("core.playback.next", json!({})).await
    }

    async fn previous(&self) -> Result<(), ServiceError> {
        self.call_no_result("core.playback.previous", json!({}))
            .await
    }

    async fn seek(&self, position_ms: u64) -> Result<(), ServiceError> {
        self.call_no_result("core.playback.seek", json!({"time_position": position_ms}))
            .await
    }

    async fn get_playback_state(&self) -> Result<PlaybackState, ServiceError> {
        let state = self
            .rpc
            .call("core.playback.get_state", json!({}))
            .await
            .map_err(ServiceError::Remote)?;
        let status = match state.as_str().unwrap_or("stopped") {
            "playing" => PlaybackStatus::Playing,
            "paused" => PlaybackStatus::Paused,
            _ => PlaybackStatus::Stopped,
        };
        let current_track = self.get_current_track().await?;
        let duration_ms = current_track.as_ref().and_then(|track| track.duration_ms);

        let time = self
            .rpc
            .call("core.playback.get_time_position", json!({}))
            .await
            .unwrap_or(Value::from(0));
        let position_ms = time.as_u64().unwrap_or(0);

        Ok(PlaybackState {
            status,
            current_track,
            position_ms,
            duration_ms,
        })
    }

    async fn search(&self, query: String) -> Result<Vec<Track>, ServiceError> {
        let value = self
            .rpc
            .call(
                "core.library.search",
                json!({"query": {"any": [query]}, "uris": null, "exact": false}),
            )
            .await
            .map_err(ServiceError::Remote)?;

        let results = value.as_array().cloned().unwrap_or_default();
        let mut tracks = Vec::new();

        for result in results {
            if let Some(items) = result.get("tracks").and_then(Value::as_array) {
                for item in items {
                    match serde_json::from_value::<MopidyTrack>(item.clone()) {
                        Ok(track) => tracks.push(track.into()),
                        Err(error) => debug!(%error, "Skipping malformed Mopidy search result"),
                    }
                }
            }
        }
        Ok(tracks)
    }

    async fn play_uri(&self, uri: String) -> Result<(), ServiceError> {
        MopidyClient::play_uri(self, uri).await
    }
}
