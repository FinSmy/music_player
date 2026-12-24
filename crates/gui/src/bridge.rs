use crate::SearchResult;
use player_application::{AppCommand, AppState};
use slint::ComponentHandle;
use slint::{ModelRc, VecModel};
use tokio::sync::{mpsc, watch};
use tracing::{error, info, warn};

pub fn bind(
    ui: &crate::MainWindow,
    command_tx: mpsc::UnboundedSender<AppCommand>,
    state_rx: watch::Receiver<AppState>,
    runtime: tokio::runtime::Handle,
) {
    let tx = command_tx.clone();
    ui.on_play_clicked(move || {
        let _ = tx.send(AppCommand::Play);
    });

    let tx = command_tx.clone();
    ui.on_pause_clicked(move || {
        let _ = tx.send(AppCommand::Pause);
    });

    let tx = command_tx.clone();
    ui.on_next_clicked(move || {
        let _ = tx.send(AppCommand::Next);
    });

    let tx = command_tx.clone();
    ui.on_previous_clicked(move || {
        let _ = tx.send(AppCommand::Previous);
    });

    ui.on_search_requested({
        let command_tx = command_tx.clone();

        move |query| {
            let _ = command_tx.send(AppCommand::Search(query.to_string()));
        }
    });

    ui.on_track_selected({
        let command_tx = command_tx.clone();

        move |uri| {
            let _ = command_tx.send(AppCommand::PlayUri(uri.to_string()));
        }
    });

    let ui_handle = ui.as_weak();
    runtime.spawn(async move {
        let mut state_rx = state_rx;
        while state_rx.changed().await.is_ok() {
            let state = state_rx.borrow_and_update().clone();
            let title = state
                .playback
                .current_track
                .as_ref()
                .map(|track| track.title.clone())
                .unwrap_or_else(|| "Nothing playing".to_owned());
            let artist = state
                .playback
                .current_track
                .as_ref()
                .map(|track| track.artists.join(", "))
                .unwrap_or_default();
            let status = format!("{:?}", state.playback.status);

            let playback_handle = ui_handle.clone();
            let _ = slint::invoke_from_event_loop(move || {
                if let Some(ui) = playback_handle.upgrade() {
                    ui.set_track_title(title.into());
                    ui.set_track_artist(artist.into());
                    ui.set_playback_status(status.into());
                }
            });

            let search_handle = ui_handle.clone();
            let _ = slint::invoke_from_event_loop(move || {
                if let Some(ui) = search_handle.upgrade() {
                    let results = VecModel::from(
                        state
                            .search_results
                            .iter()
                            .map(|track| SearchResult {
                                title: track.title.clone().into(),
                                artist: track.artists.join(", ").into(),
                                album: track.album.clone().unwrap_or_default().into(),
                                uri: track.uri.clone().into(),
                            })
                            .collect::<Vec<_>>(),
                    );

                    ui.set_search_results(ModelRc::new(results));
                }
            });
        }
    });
}
