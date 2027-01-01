#!/bin/sh
# Checks that mThreads.app opens on macOS:
#   ./packaging/macos/smoke-test.sh out/mThreads.app
# Starts the app with an empty home folder (so no settings are remembered), waits for
# "started with" in its log, checks that it is still running two seconds later, then quits it.
set -eu

APP="$1"
TIMEOUT="${2:-40}"
BIN="$APP/Contents/MacOS/mthreads"
HOME_DIR="$(mktemp -d)"
LOG="$HOME_DIR/Library/Application Support/mThreads/mthreads.log"

HOME="$HOME_DIR" "$BIN" &
PID=$!

started=no
waited=0
while [ "$waited" -lt "$TIMEOUT" ]; do
    if [ -f "$LOG" ] && grep -q "started with" "$LOG"; then
        started=yes
        break
    fi
    sleep 1
    waited=$((waited + 1))
done
sleep 2
running=no
if kill -0 "$PID" 2>/dev/null; then
    running=yes
fi

if [ -f "$LOG" ]; then
    sed 's/^/       /' "$LOG"
fi
kill "$PID" 2>/dev/null || true
wait "$PID" 2>/dev/null || true
rm -rf "$HOME_DIR"

if [ "$started" = yes ] && [ "$running" = yes ]; then
    echo "ok   the app opened"
else
    echo "FAIL started: $started, still running: $running"
    exit 1
fi
