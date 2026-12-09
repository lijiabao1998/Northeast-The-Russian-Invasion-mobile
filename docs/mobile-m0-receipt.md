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

RESULTS

## What is not on the phone yet

- **Shooting and the militia.** Both are the mouse's left and right buttons at a point on the ground. There is no touch way to aim yet.
- **The tactical map.** Its clicks are not on the phone.
- **The Back gesture.** It is Android's, not Esc.
- **The line of keyboard hints** at the bottom of the HUD still shows, and its right end touches the 睡觉 button.
- **Layout and detail.** Nothing has been tuned for a phone beyond the scale.
