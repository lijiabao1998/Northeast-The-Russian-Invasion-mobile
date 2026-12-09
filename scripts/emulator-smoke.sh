#!/usr/bin/env bash
# On a booted Android emulator: install the APK, start the game, tap 开始生存 on
# the start menu, walk with the touch stick, and check that it keeps running and
# logs its frame times. Pictures, the log and the NEPERF/NEPAD lines go to $SMOKE_OUT.
#
#   scripts/emulator-smoke.sh Northeast-x86_64-debug.apk
#
# The emulator draws with SwiftShader (on the CPU), so its frame times say nothing
# about a phone's; this only shows that the APK starts, unpacks its data, draws the
# town, and takes touch on the menu and on the stick. On a CI runner a frame takes
# about three seconds, and the game moves at most 0.1 s of play a frame, so the
# stick is held for over a minute to walk a few metres.
set -euo pipefail

APK="${1:?usage: emulator-smoke.sh APK}"
PKG="uk.lijiabao.northeast"
OUT="${SMOKE_OUT:-emulator-smoke}"
BOOT_SECS="${BOOT_SECS:-300}"
mkdir -p "$OUT"

log() { printf '%s %s\n' "$(date -u +%H:%M:%S)" "$*"; }
alive() { [[ -n "$(adb shell pidof -s "$PKG" 2>/dev/null | tr -d '\r')" ]]; }
lines() { adb logcat -d 2>/dev/null | tr -d '\r' | grep -E "$1" || true; }
shot() { adb exec-out screencap -p > "$OUT/$1.png" 2>/dev/null || true; }

# Wait up to $2 seconds for a log line matching $1; print the newest one.
# Messages go to stderr, so a caller can keep the line itself.
wait_for() {
  local pattern="$1" secs="$2" waited=0
  while (( waited < secs )); do
    local found
    found="$(lines "$pattern" | tail -n 1)"
    if [[ -n "$found" ]]; then
      printf '%s\n' "$found"
      return 0
    fi
    # The process takes a moment to appear after `am start`.
    if (( waited >= 30 )) && ! alive; then
      log "the game is not running (waiting for: $pattern)" >&2
      return 1
    fi
    sleep 3
    waited=$((waited + 3))
  done
  log "gave up after ${secs}s waiting for: $pattern" >&2
  return 1
}

# Centre of a NEPAD button, in screen pixels: "<x> <y>".
centre() {
  local line rect
  line="$(lines "NEPAD screen=$1 .*label=\"$2\"" | tail -n 1)"
  [[ -n "$line" ]] || return 1
  rect="$(sed -n 's/.*rect=\([-0-9,]*\).*/\1/p' <<< "$line")"
  awk -F, -v s="$SCALE" '{printf "%d %d\n", ($1+$3)/2*s, ($2+$4)/2*s}' <<< "$rect"
}

# A small phone held sideways keeps SwiftShader quick: 800×360 pixels, which the
# game scales to 1600×720 logical pixels (half a pixel each). The density makes
# Android treat it as a phone (360 dp wide is a tablet, with a taskbar). At
# 1200×540 the first frames took up to 7.6 s.
adb wait-for-device
adb shell 'while [[ -z $(getprop sys.boot_completed) ]]; do sleep 1; done'
adb shell wm size 360x800
adb shell wm density 240
adb shell settings put system accelerometer_rotation 0
adb shell settings put system user_rotation 1
# Android shows a "Viewing full screen" card the first time an app hides the bars.
adb shell settings put secure immersive_mode_confirmations confirmed
SCALE=0.5
# boot_completed comes before Android has finished starting up: wait for the
# start-up broadcasts to finish and then a little longer.
adb shell am wait-for-broadcast-idle > /dev/null 2>&1 || true
sleep 30

adb install -r -t "$APK"
adb logcat -c
# As the launcher does: StartActivity turns the screen sideways from the upright
# home screen, then opens the game. Opened directly, the game was sometimes made
# in the middle of the turn and Android rebuilt it (runs 3 and 6), which Bevy does
# not survive.
adb shell am start -n "$PKG/.StartActivity"

FAIL=0
fail() { log "FAIL: $*"; FAIL=1; }

# First start: copy 20 MB out of the APK, build the town, draw the start menu.
if first="$(wait_for 'NEPERF' "$BOOT_SECS")"; then
  log "first frame times: ${first##*NEPERF }"
else
  fail "no NEPERF line"
fi
pid0="$(adb shell pidof -s "$PKG" 2>/dev/null | tr -d '\r')"
scale_line="$(lines 'NESCALE' | tail -n 1)"
log "scale: ${scale_line##*NESCALE }"
if [[ "$scale_line" =~ scale=([0-9.]+) ]]; then SCALE="${BASH_REMATCH[1]}"; fi
wait_for 'NEPAD screen=Start' 60 > /dev/null || true
shot 1-start

# Tap 开始生存 with a finger (not the keyboard): the menus must take touch.
if xy="$(centre Start '开始生存')"; then
  log "tap 开始生存 at $xy"
  # shellcheck disable=SC2086
  adb shell input tap $xy
else
  fail "no NEPAD line for 开始生存"
fi
wait_for 'NEPERF .*started=true' 180 > /dev/null || fail "tapping 开始生存 did not start a run"
wait_for 'NEPAD screen=Playing .*label="stick"' 120 > /dev/null || fail "no stick on screen"
sleep 15
shot 2-playing
before="$(lines 'NEPERF' | tail -n 1)"

# Thumb on the stick: down in its middle, push up for 50 s, then right for 30 s.
if xy="$(centre Playing stick)"; then
  read -r cx cy <<< "$xy"
  push="$(awk -v s="$SCALE" 'BEGIN{printf "%d", 50*s}')"
  log "stick at $cx,$cy; push $push px"
  adb shell input motionevent DOWN "$cx" "$cy"
  adb shell input motionevent MOVE "$cx" "$((cy - push / 2))"
  adb shell input motionevent MOVE "$cx" "$((cy - push))"
  sleep 50
  shot 3-walking
  adb shell input motionevent MOVE "$((cx + push))" "$cy"
  sleep 30
  adb shell input motionevent UP "$((cx + push))" "$cy"
else
  fail "no NEPAD line for the stick"
fi
sleep 15
after="$(lines 'NEPERF' | tail -n 1)"
shot 4-walked

adb logcat -d > "$OUT/logcat.txt" || true
lines 'NEPERF|NEPAD|NESCALE' | grep -v RustStdoutStderr > "$OUT/northeast-lines.txt" || true
log "before: ${before##*NEPERF }"
log "after:  ${after##*NEPERF }"

alive || fail "the game is not running at the end"
pid1="$(adb shell pidof -s "$PKG" 2>/dev/null | tr -d '\r')"
[[ "$pid0" == "$pid1" ]] || fail "the game's process changed ($pid0 to $pid1): Android rebuilt the activity"
if grep -E 'activity destroyed' "$OUT/logcat.txt" > "$OUT/destroyed.txt"; then
  fail "the game's activity was destroyed:"
  head -5 "$OUT/destroyed.txt"
fi
if grep -E 'FATAL EXCEPTION|Fatal signal|panicked at' "$OUT/logcat.txt" > "$OUT/crashes.txt"; then
  fail "a crash or a panic in the log:"
  head -20 "$OUT/crashes.txt"
fi
if grep -E "ANR in .*$PKG" "$OUT/logcat.txt" > "$OUT/anr.txt"; then
  fail "Android called the game not responding:"
  head -5 "$OUT/anr.txt"
fi
pos() { sed -n 's/.*player=\([-0-9.]*\),\([-0-9.]*\).*/\1 \2/p' <<< "$1"; }
read -r x0 y0 <<< "$(pos "$before")"
read -r x1 y1 <<< "$(pos "$after")"
moved="$(awk -v a="${x0:-0}" -v b="${y0:-0}" -v c="${x1:-0}" -v d="${y1:-0}" 'BEGIN{printf "%.2f", sqrt((c-a)^2+(d-b)^2)}')"
log "walked ${moved} m with the stick"
awk -v m="$moved" 'BEGIN{exit !(m >= 1.0)}' || fail "the stick did not move the player"

if (( FAIL )); then
  log "Smoke test FAILED (see $OUT/)"
  exit 1
fi
log "Smoke test OK"
