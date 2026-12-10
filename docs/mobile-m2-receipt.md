# M2 receipt: pinch, the map by finger, and a screen fitted to the phone

10 December 2026. Repository lijiabao1998/Northeast-The-Russian-Invasion-mobile, branch `claude/mobile-m2`, PR #3, from `main` at c2147fd (M1).

The owner: 「接下來Claude 直接做完 手指也能縮放地圖 在手機上 并且能縮放大小，一切根據手機 適配  做完直接上main 合并出 apk」. Read as three things:
1. fingers zoom the view (the street and the tactical map);
2. the size of the words and buttons can be changed;
3. everything is laid out for the phone it runs on.

Then merge to `main`, which publishes the APK.

## What was built

**Pinch on the street** (`crates/game/src/touch.rs`). Two fingers anywhere off the buttons zoom the view, in step with how far apart they are. It is the same zoom as 放大 and 缩小, between 0.12× and 3×.
- The first finger of a pinch lands before the second, so it has already aimed at the ground. When the second finger comes, the pinch puts back the aim from before.
- A third finger is left out until it lifts. When one finger of a pinch lifts, the other is left out too, so it does not suddenly aim.
- The log says `NEPINCH began on=street` and `NEPINCH ended on=street zoom=…`. Each finger put down is logged as `NEFINGER down id= at=x,y pad=`.

**The tactical map by finger** (`touch.rs`, `crates/game/src/map_ui.rs`):
- two fingers zoom it about the point between them, so the ground under the fingers stays under them;
- one finger drags it;
- a tap (a finger that moves less than 14 logical pixels) sends a militiaman there, as the right mouse button does on a desktop.

Zooming or dragging stops the map following the player; 居中自己 starts it again. The header says 双指缩放 · 拖动平移 · 点一下派民兵. The map has a 关闭地图 button, and 地图 and Back close it too. The stick and the buttons hide while the map is open. The log says `NEMAP zoom=… center=x,y by=map|drag` and `NEMAP order at=x,y`.

**界面大小** (`crates/game/src/fit.rs`, `menu_ui.rs`). The start and pause menus have a button that goes 自动 → 小 → 中 → 大 → 特大 → 自动. The size sets how many logical pixels tall the screen is laid out, and everything (words, buttons, the stick) scales with it:

| 界面大小 | Logical height |
| --- | --- |
| 小 | 720 (as M0 and M1 on every phone) |
| 中 | 620 |
| 大 | 540 |
| 特大 | 480 |

The layout is never narrower than 860, so the bottom row of buttons and the HUD's lines fit across a 16:9 phone.

自动 picks from the screen's height in dp (pixels ÷ density, which Android gives the game): under 352 dp 特大, up to 400 dp 大, up to 462 dp 中, and 小 above. The choice is kept in `saves/settings.txt` (`ui_size=…`) and read at the next start. Each change goes to the log as `NESIZE picked=…`, and each new layout as `NESCALE physical=… density=… size=…:… scale=… logical=…`.

What the sizes come to (the HUD's words are 15 logical pixels, a button 58):

| Screen | Density | 自动 is | Logical | Words | Button |
| --- | --- | --- | --- | --- | --- |
| 2400×1080 (20:9) | 2.625 | 中 | 1378×620 | 10.0 dp | 38 dp |
| 2400×1080, 特大 | 2.625 | | 1067×480 | 12.9 dp | 50 dp |
| 1920×1080 (16:9) | 2.75 | 大 | 960×540 | 10.9 dp | 42 dp |
| 1920×1080, 特大 | 2.75 | | 860×484 | 12.2 dp | 47 dp |
| 2048×1536 (tablet) | 2.0 | 小 | 960×720 | 16.0 dp | 62 dp |
| CI emulator 800×360 (240 dp tall, smaller than any phone) | 1.5 | 特大 | 1067×480 | 7.5 dp | 29 dp |

In M1 the 20:9 phone had 8.6 dp words and 33 dp buttons.

**The HUD laid out for a small screen** (`touch.rs`, `crates/game/src/play.rs`):
- The game's own keys (菜单, 地图, 快进, 放大, 缩小) are a row at the top right, under the temperature lines. They used to be a column down the right side, where they ran into the big buttons on a short screen. The row moves down when the temperature lines wrap, but never onto the big buttons.
- Along the bottom, the radio box sits on the body's numbers and the prompt on the radio box, however many lines each wraps to (`stack_hud`).
- The warning line ("他们在朝你开枪！快找遮挡", FPV, tank lock and so on) is a dark box in the middle of the screen on a phone. At the top it ran into the date and the temperature.
- Text messages hang under the key row; the big buttons fill the lower right.
- The 手电 button is gone from the speed bar at the top left (L 手电 is a big button), and the militia hint reads "点地面再按民兵派人".

**A Bevy quirk** (`stack_hud`). A `Val::Percent` max width on a text box wraps the words at that share divided by the scale factor a second time. On a phone the screen is scaled about 1.7 to 2.3 times, so the boxes wrapped at about half the width they were given (a top-right box set to 46 % wrapped at 21 %). The HUD's widths are now set every frame in pixels, as a share of the screen's logical width. Positions given in per cent (`left`, `top`) are not affected.

**Menus** (`menu_ui.rs`, `fit.rs`):
- **Start menu:** on a phone it is two columns, the words on the left and the buttons on the right, in the middle of the screen.
- **Pause menu:** two buttons to a row.
- **操作与按键说明:** taller than any phone screen. It no longer shrinks to fit, which brought its words down to about 6 dp; the card stops at the screen's height and its middle scrolls with a finger. A finger that moves more than 14 logical pixels scrolls, and its press is taken off every button, so lifting it clicks nothing. The log says `NESCROLL y=… room=…` when it lifts.
- **Words:** "[Esc]" is left off 继续游戏 and 返回菜单 on a phone. The tactical map is drawn over the HUD, so the warning box never covers it.

**Trying a phone on a desktop** (`crates/game/src/lib.rs`, `fit.rs`):
- `NORTHEAST_WINDOW=WxH` sets the window in touch mode;
- `NORTHEAST_DENSITY=…` the density that 自动 reads;
- `NORTHEAST_UI_SIZE=auto|small|medium|large|huge` the size, without the settings file.

With `--menu-shots`, `--combat-shots` or `--interior-shots`, they take the pictures that phone would show.

## Checks

**Unit tests** (`cargo test --release -p northeast --lib`): 7 passed:
- 自动 for 240, 360, 393, 411 and 800 dp;
- a 16:9 phone at 特大 stays 860 wide;
- the sizes go round and read back from their words;
- fingers spreading apart zoom in;
- a second finger makes a pinch and the first lifting ends it;
- M1's two tests.

**Desktop pictures** with `NORTHEAST_TOUCH=1`, at the five phone sizes in the table above (the start menu, controls, pause menu and tactical map, and the 17 street and indoor scenes at 20:9 中 and 16:9 特大). The first round showed four problems:
- the top-right text ran through the objective and under the key column;
- the radio box covered the body's numbers;
- the menus shrank to about half size at 特大;
- the HUD wrapped at half width.

The third round shows none of them. The pictures are in `out/m2-fit/` (not in the repository).

**The emulator** (`scripts/emulator-smoke.sh`, API 34, x86_64, SwiftShader, 800×360 at density 1.5, so 自动 is 特大). New in M2, after M1's steps:
- **Rotation.** `adb shell input` cannot put down two fingers, so the script writes raw multi-touch events (protocol B) to the emulator's touch screen. That screen counts across the phone held upright. One raw tap, checked against the game's `NEFINGER` line, finds which way to turn the points.
- **Street pinch.** Two fingers spread on the street: the zoom must grow to 1.5× or more. Then they pinch back in: it must fall below 0.7× of that.
- **The map.** 地图 opens it, and two fingers spread on it: the map's zoom must reach 2× or more. One finger drags it: the centre must move. A tap orders the militia (`NEMAP order`). 关闭地图 closes it.
- **Sizes.** On the pause menu, 界面大小 is tapped five times. 小, 中, 大 and 特大 must give 720, 620, 540 and 480 logical pixels tall, and 自动 comes back to 特大.
- **Controls page.** 操作与按键说明 opens and a finger drags it up: `NESCROLL` must say it moved. Back goes back to the pause menu.

Three runs on the branch:

| CI run | Commit | Result |
| --- | --- | --- |
| 48474845371 | 5169d01 | Failed at the first raw finger. `sendevent` was refused: adb's shell user may not write to `/dev/input`. The failed `adb shell` then ended the script under `set -e`, so nothing after it ran. |
| 48475911210 | 5c28655 | `adb root` first, raw helpers that cannot end the script, and each touch screen tried in turn. Pinch and map passed. 界面大小 stopped after 小: the `NEPAD` lines gave the buttons' old places under the new size, so the tap meant for 中 missed. The game catches up with a new scale a frame or two later, seconds on the emulator. After Home the pause menu was never logged: it had been "logged" with no lines while going to the background. |
| 48478699782 | addf544 | `NEPAD` waits until the UI is laid out at the window's scale, and logs a screen again until it has lines. **All green.** |

The green run:
- **The raw finger.** It was placed on `/dev/input/event2` (`virtio_input_multi_touch_1`), turned the first way tried. It landed 11 logical pixels from where it was meant.
- **The street.** Two fingers spread: zoom 2.33×. Back together: 1.00×.
- **The map.** Two fingers spread: zoom 3.49×. One finger dragged the centre 210 m. A tap ordered the militia to (-375.1, -246.9). 关闭地图 closed it.
- **界面大小.** 小 1600×720 (scale 0.5), 中 1378×620 (0.581), 大 1200×540 (0.667), 特大 1067×480 (0.75), and 自动 back to 1067×480.
- **The controls page** scrolled 201 of its 392 pixels. Back went back to the pause menu.
- **M1's steps:** 开火 held 48 → 45 rounds; walked 11.6 m with the stick; Home saved in 90 ms; coming back showed the pause menu and drew on (223 → 232 frames), in the same process.
- Frames took 1.6–1.8 s (SwiftShader on the runner's processor). No crash, not-responding or destroyed activity.

The pictures are kept with each run (`emulator-smoke` artifact), new ones `4a-street-pinched`, `5a`–`5c` (map), `6-size-small`, `6-size-huge`, `6-controls`, `6-controls-scrolled`.

## Not done, or not known

- **No real phone has run M2.** The emulator's touch screen is driven by raw events, so the code paths work. How the pinch feels, and whether 自动's pick suits the owner's phone, only a phone can say. The other sizes are a tap away.
- **自动's thresholds are a judgement**, not a measurement. On a common 411 dp phone it picks 中, which makes the words a sixth bigger than M1 and buttons 38 dp. Android's guideline for a button is 48 dp, which 特大 reaches.
- **The tactical map still shrinks to fit** if its panel is bigger than the screen. Its side is worked out from the screen, so it does not shrink at the sizes above.
- **Scrolling has no bar.** The cut-off line at the bottom of the controls page is the only sign that there is more.
- **The desktop build is unchanged.** It has no 界面大小, and its HUD keeps its old places; the phone's layout comes only with touch on.

## Files

- `crates/game/src/fit.rs` (new): 界面大小, the screen's scale, menus that fit or scroll.
- `crates/game/src/touch.rs`: pinch, the map's fingers, scrolling menus, `stack_hud`, the key row.
- `crates/game/src/map_ui.rs`: zoom about a point, drag, 关闭地图, the map's size on a phone, drawn over the HUD.
- `crates/game/src/menu_ui.rs`: 界面大小, the start menu's columns, the pause menu's rows, the controls page's scroll.
- `crates/game/src/play.rs`: the HUD's places and widths on a phone, the warning box.
- `crates/game/src/lib.rs`: `NORTHEAST_WINDOW`, the fit installed in touch mode.
- `scripts/emulator-smoke.sh`: raw multi-touch, the pinch, the map, the sizes, the scroll.
- `README.md`: the phone's controls and sizes, the new logs and settings.
