#!/usr/bin/env bash
# On a booted Android emulator: install the APK, start the game with a finger,
# and try the touch controls the way a player would:
#
#   1. on the start menu, switch to the 18:10 start (armed, with militia) and tap 开始生存;
#   2. tap the ground to aim, hold 开火, and see the rounds go down;
#   3. open and close the 更多 drawer;
#   4. pinch the street view with two fingers, out and back in;
#   5. open the tactical map: pinch it, drag it, tap it to send a militiaman,
#      and close it;
#   6. press Back: the pause menu opens; go through the five 界面大小 sizes there
#      and see the screen's logical size follow; open 操作与按键说明 and drag it
#      up with a finger (it scrolls); Back again: the game goes on;
#   7. walk with the stick;
#   8. press Home: the game saves and pauses; open it again from the launcher:
#      the same process comes back to the pause menu and draws again.
#
# It checks that the game keeps running in one process throughout. Pictures, the
# log and the game's NE… lines go to $SMOKE_OUT.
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

# The game's logical screen (its layout units) and screen pixels per logical
# pixel, from the newest NESCALE line. They change with 界面大小.
LW=1600
LH=720
rescale() {
  local l
  l="$(lines 'NESCALE' | tail -n 1)"
  if [[ "$l" =~ scale=([0-9.]+) ]]; then SCALE="${BASH_REMATCH[1]}"; fi
  if [[ "$l" =~ logical=([0-9]+)x([0-9]+) ]]; then LW="${BASH_REMATCH[1]}"; LH="${BASH_REMATCH[2]}"; fi
}

# A point a share of the way across and down the screen, in screen pixels.
at() { awk -v fx="$1" -v fy="$2" -v w="$LW" -v h="$LH" -v s="$SCALE" 'BEGIN{printf "%d %d\n", fx*w*s, fy*h*s}'; }

field() { sed -n "s/.*$1=\([-0-9.,]*\).*/\1/p" <<< "$2"; }

# Two fingers at once, which `adb shell input` cannot do: raw events written to
# the emulator's touch screen (multi-touch protocol B). The touch screen counts
# in its own numbers across the phone held upright, so a point on the sideways
# screen is turned back first; which way the turn goes is found once, by placing
# one finger and reading where the game says it landed (NEFINGER).
TOUCH_DEV=""
TMAX_X=0
TMAX_Y=0
ROT=""
NAT_W=360
NAT_H=800
# Every multi-touch screen, one a line: "<device> <max x> <max y> <name>". The
# emulator has one for each display it could have; the first display's (a name
# ending in _1, or no number) comes first.
list_touch() {
  adb shell getevent -pl 2>/dev/null | tr -d '\r' | awk '
    function flush() { if (dev != "" && mx > 0 && my > 0) { r = (name ~ /_1$/ || name !~ /_[0-9]+$/) ? 0 : 1; print r, dev, mx, my, name } }
    /^add device/ { flush(); dev = $NF; mx = 0; my = 0; name = "" }
    /^ *name:/ { name = $0; sub(/^ *name: *"?/, "", name); sub(/"$/, "", name); gsub(/ /, "_", name) }
    /ABS_MT_POSITION_X/ { for (i = 1; i <= NF; i++) if ($i == "max") { mx = $(i + 1); sub(",", "", mx) } }
    /ABS_MT_POSITION_Y/ { for (i = 1; i <= NF; i++) if ($i == "max") { my = $(i + 1); sub(",", "", my) } }
    END { flush() }' | sort -s -k1,1n | cut -d' ' -f2- || true
}
# Writing to a touch screen needs root: the google_apis images give adb root
# (`adb root` before the run); failing that, `su 0`.
RAW_SU=0
raw_ok() {
  [[ "$(adb shell id -u 2>/dev/null | tr -d '\r')" == 0 ]] && return 0
  if [[ "$(adb shell su 0 id -u 2>/dev/null | tr -d '\r')" == 0 ]]; then RAW_SU=1; return 0; fi
  return 1
}
rawsh() {
  if [[ "$RAW_SU" == 1 ]]; then adb shell "su 0 sh -c \"$1\"" || true; else adb shell "$1" || true; fi
}
# Sideways screen pixels to the touch screen's numbers, turned one way (a) or the other (b).
dev_xy() {
  awk -v x="$1" -v y="$2" -v r="$3" -v w="$NAT_W" -v h="$NAT_H" -v mx="$TMAX_X" -v my="$TMAX_Y" 'BEGIN{
    if (r == "a") { nx = w - y; ny = x } else { nx = y; ny = h - x }
    printf "%d %d\n", nx / w * mx, ny / h * my }'
}
ev() { printf 'sendevent %s %s %s %s; ' "$TOUCH_DEV" "$1" "$2" "$3"; }
syn() { ev 0 0 0; }
# Finger in slot $1 (tracking id $2) down at touch-screen numbers $3,$4.
put() { ev 3 47 "$1"; ev 3 57 "$2"; ev 3 53 "$3"; ev 3 54 "$4"; ev 3 58 60; ev 3 48 6; }
lift_all() { ev 3 47 0; ev 3 57 -1; ev 3 47 1; ev 3 57 -1; ev 1 330 0; syn; }
# One finger down and up at screen pixels $1,$2, turned $3.
raw_tap() {
  local dx dy
  read -r dx dy <<< "$(dev_xy "$1" "$2" "$3")"
  rawsh "$(put 0 700 "$dx" "$dy")$(ev 1 330 1)$(syn) sleep 0.5; $(ev 3 47 0)$(ev 3 57 -1)$(ev 1 330 0)$(syn)"
}
# Two fingers: down at ($1,$2) and ($3,$4), moved in six steps to ($5,$6) and
# ($7,$8), held a few seconds (the emulator draws a frame a second or two) and
# lifted. Screen pixels.
two_fingers() {
  local cmd="" k ax ay bx by adx ady bdx bdy
  read -r adx ady <<< "$(dev_xy "$1" "$2" "$ROT")"
  read -r bdx bdy <<< "$(dev_xy "$3" "$4" "$ROT")"
  cmd+="$(put 0 701 "$adx" "$ady")$(ev 1 330 1)$(syn) sleep 0.4; "
  cmd+="$(put 1 702 "$bdx" "$bdy")$(syn) sleep 0.8; "
  for k in 1 2 3 4 5 6; do
    read -r ax ay bx by <<< "$(awk -v k="$k" -v a="$1" -v b="$2" -v c="$3" -v d="$4" -v e="$5" -v f="$6" -v g="$7" -v h="$8" \
      'BEGIN{t = k / 6; printf "%d %d %d %d\n", a + (e - a) * t, b + (f - b) * t, c + (g - c) * t, d + (h - d) * t}')"
    read -r adx ady <<< "$(dev_xy "$ax" "$ay" "$ROT")"
    read -r bdx bdy <<< "$(dev_xy "$bx" "$by" "$ROT")"
    cmd+="$(ev 3 47 0)$(ev 3 53 "$adx")$(ev 3 54 "$ady")$(ev 3 47 1)$(ev 3 53 "$bdx")$(ev 3 54 "$bdy")$(syn) sleep 0.6; "
  done
  cmd+="sleep 5; $(lift_all)"
  rawsh "$cmd"
}

# A small phone held sideways keeps SwiftShader quick: 800×360 pixels, which the
# game scales to 1600×720 logical pixels (half a pixel each). The density makes
# Android treat it as a phone (360 dp wide is a tablet, with a taskbar). At
# 1200×540 the first frames took up to 7.6 s.
adb wait-for-device
adb shell 'while [[ -z $(getprop sys.boot_completed) ]]; do sleep 1; done'
# Raw touch events (two fingers, step 4) are written as root. adbd restarts.
adb root > /dev/null 2>&1 || true
sleep 3
adb wait-for-device
for _ in $(seq 30); do adb shell true > /dev/null 2>&1 && break; sleep 1; done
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
# With pipefail a missing pid terminates this script before its final log
# collection. Keep the first failure and the OS exit reason for that case.
startup_evidence() {
  local status=$?
  if (( status != 0 )); then
    adb logcat -d > "$OUT/startup-logcat.txt" || true
    adb shell dumpsys activity exit-info "$PKG" > "$OUT/startup-exit.txt" || true
    grep -E 'panicked at|FATAL EXCEPTION|Fatal signal|ANR in|activity destroyed|lowmemorykiller' "$OUT/startup-logcat.txt" | tail -n 30 || true
    head -n 28 "$OUT/startup-exit.txt" || true
  fi
  exit "$status"
}
trap startup_evidence EXIT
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
  exit 1
fi
pid0="$(adb shell pidof -s "$PKG" 2>/dev/null | tr -d '\r')"
[[ -n "$pid0" ]] || { fail "no game process after first frame"; exit 1; }
trap - EXIT
scale_line="$(lines 'NESCALE' | tail -n 1)"
log "scale: ${scale_line##*NESCALE }"
rescale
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

# Use the reported button bounds. Reading and dismissing a page must
# not aim at the street underneath it or interfere with the next gesture.
if xy="$(centre Playing '简报')"; then
  had="$(count 'NEPAD screen=Playing .*label="简报"')"
  had_aim="$(count 'NEAIM at=')"
  adb shell input tap $xy
  if wait_for 'NEPAD screen=Playing .*label="下页"' 60 > /dev/null; then
    shot 2-brief
    xy="$(centre Playing '下页')"
    adb shell input tap $xy
    if wait_for 'NEBRIEF page=2' 60 > /dev/null; then
      shot 2-brief-next
    else
      fail "tapping 下页 didn't advance the brief"
    fi
    read -r bx by <<< "$(centre Playing 'brief-card')"
    adb shell input tap "$bx" "$by"
    wait_for 'NEPAD screen=Playing .*label="简报"' 60 "$had" > /dev/null || fail "tapping the brief didn't close it"
    (( $(count 'NEAIM at=') == had_aim )) || fail "a tap through the brief changed the street aim"
  else
    fail "tapping 简报 didn't open the first page"
  fi
else
  fail "no NEPAD line for 简报"
fi

# 2. Tap the ground above the player (the camera keeps the player in the middle),
# then hold 开火.
read -r gx gy <<< "$(at 0.5 0.35)"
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

# 4. Two fingers on the street: spread apart, the view zooms in; together again,
# out. First one finger, to learn which way the touch screen is turned.
mapfile -t SCREENS < <(list_touch | head -n 4)
if (( ${#SCREENS[@]} == 0 )); then
  fail "no multi-touch screen in getevent"
elif ! raw_ok; then
  fail "no root to write raw touch events (adb root and su 0 both refused)"
else
  log "touch screens: ${SCREENS[*]} (su: $RAW_SU)"
  read -r tx ty <<< "$(at 0.30 0.30)"
  for screen in "${SCREENS[@]}"; do
    read -r TOUCH_DEV TMAX_X TMAX_Y tname <<< "$screen"
    for r in a b; do
      had="$(count 'NEFINGER down')"
      raw_tap "$tx" "$ty" "$r"
      if got="$(wait_for 'NEFINGER down' 20 "$had")"; then
        read -r lx ly <<< "$(sed -n 's/.*at=\([-0-9]*\),\([-0-9]*\).*/\1 \2/p' <<< "$got")"
        if awk -v gx="$lx" -v gy="$ly" -v x="$tx" -v y="$ty" -v s="$SCALE" 'BEGIN{exit !((gx - x / s) ^ 2 + (gy - y / s) ^ 2 < 400)}'; then
          ROT="$r"
          log "a raw finger at $tx,$ty on $TOUCH_DEV ($tname) landed at logical $lx,$ly (turned $r)"
          break
        fi
        log "$TOUCH_DEV ($tname) turned $r: a raw finger at $tx,$ty landed at logical $lx,$ly"
      else
        log "$TOUCH_DEV ($tname) turned $r: a raw finger at $tx,$ty was not seen"
      fi
      sleep 3
    done
    [[ -n "$ROT" ]] && break
  done
fi
if [[ -n "$ROT" ]]; then
  read -r a0x a0y <<< "$(at 0.36 0.42)"
  read -r b0x b0y <<< "$(at 0.48 0.42)"
  read -r a1x a1y <<< "$(at 0.28 0.42)"
  read -r b1x b1y <<< "$(at 0.56 0.42)"
  had="$(count 'NEPINCH ended on=street')"
  two_fingers "$a0x" "$a0y" "$b0x" "$b0y" "$a1x" "$a1y" "$b1x" "$b1y"
  if out="$(wait_for 'NEPINCH ended on=street' 60 "$had")"; then
    zin="$(field zoom "$out")"
    log "pinched out: street zoom ${zin:-?}"
    awk -v z="${zin:-0}" 'BEGIN{exit !(z >= 1.5)}' || fail "spreading two fingers did not zoom the street in (zoom ${zin:-?})"
    sleep 4
    shot 4a-street-pinched
  else
    fail "two fingers on the street were not a pinch"
  fi
  had="$(count 'NEPINCH ended on=street')"
  two_fingers "$a1x" "$a1y" "$b1x" "$b1y" "$a0x" "$a0y" "$b0x" "$b0y"
  if out="$(wait_for 'NEPINCH ended on=street' 60 "$had")"; then
    zout="$(field zoom "$out")"
    log "pinched in: street zoom ${zout:-?}"
    awk -v a="${zin:-0}" -v b="${zout:-9}" 'BEGIN{exit !(b < a * 0.7)}' || fail "bringing two fingers together did not zoom the street out (zoom ${zin:-?} then ${zout:-?})"
  else
    fail "the second pinch on the street was not seen"
  fi
else
  fail "raw finger events never landed where they were meant to"
fi

# 5. The tactical map: pinch it in, drag it, tap it to send a militiaman, close it.
if xy="$(centre Playing '地图')"; then
  had="$(count 'NEPAD screen=Map .*label="map"')"
  # shellcheck disable=SC2086
  adb shell input tap $xy
  if mline="$(wait_for 'NEPAD screen=Map .*label="map"' 60 "$had")"; then
    shot 5a-map
    read -r mx0 my0 mx1 my1 <<< "$(sed -n 's/.*rect=\([-0-9]*\),\([-0-9]*\),\([-0-9]*\),\([-0-9]*\).*/\1 \2 \3 \4/p' <<< "$mline")"
    log "map at logical $mx0,$my0 to $mx1,$my1"
    # Shares of the map to screen pixels.
    mat() { awk -v fx="$1" -v fy="$2" -v a="$mx0" -v b="$my0" -v c="$mx1" -v d="$my1" -v s="$SCALE" 'BEGIN{printf "%d %d\n", (a + (c - a) * fx) * s, (b + (d - b) * fy) * s}'; }
    if [[ -n "$ROT" ]]; then
      read -r a0x a0y <<< "$(mat 0.42 0.5)"
      read -r b0x b0y <<< "$(mat 0.58 0.5)"
      read -r a1x a1y <<< "$(mat 0.22 0.5)"
      read -r b1x b1y <<< "$(mat 0.78 0.5)"
      had="$(count 'NEMAP zoom=.* by=map')"
      two_fingers "$a0x" "$a0y" "$b0x" "$b0y" "$a1x" "$a1y" "$b1x" "$b1y"
      if out="$(wait_for 'NEMAP zoom=.* by=map' 60 "$had")"; then
        mz="$(field zoom "$out")"
        log "pinched the map: ${out##*NEMAP }"
        awk -v z="${mz:-0}" 'BEGIN{exit !(z >= 2.0)}' || fail "spreading two fingers did not zoom the map in (zoom ${mz:-?})"
        sleep 4
        shot 5b-map-pinched
      else
        fail "two fingers on the map were not a pinch"
      fi
    fi
    before_drag="$(lines 'NEMAP zoom=' | tail -n 1)"
    read -r dx0 dy0 <<< "$(mat 0.5 0.5)"
    read -r dx1 dy1 <<< "$(mat 0.62 0.5)"
    read -r dx2 dy2 <<< "$(mat 0.80 0.5)"
    had="$(count 'NEMAP zoom=.* by=drag')"
    adb shell input motionevent DOWN "$dx0" "$dy0"
    sleep 1
    adb shell input motionevent MOVE "$dx1" "$dy1"
    sleep 1
    adb shell input motionevent MOVE "$dx2" "$dy2"
    sleep 4
    adb shell input motionevent UP "$dx2" "$dy2"
    if out="$(wait_for 'NEMAP zoom=.* by=drag' 60 "$had")"; then
      log "dragged the map: ${out##*NEMAP }"
      [[ "$(field center "$out")" != "$(field center "$before_drag")" ]] || fail "dragging the map did not move it"
    else
      fail "a finger dragged across the map did not move it"
    fi
    had="$(count 'NEMAP order')"
    read -r ox oy <<< "$(mat 0.45 0.45)"
    adb shell input tap "$ox" "$oy"
    if out="$(wait_for 'NEMAP order' 60 "$had")"; then
      log "tapped the map: ${out##*NEMAP }"
    else
      fail "a tap on the map sent no militiaman"
    fi
    sleep 4
    shot 5c-map-ordered
    if xy="$(centre Map '关闭地图')"; then
      had="$(count 'NEPAD screen=Playing')"
      # shellcheck disable=SC2086
      adb shell input tap $xy
      wait_for 'NEPAD screen=Playing' 60 "$had" > /dev/null || fail "关闭地图 did not close the map"
    else
      fail "no NEPAD line for 关闭地图"
    fi
  else
    fail "地图 did not open the map"
  fi
else
  fail "no NEPAD line for 地图"
fi
sleep 4

# 6. Back opens the pause menu. 界面大小 there goes round the five sizes, and the
# screen's logical size follows; then Back goes on playing.
had="$(count 'NEPAD screen=Paused')"
adb shell input keyevent KEYCODE_BACK
if wait_for 'NEPAD screen=Paused' 60 "$had" > /dev/null; then
  shot 6-back-paused
  for want in small:720 medium:620 large:540 huge:480 auto:; do
    name="${want%%:*}"
    tall="${want##*:}"
    xy="$(centre Paused '界面大小[^"]*')" || { fail "no NEPAD line for 界面大小"; break; }
    had_size="$(count "NESIZE picked=$name")"
    had_pad="$(count 'NEPAD screen=Paused')"
    # shellcheck disable=SC2086
    adb shell input tap $xy
    wait_for "NESIZE picked=$name" 60 "$had_size" > /dev/null || { fail "界面大小 did not move on to $name"; break; }
    if [[ -n "$tall" ]]; then
      wait_for 'NEPAD screen=Paused' 60 "$had_pad" > /dev/null || fail "the pause menu was not laid out again at $name"
      rescale
      log "size $name: logical ${LW}x${LH}, scale $SCALE"
      [[ "$LH" == "$tall" ]] || fail "size $name came to ${LW}x${LH}, not $tall tall"
      if [[ "$name" == small || "$name" == huge ]]; then shot "6-size-$name"; fi
    else
      sleep 6
      rescale
      log "size auto: logical ${LW}x${LH}"
    fi
  done
  # The controls page is taller than this screen: a finger drags it up, and
  # Back goes back to the pause menu.
  if xy="$(centre Paused '操作与按键说明')"; then
    had="$(count 'NEPAD screen=Controls')"
    # shellcheck disable=SC2086
    adb shell input tap $xy
    if wait_for 'NEPAD screen=Controls' 60 "$had" > /dev/null; then
      sleep 3
      shot 6-controls
      read -r sx0 sy0 <<< "$(at 0.5 0.72)"
      read -r sx1 sy1 <<< "$(at 0.5 0.55)"
      read -r sx2 sy2 <<< "$(at 0.5 0.30)"
      had="$(count 'NESCROLL')"
      adb shell input motionevent DOWN "$sx0" "$sy0"
      sleep 1
      adb shell input motionevent MOVE "$sx1" "$sy1"
      sleep 1
      adb shell input motionevent MOVE "$sx2" "$sy2"
      sleep 3
      adb shell input motionevent UP "$sx2" "$sy2"
      if out="$(wait_for 'NESCROLL' 60 "$had")"; then
        log "dragged the controls page: ${out##*NESCROLL }"
        [[ "$(field y "$out")" != "0" ]] || fail "dragging the controls page did not scroll it"
        sleep 3
        shot 6-controls-scrolled
      else
        fail "a finger dragged across the controls page did not scroll it"
      fi
      had="$(count 'NEPAD screen=Paused')"
      adb shell input keyevent KEYCODE_BACK
      wait_for 'NEPAD screen=Paused' 60 "$had" > /dev/null || fail "Back on the controls page did not go back to the pause menu"
    else
      fail "tapping 操作与按键说明 did not open it"
    fi
  else
    fail "no NEPAD line for 操作与按键说明"
  fi
  had="$(count 'NEPAD screen=Playing')"
  adb shell input keyevent KEYCODE_BACK
  wait_for 'NEPAD screen=Playing' 60 "$had" > /dev/null || fail "Back on the pause menu did not go back to the game"
else
  fail "Back did not open the pause menu"
fi
sleep 6
before="$(lines 'NEPERF' | tail -n 1)"

# 7. Thumb on the stick: down in its middle, push up for 50 s, then right for 30 s.
if xy="$(centre Playing stick)"; then
  read -r cx cy <<< "$xy"
  push="$(awk -v s="$SCALE" 'BEGIN{printf "%d", 50*s}')"
  log "stick at $cx,$cy; push $push px"
  adb shell input motionevent DOWN "$cx" "$cy"
  adb shell input motionevent MOVE "$cx" "$((cy - push / 2))"
  adb shell input motionevent MOVE "$cx" "$((cy - push))"
  sleep 50
  shot 7-walking
  adb shell input motionevent MOVE "$((cx + push))" "$cy"
  sleep 30
  adb shell input motionevent UP "$((cx + push))" "$cy"
else
  fail "no NEPAD line for the stick"
fi
sleep 10
after="$(lines 'NEPERF' | tail -n 1)"
shot 7b-walked

# 8. Home: the game saves and pauses. Open it again as the launcher does: the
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
lines 'NEPERF|NEPAD|NESCALE|NESIZE|NESCROLL|NEAIM|NEFINGER|NEPINCH|NEMAP|NELIFE|NEBACK' | grep -v RustStdoutStderr > "$OUT/northeast-lines.txt" || true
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
