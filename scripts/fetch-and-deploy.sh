#!/usr/bin/env bash
set -euo pipefail

# Import .env variables
set -o allexport
source .env
set +o allexport

WORKFLOW="engineering.yml"
ARTIFACT="music-player-engineering"
BUILD_DIR="./build"

BRANCH=$(git branch --show-current)

if [ -z "$BRANCH" ]; then
  echo "Not currently on a named branch"
  exit 1
fi

echo "Fetching engineering build for: $BRANCH"

RUN_ID=$(gh run list \
  --workflow "$WORKFLOW" \
  --branch "$BRANCH" \
  --status success \
  --limit 1 \
  --json databaseId \
  --jq '.[0].databaseId // empty')

if [ -z "$RUN_ID" ]; then
  echo "No successful engineering build found"
  exit 1
fi

echo "Downloading run $RUN_ID"

rm -rf "$BUILD_DIR"
mkdir -p "$BUILD_DIR"

gh run download "$RUN_ID" \
  --name "$ARTIFACT" \
  --dir "$BUILD_DIR"

echo "Deploying to Raspberry Pi"

scp "$BUILD_DIR/music-player-engineering.tar.gz" \
  "$PI_HOST:/tmp/"

ssh -t "$PI_HOST" '
    sudo systemctl stop music-player
    sudo tar -xzf /tmp/music-player-engineering.tar.gz \
        -C /opt/music-player
    sudo systemctl start music-player
'

echo "Deployment complete"
