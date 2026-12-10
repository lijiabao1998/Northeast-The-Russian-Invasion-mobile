# M1 receipt: finishing the phone version

10 December 2026. Repository lijiabao1998/Northeast-The-Russian-Invasion-mobile, branch `claude/mobile-m1`, PR #2, from `main` at 72b5d40 (M0).

The owner tried the M0 APK on their phone: 「我覺得沒啥問題 甚至非常流暢 你覺得接下來我們做什麽」. The proposal was to finish the phone version before L5, in three parts, and the owner said 「先做手機版補完」:
1. don't lose a game when the phone sends the app away, and give Back a use;
2. what M0 left out: shooting and ordering the militia (the mouse's two buttons, at a point on the ground), and the keys that had no button;
3. a phone's screen, not the desktop's with buttons on top.

## What was built

**Aim, fire, militia** (`crates/game/src/touch.rs`, `play.rs`). On a desktop the mouse is the aim. On a phone:
- **A tap on the ground aims there.** A cyan ring lies on the ground at the aim. A tap within 2.5 m of a Russian soldier aims at him instead: the ring turns red and follows him until he falls. The aim stays until the next tap. Setting off with the stick takes away a ring on the ground, but not one on a soldier.
- **开火 fires at the aim while held.** It is the left mouse button. With nothing aimed at, it fires the way you face. A tap on the ground never fires: in this game being seen is dying, so a shot is always a button of its own.
- **民兵 sends a militiaman to the aim.** It is the right mouse button. With no aim, it says to tap the ground first. On the tactical map a tap does the same, since a phone has no right button.
- The throws (Y, V, O), the launcher (F), the drone (I), the radio (R) and the barricades (B) take the aim the same way. They used to take the point under the mouse, which a phone does not have.
- A new aim goes to the log as `NEAIM at=x,y lock=<soldier id>|none`.

**The drawer.** 更多 opens a drawer, left of the buttons, with the keys used now and then:
- N 换枪, U 换炮, F 发射, Y 手雷, V 火瓶, O 烟, I 放FPV, R 电台;
- 工事种类 (1 to 8 in turn; the button then shows the kind) and B 修工事;
- K 窗帘, G 民兵令, H 召集, 删手机 (Backspace) and 0 手机.

A tap on a key closes the drawer, except 工事种类, which is tapped until the right kind shows.

**The buttons.** The big buttons now come in four rows: 民兵, 更多, 开火 above the old three. Each shows its key ("E 动作", "T 顶门 添火", "J 睡觉"), so the game's own words ("按 E 化雪喝水 · 按 T 添煤或柴") point at a button. 上楼 and 下楼 show only in a building with more than one floor; their place stays empty elsewhere, so the other buttons do not move.

**Back** (`MainActivity.java`). Back, the button or the edge swipe, would have closed the game. `dispatchKeyEvent` turns it into Escape: the pause menu opens, and Back again goes on playing, as Esc does on a desktop. The release is sent 120 ms after the press, so the two land in different frames. An `OnBackPressedCallback` does the same where Android sends no key for Back (predictive back, for apps that target Android 16). Each Back goes to the log as `NEBACK`.

**Going to the background** (`save_when_hidden` in `touch.rs`). Android can end an app in the background without asking. When the game is sent there (home, another app, the screen going off), Bevy's `AppLifecycle` says so. The game then:
- writes the "auto" slot, the one the morning save uses, unless the run is over or not started;
- opens the pause menu;
- forgets the fingers that were down, since their lifting is never heard.

So a game Android ends is under 继续, and one it keeps comes back paused. The log says `NELIFE suspended saved=auto ms=…` and `NELIFE resumed`.

**The words on the screen.**
- The line of keys under the body's numbers is gone on a phone; the counts stay. So are the keys at the end of the map credits.
- The rules (`crates/sim`) name the desktop's keys. On a phone the HUD swaps the ones the phone has no button for: "按 Space 上楼 / Ctrl 下楼" becomes "按上楼 / 下楼", "Backspace 删" becomes "更多里删手机", "右键指挥民兵" becomes "民兵键派民兵", and so on (`PHONE_WORDS`).
- The 操作与按键说明 page and the tactical map's line of keys name the phone's buttons.

**Smaller things.**
- On a phone with nothing aimed at, the torch points the way you face. Before, standing still with the torch on turned you back to the way you faced when the game began, because a phone has no mouse to point it.
- Text messages sit above the taller block of buttons.
- `NEPERF` lines end with `ammo=…`, the rounds left, so the emulator check can tell that 开火 fired.

## Checks

**Unit tests** (`cargo test --release -p northeast --lib touch`): the stick's eight ways, and the phone's words. Every replacement must name no key itself, so the swap does not run twice.

**The desktop with `NORTHEAST_TOUCH=1`** (`--interior-shots`, 17 pictures, 1600×720):
- the four rows of buttons cover nothing in the HUD;
- 上楼 and 下楼 show at home (a five-storey block) and not in the street;
- frame times 13–14 ms median, as in M0.

**The emulator** (`scripts/emulator-smoke.sh`, API 34, x86_64, SwiftShader, 800×360 scaled to 1600×720). Each run, in one process from start to end:
1. switch the start menu to the 18:10 start (a rifle, rounds and militia) and tap 开始生存;
2. tap the ground (the `NEAIM` line must come), hold 开火 for 12 s, and the rounds must go down;
3. tap 更多: the drawer's buttons must appear in the `NEPAD` lines; tap it again;
4. press Back: the pause menu must appear; Back again: the game must come back;
5. hold the stick up 50 s and right 30 s: the player must move a metre or more;
6. press Home: the game must save (`NELIFE suspended saved=auto`); open it as the launcher does: the same process must resume (`NELIFE resumed`), show the pause menu and draw more frames; Back must go back to the game.

It fails on a crash, a panic, an ANR, a destroyed activity, or a change of process.

Four runs, one on each commit with code in it, all green:

| CI run | Commit | Frame while playing (median) | 开火 held 12 s | Home: save | Frames, before home → back | Walked | Memory (most) |
| --- | --- | --- | --- | --- | --- | --- | --- |
| 48461569874 | 7550a4f | 0.65–0.83 s | 48 → 42 rounds | 33 ms | 238 → 272 | 24.9 m | 750 MB |
| 48461975420 | 3f2d8a7 | 0.66–0.87 s | 48 → 42 rounds | 45 ms | 246 → 274 | 24.9 m | 774 MB |
| 48462918019 | 4f98040 | 1.19–1.44 s | 48 → 45 rounds | 200 ms | 147 → 161 | 16.2 m | 841 MB |
| 48464153184 | 1161002 | 1.78–2.22 s | 48 → 45 rounds | 63 ms | 104 → 114 | 12.0 m | 842 MB |

In every run:
- the game stayed in one process from start to end;
- there was no crash, panic, not-responding or destroyed activity;
- the tap on the ground aimed at the same spot (-229.0, -328.4);
- the drawer opened and closed;
- Back opened and closed the pause menu;
- Home saved and paused the game, and coming back showed the pause menu and drew on.

The runners differ: the last two drew at half or a third of the speed of the first two, so they fired fewer rounds and walked less in the same seconds. The pictures are kept with each run (`emulator-smoke` artifact: the start menu, firing, the drawer, Back, walking, home, coming back).

**What changed on the way: the ring.** It began white, 1.4 m across. On the emulator's pictures it looked like the white rings the militia stand on. Amber (4f98040) vanished on the night street under the orange streetlights. It is now cyan and thicker, 1.9 m across (1161002), and stands out on lamp-lit ground; red on a soldier stays.

SwiftShader draws on the CI machine's processor, so these frame times say nothing about a phone's.

## Not done, or not known

- **No real phone has run M1 yet.** The emulator shows that the code paths work. Whether the ring is easy to see, the buttons easy to hit, and coming back from the home screen smooth on a real phone, only a phone can say.
- **民兵 and the map tap are not in the emulator check.** Their order reaches the same `issue_militia_order` as the right mouse button, but nothing in the log says it was given.
- **Predictive back is not tried.** The app targets Android 14, so Back still comes as a key there and on newer phones. The callback is for the day the target moves to Android 16.
- **Back on the start menu does nothing**, as Esc does nothing there. The way out is 退出游戏.
- **One finger aims at a time.** While a finger rests on the ground, a second one there is not read.

## Files

- `crates/game/src/touch.rs`: aim, fire, militia, the drawer, the stairs buttons, the ring, `save_when_hidden`, `PHONE_WORDS`.
- `crates/game/src/play.rs`: the aim from touch, 开火 and 民兵 into the sim's input, the torch, the HUD's words.
- `crates/game/src/menu_ui.rs`: Back as Esc, the controls page for a phone.
- `crates/game/src/map_ui.rs`: a tap on the map orders the militia on a phone.
- `crates/game/src/perf.rs`, `lib.rs`: `ammo=`, the credits line.
- `android/app/src/main/java/uk/lijiabao/northeast/MainActivity.java`: Back.
- `scripts/emulator-smoke.sh`: the six steps above.
- `README.md`: the phone's controls.
