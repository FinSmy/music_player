use std::fs;

use player_application::{AppCommand, AppController, AppState};
use player_domain::ConnectionState;
use player_gui::*;
use player_gui::{MainWindow, bridge};
use player_mopidy::MopidyClient;
use serde::Deserialize;
use tokio::sync::{broadcast, mpsc, watch};
use tracing::{error, info, warn};

#[derive(Debug, Deserialize)]
struct Config {
    mopidy: MopidyConfig,
}

#[derive(Debug, Deserialize)]
struct MopidyConfig {
    endpoint: String,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            mopidy: MopidyConfig {
                endpoint: "ws://127.0.0.1:6680/mopidy/ws".to_owned(),
            },
        }
    }
}

fn load_config() -> Config {
    match fs::read_to_string("config.toml") {
        Ok(contents) => toml::from_str(&contents).unwrap_or_else(|error| {
            warn!(%error, "Invalid config.toml; using defaults");
            Config::default()
        }),
        Err(_) => Config::default(),
    }
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    tracing_subscriber::fmt()
        .with_env_filter(
            tracing_subscriber::EnvFilter::try_from_default_env().unwrap_or_else(|_| "info".into()),
        )
        .init();

    let config = load_config();
    let (command_tx, command_rx) = mpsc::unbounded_channel::<AppCommand>();
    let (state_tx, state_rx) = watch::channel(AppState::default());
    let (event_tx, _event_rx) = broadcast::channel(128);

    let runtime = tokio::runtime::Builder::new_multi_thread()
        .enable_all()
        .build()?;
    let runtime_handle = runtime.handle().clone();

    // Run Tokio on a dedicated thread. Slint retains ownership of the main thread.
    std::thread::Builder::new()
        .name("tokio-runtime".into())
        .spawn(move || {
            runtime.block_on(std::future::pending::<()>());
        })?;

    runtime_handle.spawn(async move {
        match MopidyClient::connect(&config.mopidy.endpoint).await {
            Ok(client) => {
                info!("Connected to Mopidy");

                let mut initial = state_tx.borrow().clone();
                initial.mopidy_connection = ConnectionState::Connected;
                state_tx.send_replace(initial);

                let client = std::sync::Arc::new(client);
                let controller = AppController::new(
                    client.clone(),
                    None,
                    None,
                    state_tx.clone(),
                    event_tx.clone(),
                );

                // Synchronise initial playback state before waiting for commands.
                let initial_state =
                    player_application::MopidyPort::get_playback_state(client.as_ref()).await;

                if let Ok(playback) = initial_state {
                    let mut state = state_tx.borrow().clone();
                    state.playback = playback;
                    state_tx.send_replace(state);
                }

                let mut events = client.subscribe_events();
                let event_state_tx = state_tx.clone();

                tokio::spawn(async move {
                    loop {
                        match events.recv().await {
                            Ok(event) => {
                                use player_mopidy::MopidyEvent;
                                let mut state = event_state_tx.borrow().clone();

                                match event {
                                    MopidyEvent::TrackPlaybackStarted(track) => {
                                        state.playback.current_track = track;
                                        state.playback.status =
                                            player_domain::PlaybackStatus::Playing;
                                        state.playback.position_ms = 0;
                                        state.playback.duration_ms = state
                                            .playback
                                            .current_track
                                            .as_ref()
                                            .and_then(|track| track.duration_ms);
                                    }
                                    MopidyEvent::TrackPlaybackEnded(_) => {
                                        state.playback.position_ms = 0;
                                    }
                                    MopidyEvent::PlaybackStateChanged(status) => {
                                        state.playback.status = status;
                                    }
                                    MopidyEvent::Other { .. } => {}
                                }

                                event_state_tx.send_replace(state);
                            }
                            Err(tokio::sync::broadcast::error::RecvError::Lagged(count)) => {
                                warn!(count, "Mopidy event receiver lagged");
                            }
                            Err(tokio::sync::broadcast::error::RecvError::Closed) => break,
                        }
                    }
                });

                controller.run(command_rx).await;
            }
            Err(error) => {
                error!(%error, "Could not connect to Mopidy; starting GUI offline");
                let mut state = state_tx.borrow().clone();
                state.mopidy_connection = ConnectionState::Error(error.to_string());
                state.last_error = Some(error.to_string());
                state_tx.send_replace(state);
                // This first scaffold does not yet retry failed connections.
                let _ = command_rx;
            }
        }
    });

    let ui = MainWindow::new()?;
    bridge::bind(&ui, command_tx.clone(), state_rx, runtime_handle);

    // Ask the application to refresh after its connection task has had time to start.
    let _ = command_tx.send(AppCommand::RefreshPlayback);

    // Fullscreen the application window
    ui.window().set_fullscreen(true);

    ui.run()?;

    let _ = command_tx.send(AppCommand::Shutdown);
    drop(command_tx);
    Ok(())
}
