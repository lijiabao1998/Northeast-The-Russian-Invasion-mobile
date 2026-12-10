#!/usr/bin/env bash
# 联机 between the game on an Android emulator and net_bot on the machine running
# it (the CI runner), after scripts/emulator-smoke.sh has left the game playing:
#
#   1. the phone joins a room: net_bot hosts on the runner, which the emulator
#      reaches at 10.0.2.2. On the 联机 page the room turns up by itself (the
#      phone asks every address on its network); tap it, walk with the stick,
#      and net_bot sees the phone's player walk. net_bot then closes the room and
#      the phone is back on the 联机 page, told why.
#   2. the same by typing the address: a new net_bot room, 输入房主的地址加入,
#      10.0.2.2 on the keypad, 连接这个地址; then Back and 返回开始菜单 leave it.
#   3. the phone hosts: 建立房间, and net_bot joins it through `adb forward` and
#      walks in the phone's world.
#
#   NEBOT=target/x86_64-unknown-linux-gnu/release/net_bot scripts/emulator-coop.sh
#
# Pictures, the game's NE… lines and net_bot's output go to $SMOKE_OUT/coop.
set -uo pipefail

PKG="uk.lijiabao.northeast"
OUT="${SMOKE_OUT:-emulator-smoke}/coop"
NEBOT="${NEBOT:-target/x86_64-unknown-linux-gnu/release/net_bot}"
mkdir -p "$OUT"

log() { printf '%s %s\n' "$(date -u +%H:%M:%S)" "$*"; }
alive() { [[ -n "$(adb shell pidof -s "$PKG" 2>/dev/null | tr -d '\r')" ]]; }
lines() { adb logcat -d 2>/dev/null | tr -d '\r' | grep -E "$1" || true; }
count() { lines "$1" | wc -l | tr -d ' '; }
shot() { adb exec-out screencap -p > "$OUT/$1.png" 2>/dev/null || true; }
wait_for() {
  local pattern="$1" secs="$2" had="${3:-0}" waited=0
  while (( waited < secs )); do
    if (( $(count "$pattern") > had )); then
      lines "$pattern" | tail -n 1
      return 0
    fi
    if ! alive; then
      log "the game is not running (waiting for: $pattern)" >&2
      return 1
    fi
    sleep 3
    waited=$((waited + 3))
  done
  log "gave up after ${secs}s waiting for: $pattern" >&2
  return 1
}
SCALE=0.5
rescale() {
  local l
  l="$(lines 'NESCALE' | tail -n 1)"
  if [[ "$l" =~ scale=([0-9.]+) ]]; then SCALE="${BASH_REMATCH[1]}"; fi
}
centre() {
  local line rect
  line="$(lines "NEPAD screen=$1 .*label=\"$2\"" | tail -n 1)"
  [[ -n "$line" ]] || return 1
  rect="$(sed -n 's/.*rect=\([-0-9,]*\).*/\1/p' <<< "$line")"
  awk -F, -v s="$SCALE" '{printf "%d %d\n", ($1+$3)/2*s, ($2+$4)/2*s}' <<< "$rect"
}
# Tap the button labelled $2 on screen $1 (waiting up to $3 s for its NEPAD line).
tap() {
  local xy
  if ! wait_for "NEPAD screen=$1 .*label=\"$2\"" "${3:-90}" > /dev/null; then
    return 1
  fi
  xy="$(centre "$1" "$2")" || return 1
  log "tap $2 at $xy"
  adb shell input tap $xy
}

FAIL=0
fail() { log "FAIL: $*"; FAIL=1; }

[[ -x "$NEBOT" ]] || { log "no net_bot at $NEBOT"; exit 1; }
alive || { log "the game is not running"; exit 1; }
rescale

# From the game to the start menu, then the 联机 page.
to_lobby() {
  local had
  had="$(count 'NEPAD screen=Paused')"
  adb shell input keyevent KEYCODE_BACK
  wait_for 'NEPAD screen=Paused' 90 "$had" > /dev/null || { fail "Back did not open the pause menu"; return 1; }
  had="$(count 'NEPAD screen=Start')"
  tap Paused '返回开始菜单' || { fail "no 返回开始菜单"; return 1; }
  wait_for 'NEPAD screen=Start' 90 "$had" > /dev/null || { fail "返回开始菜单 did not go to the start menu"; return 1; }
  had="$(count 'NEPAD screen=Lobby')"
  tap Start '联机[^"]*' || { fail "no 联机 button on the start menu"; return 1; }
  wait_for 'NEPAD screen=Lobby' 90 "$had" > /dev/null || { fail "联机 did not open the 联机 page"; return 1; }
}

# Walk with the stick for $1 seconds.
walk() {
  local xy cx cy push
  if ! xy="$(centre Playing stick)"; then
    fail "no NEPAD line for the stick"
    return 1
  fi
  read -r cx cy <<< "$xy"
  push="$(awk -v s="$SCALE" 'BEGIN{printf "%d", 50*s}')"
  adb shell input motionevent DOWN "$cx" "$cy"
  adb shell input motionevent MOVE "$cx" "$((cy - push / 2))"
  adb shell input motionevent MOVE "$cx" "$((cy - push))"
  sleep "$1"
  adb shell input motionevent UP "$cx" "$((cy - push))"
}

# 1. Found by itself.
log "1. the phone joins net_bot's room, found on the 联机 page"
NORTHEAST_NAME=机器人房主 "$NEBOT" host 900 > "$OUT/bot-host-1.txt" 2>&1 &
BOT=$!
sleep 2
grep -q 'NEBOT hosting' "$OUT/bot-host-1.txt" || fail "net_bot did not open a room: $(cat "$OUT/bot-host-1.txt")"
if to_lobby; then
  shot 1a-lobby
  had="$(count 'NECOOP joined')"
  if tap Lobby '加入「机器人房主」[^"]*' 240; then
    if wait_for 'NECOOP joined' 180 "$had" > /dev/null; then
      wait_for 'NEPAD screen=Playing .*label="stick"' 120 > /dev/null
      sleep 8
      shot 1b-joined
      walk 40
      for _ in $(seq 40); do grep -q 'NEBOT walked' "$OUT/bot-host-1.txt" && break; sleep 3; done
      grep -q 'NEBOT walked' "$OUT/bot-host-1.txt" || fail "the phone's player did not walk in net_bot's world"
      shot 1c-walked
      # net_bot closes the room after the walk: the phone goes back to the 联机 page.
      wait_for 'NECOOP ended' 120 > /dev/null || fail "the phone was not told the room closed"
      wait_for 'NEPAD screen=Lobby' 120 > /dev/null || fail "the phone did not go back to the 联机 page"
      sleep 5
      shot 1d-room-closed
    else
      fail "tapping the room did not join it"
    fi
  else
    fail "net_bot's room never turned up on the 联机 page"
    lines 'NEPAD screen=Lobby' | tail -n 12
  fi
fi
wait "$BOT" 2> /dev/null
log "net_bot (host 1): $(grep -E 'NEBOT (joined|walked|left|done|timeout)' "$OUT/bot-host-1.txt" | tr '\n' ' ')"

# 2. By typing the address.
log "2. the phone joins by typing 10.0.2.2"
NORTHEAST_NAME=机器人房主 NEBOT_STAY=1 "$NEBOT" host 900 > "$OUT/bot-host-2.txt" 2>&1 &
BOT=$!
sleep 2
if lines 'NEPAD screen=Lobby' > /dev/null && alive; then
  had_lobby="$(count 'NEPAD screen=Lobby')"
  if tap Lobby '输入房主的地址加入'; then
    wait_for 'NEPAD screen=Lobby .*label="删"' 90 > /dev/null || fail "the keypad did not show"
    for k in 1 0 '\.' 0 '\.' 2 '\.' 2; do
      tap Lobby "$k" 30 || fail "no key $k"
      sleep 2
    done
    shot 2a-typed
    had="$(count 'NECOOP joined')"
    tap Lobby '连接这个地址' || fail "no 连接这个地址"
    if wait_for 'NECOOP joined' 180 "$had" > /dev/null; then
      for _ in $(seq 40); do grep -q 'NEBOT joined' "$OUT/bot-host-2.txt" && break; sleep 3; done
      grep -q 'NEBOT joined' "$OUT/bot-host-2.txt" || fail "net_bot did not see the phone join"
      wait_for 'NEPAD screen=Playing .*label="stick"' 120 > /dev/null
      sleep 8
      shot 2b-joined
      # Leave: Back, 返回开始菜单.
      had="$(count 'NEPAD screen=Paused')"
      adb shell input keyevent KEYCODE_BACK
      if wait_for 'NEPAD screen=Paused' 90 "$had" > /dev/null; then
        tap Paused '返回开始菜单' || fail "no 返回开始菜单"
        for _ in $(seq 40); do grep -q 'NEBOT left' "$OUT/bot-host-2.txt" && break; sleep 3; done
        grep -q 'NEBOT left' "$OUT/bot-host-2.txt" || fail "net_bot did not see the phone leave"
      else
        fail "Back did not open the pause menu as a guest"
      fi
    else
      fail "joining 10.0.2.2 did not work"
    fi
  else
    fail "no 输入房主的地址加入"
  fi
else
  fail "not on the 联机 page for step 2"
fi
kill "$BOT" 2> /dev/null
wait "$BOT" 2> /dev/null
log "net_bot (host 2): $(grep -E 'NEBOT (joined|walked|left|done|timeout)' "$OUT/bot-host-2.txt" | tr '\n' ' ')"

# 3. The phone hosts.
log "3. the phone hosts, net_bot joins through adb forward"
had="$(count 'NEPAD screen=Start')"
wait_for 'NEPAD screen=Start' 90 > /dev/null || true
had="$(count 'NEPAD screen=Lobby')"
if tap Start '联机[^"]*' && wait_for 'NEPAD screen=Lobby' 90 "$had" > /dev/null; then
  had="$(count 'NECOOP hosting')"
  if tap Lobby '建立房间（我当房主）' && wait_for 'NECOOP hosting' 120 "$had" > /dev/null; then
    adb forward tcp:47431 tcp:47431
    wait_for 'NEPAD screen=Playing .*label="stick"' 120 > /dev/null
    sleep 5
    NORTHEAST_NAME=机器人 NEBOT_STAY=1 "$NEBOT" join 127.0.0.1:47431 600 > "$OUT/bot-guest.txt" 2>&1 &
    BOT=$!
    for _ in $(seq 200); do grep -qE 'NEBOT (walked|ended|join failed|timeout)' "$OUT/bot-guest.txt" && break; sleep 3; done
    grep -q 'NEBOT walked' "$OUT/bot-guest.txt" || fail "net_bot did not walk in the phone's world: $(tail -n 3 "$OUT/bot-guest.txt")"
    wait_for 'NECOOP 机器人 加入了房间' 60 > /dev/null || fail "the phone did not say 机器人 joined"
    shot 3a-hosting-with-bot
    kill "$BOT" 2> /dev/null
    wait "$BOT" 2> /dev/null
    wait_for 'NECOOP 机器人 离开了房间' 120 > /dev/null || fail "the phone did not see 机器人 leave"
    adb forward --remove tcp:47431 || true
  else
    fail "建立房间 did not open a room"
  fi
else
  fail "could not get to the 联机 page for step 3"
fi
log "net_bot (guest): $(grep -E 'NEBOT (joined|walked|ended|timeout|join failed)' "$OUT/bot-guest.txt" | tr '\n' ' ')"

lines 'NECOOP|NEPAD screen=Lobby' | grep -v RustStdoutStderr > "$OUT/northeast-coop-lines.txt" || true
adb logcat -d > "$OUT/logcat.txt" || true
if grep -E 'FATAL EXCEPTION|Fatal signal|panicked at' "$OUT/logcat.txt" > "$OUT/crashes.txt"; then
  fail "a crash or a panic in the log:"
  head -20 "$OUT/crashes.txt"
fi
alive || fail "the game is not running at the end"
if (( FAIL )); then
  log "co-op check FAILED"
  exit 1
fi
log "co-op check passed"
