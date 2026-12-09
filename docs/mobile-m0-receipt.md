# M0 receipt: a trial APK

9 December 2026. Repository lijiabao1998/Northeast-The-Russian-Invasion-mobile, branch `claude/apk-m0`, PR #1. The owner asked whether the game could be a phone game, then said 先試做 APK, and asked for a new repository named with the game's English name and `-mobile`. This repository starts from northeastwar's `main` at 58755d2 (L4 finished), with its whole history.

The aim of M0 was to get the game itself onto a phone:
- packaged as an APK;
- with a stick and the keys it needs as buttons;
- and the frame time on screen, to see how a phone copes.

It is not a phone version of the game. The town, the rules and the HUD are the desktop's.

## What was built

**One game, two programs.** `crates/game` is now a library (`src/lib.rs`, the old `main.rs`). The desktop program is a three-line `src/main.rs`; the Android library is `crates/mobile` (`libnortheast_android.so`, loaded by GameActivity). A plain `cargo build` still builds only the desktop game (`default-members`), so Bevy is not rebuilt with the Android features turned on.

**Data on the phone.** The game reads its data, fonts and sounds with plain file reads. The APK carries:
- `data/`, without the raw OpenStreetMap download;
- `assets/`.

`scripts/stage-apk-assets.sh` stages them, and a list with a build stamp. On the first start after an install or update, `crates/mobile` copies them out of the APK into the app's own folder and points `NORTHEAST_DATA` there. Nothing in the game had to change to read them. Saves go beside them in `saves/`, as on a desktop.

**Touch** (`crates/game/src/touch.rs`). It is on whenever `cfg(target_os = "android")`, and on a desktop with `NORTHEAST_TOUCH=1` (a 1600×720 window, the mouse as one finger).
- **Stick.** The stick in the lower left walks eight ways by pressing W, A, S and D. Its push is measured from where the thumb comes down, with a dead quarter.
- **Buttons.** The buttons press the keyboard's own keys, so `play.rs` reads one set of inputs:
  - E;
  - eat, drink, bandage and warmer;
  - torch and T;
  - stairs up and down (Page Up, Page Down);
  - sleep and run;
  - menu, map and fast-forward;
  - zoom, sent as the mouse wheel.
- **Reading fingers.** Fingers are read from the raw touch messages and tested against the buttons' rectangles, as DefendTaipei-Android does.
- **Elsewhere on the screen.** A finger anywhere else moves Bevy's mouse pointer and presses it, so the menus and the game's own buttons take a tap. Bevy's own touch pointers are off. The press and the release land a frame or more apart. The game's mouse buttons are never pressed, so a tap is never a shot.
- **NEPAD lines.** Every screen's buttons go to the log as `NEPAD` lines.

**The phone's screen.** The HUD and menus were laid out for 1600×900. On a phone they are scaled so the screen is 720 logical pixels tall (`phone_scale` in `lib.rs`): 1600×720 on a 20:9 phone. Text messages sit above the buttons when touch is on. Shadows start hard on Android. A panic goes to logcat (tag `northeast`).

**Frame times** (`crates/game/src/perf.rs`). A small line at the top middle shows:
- the median frame time of the last two seconds;
- the frames a second it comes to;
- the slowest frame in twenty.

Every five seconds a line goes to the log:

```
NEPERF median_ms=… p95_ms=… fps=… frames=… rss_mb=… started=… paused=… player=x,y
```

**Android project** (`android/`). This is DefendTaipei-Android's Gradle project, renamed:
- GameActivity 4.4.0, AGP 8.4;
- minSdk 31, landscape either way up;
- the public AOSP test key (`android/test-signing/`), so every build has the same signer and a newer test APK installs over an older one;
- App ID `uk.lijiabao.northeast`, label 东北：俄罗斯入侵.

The icon is drawn by `tools/android/make_icon.py` in the game's font.

**CI** (`.github/workflows/ci.yml`):
- **sim**: as before.
- **android**: the arm64 library with `cargo ndk … --profile android` (release, stripped, dependencies with 16 codegen units), staged data, Gradle, signature check, and the APK as an artifact.
- **emulator**: an x86_64 APK from the same project, on an API 34 emulator with SwiftShader. `scripts/emulator-smoke.sh` waits for NEPERF, taps 开始生存 by finger at the place NEPAD gives, holds the stick, and fails on a crash, a panic, an ANR, or a player who did not move.
- **release**: every green `main` becomes a GitHub Release with `Northeast-arm64.apk`.

## Checked

**CI run 48285660023 on d0c7a00: green.** The sim tests, the arm64 APK and the emulator check passed; the release job is skipped off `main`.

**The emulator.** API 34, x86_64, SwiftShader, an 800×360 screen at density 240. The game ran at 1600×720 logical, half a pixel each.

| | |
|---|---|
| launch to the first frame (unpacking 20 MB and building the town included) | 9.3 s |
| the first frame | 5.1 s |
| a finger on 开始生存 to a running game | about 5 s |
| frame time while walking: median / slowest in twenty | 1.35–1.45 s / 1.9 s |
| memory held (VmRSS) | 716–722 MB playing, 839 MB at the first frame |
| stick held up 50 s, then right 30 s (about 50 frames) | walked 14.4 m |
| crashes, panics, not-responding | none |

SwiftShader draws on the CI machine's processor. The game also caps a frame's step at 0.1 s, so on the emulator it runs at about a fourteenth of real speed. These numbers show the APK installs, starts, takes touch and walks. **They say nothing about a phone's frame time: no real phone has run it yet.**

**The desktop with `NORTHEAST_TOUCH=1`.** Arc 140V, 1600×720.
- `--interior-shots` took its 17 pictures with the pad on screen.
- Frame times: median 13–17 ms.
- The pad covers nothing in the HUD except the end of the keyboard-hint line, which reaches the 睡觉 button.

**The APK.** `Northeast-arm64-debug.apk` from run 48285660023:
- 56,384,679 bytes, SHA-256 43d4c939…9efebc;
- signer a40da80a…71bf5dc (the AOSP test key);
- the arm64 build takes about 11 minutes in CI.

**What went wrong on the way (runs 1–4)**

1. The check asked whether the game was alive before Android had started it. The script now gives it 30 s.
2. A finger on 开始生存, at the right place, did nothing.
   - Bevy's own touch pointer is made on the press and removed on the release.
   - On a two-second frame both arrive in one frame, so the menu never saw a press.
   - Touch now moves and presses the mouse pointer instead, with the release a frame later (00ae868).
3. The game started while Android was still applying its theme after boot.
   - Android rebuilt the activity in the middle of a 7.6 s frame (1200×540 then) and called the game not responding.
   - The game never drew again, because Bevy cannot start over in the same process.
   - The check now waits for Android to settle and uses the smaller screen.
   - The manifest keeps the activity through more setting changes (font size and weight, colour mode, touchscreen, network country).
   - It also names a not-responding as a failure.
4. Cancelled to make way for the fix to 3.
5. Run 6 (the receipt only, no code changed) failed the same way as 3, with Android settled.
   - The game's activity was rebuilt right after the screen finished turning from the upright home screen to landscape.
   - A landscape-only game opened from an upright home screen always turns, so this can happen on a phone too.
   - The fix has two parts:
     - The launcher now opens `StartActivity`, a blank landscape screen with no game in it. It takes the turn and then opens the game.
     - If the game's activity is destroyed anyway, `MainActivity.onDestroy` ends the process instead of waiting on Bevy's thread forever.
   - The check opens the game the way the launcher does. It fails if the game's process changes or its activity is destroyed.

## What is not on the phone yet

- **Shooting and the militia.** Both are the mouse's left and right buttons at a point on the ground. There is no touch way to aim yet.
- **The tactical map.** Its clicks are not on the phone.
- **The Back gesture.** It is Android's, not Esc.
- **The line of keyboard hints** at the bottom of the HUD still shows, and its right end touches the 睡觉 button.
- **Layout and detail.** Nothing has been tuned for a phone beyond the scale.
- **A theme change.** If Android rebuilds the game's activity, the app ends its process instead of hanging. Android then starts the game again or goes back to the home screen. A new wallpaper's colours can do that, and no manifest setting covers it. Nothing is saved beyond the morning autosave.
- **A real phone's frame time and memory.** Neither has been measured yet.
