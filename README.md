# Rust + Slint Music Player

Initial workspace for a Rust/Slint frontend that controls Mopidy and, in a later milestone, Snapcast.

## Included

- Cargo workspace with separate domain, application, Mopidy, Snapcast, service-manager, GUI and binary crates.
- Domain models for tracks, playback and Snapcast audio clients/groups.
- Application ports and command/state types.
- Mopidy WebSocket JSON-RPC client with request/response correlation.
- Mopidy playback controls and basic playback event notifications.
- Slint main window and Tokio-to-Slint bridge.
- TOML configuration for the Mopidy WebSocket endpoint.
- Logging with `tracing`.

## Requirements

- Rust stable (edition 2024 toolchain).
- System dependencies required by Slint on your target platform.
- Mopidy with its WebSocket frontend enabled for live service testing.

On Debian/Ubuntu, common Slint build dependencies include:

```sh
sudo apt install build-essential pkg-config libfontconfig1-dev \
  libxkbcommon-dev libxkbcommon-x11-0 libx11-dev libx11-xcb-dev \
  libxcb1-dev libxcb-render0-dev libxcb-shape0-dev libxcb-xfixes0-dev
```

The exact native dependencies vary by display backend and distribution.

## Build

From the workspace root:

```sh
cp config.example.toml config.toml
cargo check --workspace
cargo run -p player-app
```

The GUI is designed to start even when Mopidy is unavailable. In this first scaffold, automatic reconnect is not yet implemented.

Set logging verbosity with:

```sh
RUST_LOG=debug cargo run -p player-app
```

## Mopidy

Default endpoint:

```text
ws://127.0.0.1:6680/mopidy/ws
```

The adapter currently implements:

- `core.playback.play`
- `core.playback.pause`
- `core.playback.stop`
- `core.playback.next`
- `core.playback.previous`
- `core.playback.seek`
- `core.playback.get_state`
- `core.playback.get_current_tl_track`
- `core.playback.get_time_position`
- `core.library.search`

It listens for:

- `event:track_playback_started`
- `event:track_playback_ended`
- `event:playback_state_changed`

## Current limitations / next work

This is a first-stage scaffold, not yet a production-ready player.

1. Add robust Mopidy reconnect supervision and resynchronise state after reconnect.
2. Add typed command responses and user-facing command errors.
3. Add playlist, queue and complete library browsing use cases.
4. Implement Snapcast TCP JSON-RPC in `player-snapcast`.
5. Implement systemd/process supervision in `player-service-manager`.
6. Add tests with a mock Mopidy WebSocket server and application-port mocks.
7. Add coordinated runtime and GUI shutdown.
8. Add authentication/TLS support if connecting to services across untrusted networks.

## Architecture notes

- `player-domain` has no dependency on Slint, Tokio or protocol adapters.
- `player-application` defines ports and application-level commands/state.
- `player-mopidy` implements the Mopidy port.
- `player-snapcast` and `player-service-manager` are placeholders for the next milestones.
- `player-gui` owns all Slint-specific code.
- `player-app` is the composition root.
