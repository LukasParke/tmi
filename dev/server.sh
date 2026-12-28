#!/usr/bin/env bash
# A throwaway Plex Media Server with an invented music library, to run tmi against.
#
#   dev/server.sh up      make the music (first time), start the server, scan it
#   dev/server.sh down    stop the server and delete its data
#   dev/server.sh logs    print its log
#
# The server is never claimed, so no Plex account is involved. It listens on
# localhost only. Needs ffmpeg, and Docker or Podman.
#
# Settings: ENGINE, TMI_DEV_PORT (default 32411), TMI_DEV_MUSIC (default dev/music)
set -euo pipefail

IMAGE="docker.io/plexinc/pms-docker@sha256:a2b03d75aa16f422488c692935cab476d966b75f2af3c93bb6d910c6051906f5"
NAME="tmi-plex-dev"
PORT="${TMI_DEV_PORT:-32411}"
BASE="http://127.0.0.1:$PORT"
ROOT="$(cd "$(dirname "$0")" && pwd)"
MUSIC="${TMI_DEV_MUSIC:-$ROOT/music}"

if [ -z "${ENGINE:-}" ]; then
  if docker info >/dev/null 2>&1; then ENGINE=docker; else ENGINE=podman; fi
fi
plex() { curl -sf -m 20 -H 'Accept: application/json' -H 'X-Plex-Client-Identifier: tmi-dev' "$@"; }

case "${1:-}" in
up)
  if [ ! -d "$MUSIC" ]; then
    # Made elsewhere first, so that a failure doesn't leave half a library behind.
    rm -rf "$MUSIC.part"
    cargo run --release --manifest-path "$ROOT/seed/Cargo.toml" -- "$MUSIC.part"
    mv "$MUSIC.part" "$MUSIC"
  fi
  "$ENGINE" rm -f -v "$NAME" >/dev/null 2>&1 || true
  # ALLOWED_NETWORKS lets this machine reach an unclaimed server without a token.
  "$ENGINE" run -d --name "$NAME" -p "127.0.0.1:$PORT:32400" -e TZ=UTC \
    -e ALLOWED_NETWORKS=127.0.0.0/8,10.0.0.0/8,172.16.0.0/12,192.168.0.0/16 \
    -v "$MUSIC:/data/music:ro" --security-opt label=disable "$IMAGE" >/dev/null
  for _ in $(seq 120); do
    # It answers before its plugins are loaded; `startState` is gone when it is done.
    if state=$(plex "$BASE/identity") && [[ "$state" != *startState* ]]; then break; fi
    sleep 2
  done
  plex -X PUT "$BASE/:/prefs?FriendlyName=Listening%20Room" >/dev/null
  plex -X POST "$BASE/library/sections?name=Music&type=artist&agent=tv.plex.agents.none&scanner=Plex%20Music&language=en-US&location=/data/music" >/dev/null
  want=$(find "$MUSIC" -type f ! -name '*.jpg' ! -name '*.lrc' | wc -l | tr -d ' ')
  for _ in $(seq 120); do
    have=$(plex "$BASE/library/sections/1/all?type=10" | sed -n 's/^{"MediaContainer":{"size":\([0-9]*\).*/\1/p')
    [ "${have:-0}" -ge "$want" ] && break
    sleep 2
  done
  echo "Plex is ready at $BASE with ${have:-0} of $want tracks:  TMI_TOKEN=none tmi login $BASE"
  ;;
down) "$ENGINE" rm -f -v "$NAME" >/dev/null ;;
logs) "$ENGINE" logs "$NAME" ;;
*) sed -n '2,12s/^# \{0,1\}//p' "$0"; exit 2 ;;
esac
