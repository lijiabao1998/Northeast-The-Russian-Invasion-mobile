#!/usr/bin/env bash
# On a booted Android emulator: install the APK, start the game with a finger,
# and try the touch controls the way a player would:
#
#   1. on the start menu, switch to the 18:10 start (armed, with militia) and tap 开始生存;
#   2. tap the ground to aim, hold 开火, and see the rounds go down;
#   3. open and close the 更多 drawer;
#   4. press Back: the pause menu opens; Back again: the game goes on;
#   5. walk with the stick;
#   6. press Home: the game saves and pauses; open it again from the launcher:
#      the same process comes back to the pause menu and draws again.
#
# It checks that the game keeps running in one process throughout. Pictures, the
# log and the NEPERF/NEPAD/NEAIM/NELIFE/NEBACK lines go to $SMOKE_OUT.
#
#   scripts/emulator-smoke.sh Northeast-x86_64-debug.apk
#
# The emulator draws with SwiftShader (on the CPU), so its frame times say nothing
# about a phone's; this only shows that the APK starts, unpacks its data, draws the
# town and takes touch. On a CI runner a frame takes a second or more, and the game
# moves at most 0.1 s of play a frame, so the stick is held for over a minute to
# walk a few metres.
set -euo pipefail

APK="${1:?usage: emulator-smoke.sh APK}"
PKG="uk.lijiabao.northeast"
OUT="${SMOKE_OUT:-emulator-smoke}"
BOOT_SECS="${BOOT_SECS:-300}"
mkdir -p "$OUT"

log() { printf '%s %s\n' "$(date -u +%H:%M:%S)" "$*"; }
alive() { [[ -n "$(adb shell pidof -s "$PKG" 2>/dev/null | tr -d '\r')" ]]; }
lines() { adb logcat -d 2>/dev/null | tr -d '\r' | grep -E "$1" || true; }
count() { lines "$1" | wc -l | tr -d ' '; }
shot() { adb exec-out screencap -p > "$OUT/$1.png" 2>/dev/null || true; }

# Wait up to $2 seconds for more than $3 (default 0) log lines matching $1;
# print the newest one. Messages go to stderr, so a caller can keep the line.
wait_for() {
  local pattern="$1" secs="$2" had="${3:-0}" waited=0
  while (( waited < secs )); do
    if (( $(count "$pattern") > had )); then
      lines "$pattern" | tail -n 1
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

# Centre of a NEPAD button, in screen pixels: "<x> <y>". $2 is a pattern for its label.
centre() {
  local line rect
  line="$(lines "NEPAD screen=$1 .*label=\"$2\"" | tail -n 1)"
  [[ -n "$line" ]] || return 1
  rect="$(sed -n 's/.*rect=\([-0-9,]*\).*/\1/p' <<< "$line")"
  awk -F, -v s="$SCALE" '{printf "%d %d\n", ($1+$3)/2*s, ($2+$4)/2*s}' <<< "$rect"
}

# A logical point (as the game lays out its 1600×720 screen) in screen pixels.
px() { awk -v x="$1" -v y="$2" -v s="$SCALE" 'BEGIN{printf "%d %d\n", x*s, y*s}'; }

field() { sed -n "s/.*$1=\([-0-9.,]*\).*/\1/p" <<< "$2"; }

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
# The checks count lines from the start: keep the whole run in the log.
adb logcat -G 16M || true
adb logcat -c
# As the launcher does: StartActivity turns the screen sideways from the upright
# home screen, then opens the game. Opened directly, the game was sometimes made
# in the middle of the turn and Android rebuilt it (runs 3 and 6), which Bevy does
# not survive.
LAUNCH=(am start -a android.intent.action.MAIN -c android.intent.category.LAUNCHER -f 0x10200000 -n "$PKG/.StartActivity")
adb shell "${LAUNCH[@]}"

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

# 1. The 18:10 start: a rifle, rounds and militia. Then 开始生存, with a finger
# (not the keyboard): the menus must take touch.
if xy="$(centre Start '开局时段[^"]*')"; then
  log "tap 开局时段 at $xy"
  # shellcheck disable=SC2086
  adb shell input tap $xy
  sleep 8
else
  fail "no NEPAD line for 开局时段"
fi
if xy="$(centre Start '开始生存')"; then
  log "tap 开始生存 at $xy"
  # shellcheck disable=SC2086
  adb shell input tap $xy
else
  fail "no NEPAD line for 开始生存"
fi
wait_for 'NEPERF .*started=true' 180 > /dev/null || fail "tapping 开始生存 did not start a run"
wait_for 'NEPAD screen=Playing .*label="stick"' 120 > /dev/null || fail "no stick on screen"
sleep 10
shot 2-playing

# 2. Tap the ground above the player (the camera keeps the player in the middle),
# then hold 开火.
read -r gx gy <<< "$(px 800 250)"
log "tap the ground at $gx,$gy"
adb shell input tap "$gx" "$gy"
if aimed="$(wait_for 'NEAIM at=' 60)"; then
  log "aim: ${aimed##*NEAIM }"
else
  fail "a tap on the ground did not aim"
fi
had="$(count 'NEPERF')"
wait_for 'NEPERF' 30 "$had" > /dev/null || true
ammo0="$(field ammo "$(lines 'NEPERF' | tail -n 1)")"
if xy="$(centre Playing '开火')"; then
  read -r fx fy <<< "$xy"
  log "hold 开火 at $fx,$fy (rounds before: ${ammo0:-?})"
  adb shell input motionevent DOWN "$fx" "$fy"
  sleep 12
  shot 3-firing
  adb shell input motionevent UP "$fx" "$fy"
else
  fail "no NEPAD line for 开火"
fi
had="$(count 'NEPERF')"
wait_for 'NEPERF' 30 "$had" > /dev/null || true
ammo1="$(field ammo "$(lines 'NEPERF' | tail -n 1)")"
log "rounds after holding 开火: ${ammo1:-?}"
awk -v a="${ammo0:-0}" -v b="${ammo1:-0}" 'BEGIN{exit !(b < a)}' || fail "holding 开火 did not fire (rounds ${ammo0:-?} then ${ammo1:-?})"

# 3. 更多 opens the drawer (its buttons are logged), and closes it again.
if xy="$(centre Playing '更多')"; then
  had="$(count 'NEPAD screen=Playing .*label="N 换枪"')"
  # shellcheck disable=SC2086
  adb shell input tap $xy
  if wait_for 'NEPAD screen=Playing .*label="N 换枪"' 60 "$had" > /dev/null; then
    shot 4-drawer
  else
    fail "更多 did not open the drawer"
  fi
  # shellcheck disable=SC2086
  adb shell input tap $xy
  sleep 6
else
  fail "no NEPAD line for 更多"
fi

# 4. Back opens the pause menu, and Back again goes on playing.
had="$(count 'NEPAD screen=Paused')"
adb shell input keyevent KEYCODE_BACK
if wait_for 'NEPAD screen=Paused' 60 "$had" > /dev/null; then
  shot 5-back-paused
  had="$(count 'NEPAD screen=Playing')"
  adb shell input keyevent KEYCODE_BACK
  wait_for 'NEPAD screen=Playing' 60 "$had" > /dev/null || fail "Back on the pause menu did not go back to the game"
else
  fail "Back did not open the pause menu"
fi
sleep 6
before="$(lines 'NEPERF' | tail -n 1)"

# 5. Thumb on the stick: down in its middle, push up for 50 s, then right for 30 s.
if xy="$(centre Playing stick)"; then
  read -r cx cy <<< "$xy"
  push="$(awk -v s="$SCALE" 'BEGIN{printf "%d", 50*s}')"
  log "stick at $cx,$cy; push $push px"
  adb shell input motionevent DOWN "$cx" "$cy"
  adb shell input motionevent MOVE "$cx" "$((cy - push / 2))"
  adb shell input motionevent MOVE "$cx" "$((cy - push))"
  sleep 50
  shot 6-walking
  adb shell input motionevent MOVE "$((cx + push))" "$cy"
  sleep 30
  adb shell input motionevent UP "$((cx + push))" "$cy"
else
  fail "no NEPAD line for the stick"
fi
sleep 10
after="$(lines 'NEPERF' | tail -n 1)"
shot 7-walked

# 6. Home: the game saves and pauses. Open it again as the launcher does: the
# same process, on the pause menu, still drawing.
had_paused="$(count 'NEPAD screen=Paused')"
adb shell input keyevent KEYCODE_HOME
if saved="$(wait_for 'NELIFE suspended' 60)"; then
  log "home: ${saved##*NELIFE }"
  [[ "$saved" == *"saved=auto"* ]] || fail "going home did not save"
else
  fail "going home was not seen (no NELIFE line)"
fi
sleep 15
shot 8-home
frames_away="$(field frames "$(lines 'NEPERF' | tail -n 1)")"
adb shell "${LAUNCH[@]}"
wait_for 'NELIFE resumed' 120 > /dev/null || fail "coming back was not seen (no NELIFE resumed)"
if wait_for 'NEPAD screen=Paused' 120 "$had_paused" > /dev/null; then
  sleep 10
  shot 9-back-from-home
else
  fail "coming back did not show the pause menu"
fi
had="$(count 'NEPERF')"
if back="$(wait_for 'NEPERF' 60 "$had")"; then
  frames_back="$(field frames "$back")"
  log "frames before home ${frames_away:-?}, after coming back ${frames_back:-?}"
  awk -v a="${frames_away:-0}" -v b="${frames_back:-0}" 'BEGIN{exit !(b > a)}' || fail "the game did not draw after coming back"
else
  fail "no frame times after coming back"
fi
had="$(count 'NEPAD screen=Playing')"
adb shell input keyevent KEYCODE_BACK
wait_for 'NEPAD screen=Playing' 60 "$had" > /dev/null || fail "Back after coming home did not go back to the game"
sleep 6
shot 10-playing-again

adb logcat -d > "$OUT/logcat.txt" || true
lines 'NEPERF|NEPAD|NESCALE|NEAIM|NELIFE|NEBACK' | grep -v RustStdoutStderr > "$OUT/northeast-lines.txt" || true
log "before walking: ${before##*NEPERF }"
log "after walking:  ${after##*NEPERF }"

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
grep -q 'NEBACK' "$OUT/logcat.txt" || fail "Back never reached MainActivity (no NEBACK line)"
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
