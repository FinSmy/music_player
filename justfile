build:
  cargo build

run:
  cargo run -p player-app

debug-run:
  RUST_LOG=debug cargo run -p player-app
