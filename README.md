# Northeast: The Russian Invasion

**Winter, 2031.** Russian forces cross the frozen Amur at Heihe and Suifenhe. Within days Harbin, a city of ten million that still wears its old Russian architecture, becomes the first major city under siege.

You are not a soldier. You are an ordinary person in Harbin: a delivery rider, a nurse, a student, a retired railway worker. The heating has stopped and the temperature is -30°C. The war moves on a fixed timeline whatever you do. How you survive it is up to you.

## What the game is

- **Survival in a real city.** Explore Harbin's real streets and landmarks: Central Street (中央大街), St. Sophia Cathedral, the Songhua River and its old iron railway bridge. Later chapters follow the front south to Changchun and Shenyang.
- **Winter is the enemy too.** Cold, darkness, food, fuel and water matter as much as the shelling. The frozen Songhua becomes a road, a front line and a way out.
- **Time keeps moving.** The war advances day by day through scripted events: blackouts, evacuations, checkpoints, sieges, occupation. You cannot change how the war goes, but you can change what happens to you and the people around you.
- **Ordinary people and hard choices.** Neighbours, strangers and soldiers on both sides. Who to trust, who to help, when to leave.

## Notes

- This is a work of fiction set in the near future. All characters and events are invented. Real places are used as settings.
- Native desktop game for PC and laptop, written in Rust and drawn with Bevy. The owner wanted a real desktop executable without a bundled browser, which is why the first build was in Godot. On 15 November 2026 the owner had the whole game rewritten in Rust, and the Godot project was retired on 19 November. Windows is where it is built and tested. The story still begins in the Northeast and still aims, later, at Harbin.

Status: Prototype (原型). What you can play is central Heihe from 16:00 on 17 January 2031: an ordinary evening, the crossing of the frozen Heilongjiang at 17:36, and the night that follows. The night does not end the game. The days under occupation that come after it are being built; see `docs/DESIGN.md`, "Long-term survival". Harbin is not in this build.

© 2026 李家寶. All rights reserved.

## Play

`crates/sim` holds the world and the rules with no renderer in it. `crates/game` draws it with Bevy. The design is in `docs/DESIGN.md`. Each round of work has a receipt in `docs/` (`rust-r1-receipt.md` onward), saying what changed and how it was checked.

```bash
cargo run -p northeast --release
cargo test -p sim
```

The game is built for `x86_64-pc-windows-gnullvm` with the LLD that ships with Rust 1.99.1. `.cargo/config.toml` points at the toolchain on the machine it is made on, so elsewhere you change that path or pass `--target` for your own platform. The rules (`cargo test -p sim`) build anywhere; CI runs them on Linux.

You are not a soldier. Being seen is the danger. A soldier has to see you: inside his reach for the light, inside the arc he faces, with nothing solid in between. Running is heard. Stand still when challenged and you are searched; run and they shoot. A door does not keep them out: if they cannot reach you, they come in. Under the occupation a patrol that sees you indoors, without a rifle in hand, walks on; homes are searched in the sweeps, the visits and the search waves. Drones bring mortar rounds and FPVs. The heating stops at 21:00, and the cold kills. You have one life. The Russian side's numbers are in `data/russia/forces.json` and follow how the equipment performed in Ukraine (`docs/research/ukraine-performance.md`). Each says whether its source gives it or it was chosen for play, except the vehicle figures, which do not have sources yet. The occupation that follows the night is drawn from `docs/research/occupation.md`.

The clock runs 15 times faster than play, through the night and on into the days. The date and the day are at the top left. Indoors, J lies you down to sleep: time runs fast until you are rested or something wakes you.

Money (L4). You start with ¥300 in cash and savings in the bank behind your phone (HUD: 现金). From the seventh day of the occupation a morning market stands on 文化街, east of the 邮政路 crossing, 06:30 to 11:00: one seller for each good, a money changer who turns a transfer from your phone into cash (less his cut, which grows), and a man who buys what you bring from home (带上家当 in the 「家」 panel at your cupboard). Prices run on two tracks: packaged and imported goods three to five times dearer in the first month, local potatoes and rice much less. The occupier's hub in the 工人文化宫 hands out water once a week and aid once a week, with no papers at first, then only to people with the registration slip, then only to pensioners. Searches and checkpoints can take cash; detention takes the phone, and with it the bank. From the first morning of the occupation you go out dressed for the street: the cold outdoors costs a fraction of the invasion night's. Numbers and sources: `data/money.json`, `docs/research/money.md`; the cold is `body/dressed_out` in `data/living.json`.

Neighbours (L4). Two flats a landing on the floors above yours, each dealt from the run's seed by Heilongjiang's census: some empty, families, couples, people alone, a few old people alone or in pairs, one of them the unit head who keeps the stairwell's list. Go up and press E by their door to talk, or to give a ration or coal when they are short. By day, one who has run out comes down and knocks. The old die first in the cold, within a week or two without fuel, and steadily of everything else; looking in on them halves that. One who has come to trust you warns you, sometimes, that a search is on the street or that men are asking for your door, shares food when yours runs out, and tells you who went to the commandant's office about you. One household in twenty reports: nights out in the curfew by the door, shots, help given about the building, no slip after the deadline, a flat left empty (and soldiers go through it), the men in the stairwell. A month in, the unit head is asked for the list. Searches of the building take its men at your odds; some come back, thinner, and some of those report from then on. The things on a neighbour's floor are theirs while they live. Numbers and sources: `data/people.json`, `docs/research/people.md`.

The home you make (H1). E at the cupboard in your flat opens 「家」. Start a job there and stand still where it is done (a yellow ring on the floor): sheet the windows with plastic and tape (with all of them done the flat loses a quarter less heat and the stove burns a quarter less), hang quilts or board them up (with all of them covered, light does not show), fit a bar to the door (T drops and lifts it; forcing the door takes two minutes more), mend a forced door, cut a hiding place in the floor (searches find what is in it half as often), hang tins behind the door (time to hide what you carry when they come in), saw up furniture for boards. Boards, nails, plastic sheeting, tape, quilts, a hammer and a saw turn up in hardware and clothes shops and in flats; every ration eaten leaves a tin. Hammering in the curfew carries about 150 m: a patrol in earshot comes to the door, and the stairwell hears it too. At home you eat, drink and feed the stove from the cupboard. Numbers and sources: `data/home.json`, `docs/research/home.md`; the receipt is `docs/rust-h1-receipt.md`.

A town that breaks (D1). Walls are cut into cells about a metre wide, of three kinds of brick: the 490 mm outside wall, the 240 mm wall between two flats and the 120 mm partition. A shell or a rocket that bursts near a wall leaves a crater, a hole you crawl through or one you walk through, depending on the weapon and the wall: a tank's 125 mm round makes a crawl hole in the outside wall and a breach with a second, an RPG's shaped charge pierces it with a hole a fist wide and needs five on one spot, a grenade only cracks brick. A tank firing at someone in a room hits the wall in the way unless the round comes in through a window, a door or a hole. In any room, E away from the cupboard opens 「动手」 for that room: take a door off for boards and wood (faster with a crowbar), break up a piece of furniture for the stove, knock through a wall to the flat next door (faster with a sledgehammer; two cuts make the hole big enough to walk through), board a hole up. Holes let the cold, the light and the noise out; a hole into the flat next door cools the flat like an open door. Men searching the flat see a hole knocked through by hand, and one boarded over half the time. On the desktop the bricks, splinters and glass fly and settle under real physics (avian3d; `NORTHEAST_PHYSICS=0` turns it off); the phone throws fewer and lets them fall without it. Numbers and sources: `data/walls.json`, `docs/research/destruction.md`; the receipt is `docs/rust-d1-receipt.md`.

A fire next door (D2). At 19:45 on the first evening, look for an orange ring by the entrance on the map. In a flat with a small fire, T spends one water from your pack. The countdown runs in play seconds. Once it runs out, T cannot save the flat. A hole you made through the wall can now cost you the room beyond it. Boards on either face protect that room. Smoke and flames can reach upstairs, weak floors can give way, and a missing landing cuts the stairs. Burnt flats stay gutted after you save and return. See [D2's rules and checks](docs/rust-d2-receipt.md).

Where a round goes (D3). Bullets and rockets fly, at their own speed, and stray from where you point. The ring on the ground is as wide as that: it closes when you stand still and gets smallest when the gun rests on a window sill or on cover, and opens when you walk or hold the trigger. From a room, shots leave only by a window, a door or a hole. Where a wall, the sill or the floor is in the way the ring turns grey, a cross marks the spot and a line of text says what stops it. A soldier outside sees and hits you through the same gaps and no others. A vehicle is armoured by place. Point at the part you want: the label above it gives its name, its distance, what is broken, and whether the rocket in your hands would go through there. A T-72B3 takes about seven RPG-7 rockets in the front, four in the side, two in the running gear and two from above. A hit can stop it, jam its turret, knock out its gun, start a fire or kill some of the crew. A crew that cannot move or shoot often leaves. A wreck shows how it ended: the turret thrown off when the ammunition went, burnt black, or standing whole when the crew ran. A rocket needs clear space behind you as well: in a small room the back blast hurts you. Numbers and sources: `data/ballistics.json`, `data/armour.json`, `docs/research/armour-ballistics.md`; the receipt is `docs/rust-d3-receipt.md`.

The models (G1). The vehicles, the people, what they carry, the cars at the kerb and everything you can put in the street are models, each made by a function in `tools/models/` that Blender 5.2 runs in the background. Nothing is shaped by hand, bought or downloaded. A model comes out as a shape (`.nem`), a picture of its colours and a mask that says where snow would lie and what is worn; the game mixes them into the snowed-on vehicle, the summer one and the burnt-out one. To change a model, edit its function and build it again:

```bash
blender -b --factory-startup --python tools/models/build.py -- --only t72b3 --look out/look
```

`--look` also draws it from the game's height; `--draft` is quick and small. The files in `assets/models/` are what the game reads and what goes into the APK, so commit them. `tools/models/puffs.py` makes the smoke, the fire and the bursts (Python with numpy and Pillow). Sizes against the published ones and what it costs: `docs/rust-g1-receipt.md`.

The town (G2). Walls with windows set into them, shops, roofs, streets, yards, the river and the landmarks. All of it is still drawn by code from the map, in `crates/sim/src/facade*` and `crates/sim/src/scene*`: the code says where a sill, a pipe or a kerb stone goes, and a hash of the place says how one house differs from the next. What a thing is made of is one line before it is drawn (`soup.pen(Surface::Brick, snow, wear)`). The shader, `assets/shaders/town.wesl`, lays the picture of that surface on it in metres, and dirt, rain, snow and frost over that. The pictures are worked out from noise (Python with numpy and Pillow); the landmarks are models (`tools/models/landmarks.py`):

```bash
python -I tools/surfaces/make.py brick asphalt
```

Commit `assets/surfaces/` too, for the same reason. `NORTHEAST_SURFACES=one` looks each picture up once, as the phone does, and `off` leaves them out. `NORTHEAST_SHOT_AT=x,y,zoom,hour;…` makes `--shots` take pictures of any place at any hour of the year (hours since the midnight before the first day) and `--bench` time them. `snow`, `rain` or `mist` after the hour sets the weather at that place (`-262,-322,1,9,mist`), and `NORTHEAST_SHOT_RAIN=1` puts all of them under rain cloud. What is new, what it costs and what is not done: `docs/rust-g2-receipt.md`.

### Controls

| Action | Keys |
| --- | --- |
| Walk / run | WASD or arrows / Shift |
| Zoom | Mouse wheel |
| Speed of time (1× to 16×) | Tab, + and −, [ and ] |
| Doors, cupboards, people; buy, sell and change money at the market; 「家」 at your own cupboard | E |
| Sleep, and get up | J (indoors) |
| Up and down stairs | Space / Ctrl at a stairwell |
| Bandage / eat / drink / hand warmer | Q / Z / X / C |
| Torch / curtains | L / K |
| Wipe the phone / leave it at home or take it | Backspace / 0 (at home) |
| Put out a small fire, wedge a door, board a broken window, feed the stove or use the bar at home | T |
| Rally the neighbours (after the alert) | H |
| Fire / switch weapon | Left mouse / N |
| Heavy weapon: switch / fire | U / F |
| Grenade / smoke / FPV / Molotov | Y / O / I / V |
| Call artillery by radio | R |
| Barricades | 1 to 8, B to build |
| Militia: follow or post / send | G / right mouse |
| Tactical map | M |
| Pause | P or Space |
| Menu, and the full list of keys | Esc |
| Start again after dying | Enter |

### For working on it

```bash
cargo run -p northeast --release -- --hour 18.5
cargo run -p northeast --release -- --shots out/shots
cargo run -p northeast --release -- --bench out/bench
cargo run -p northeast --release -- --interior-shots out/interior
cargo run --release -p sim --bin days_bot -- 3 4
cargo run --release -p sim --bin days_bot -- 4 30 market
cargo run --release -p sim --bin places_report
```

- `--hour` starts at a given hour.
- `--shots` saves a set of views of the town from a hidden window, and writes the frame time at each to `frame_times.txt`.
- `--bench` times the drawing at some of those views with one setting changed at a time, by frame, main thread, render thread and GPU pass, and writes `bench.txt`.
- `--combat-shots`, `--menu-shots` and `--interior-shots` take staged pictures of the fighting, the menus and the rooms. `--interior-shots` also takes the town in April, May, July (sun and rain), October and November, a checkpoint, the morning market, and a neighbour upstairs who has run out of food.
- `days_bot` plays the safest plan for the night on into the days with several seeds, and reports how each run ends, and what happened in the stairwell. A third argument picks what it does under the occupation: `hide` (the default) hides the gun and the radio and wipes the phone, `keep` keeps them on it, `register` hides, wipes and goes to register at the commandant's office, `market` registers too and walks out to the morning market and the hub when food, coal or medicine run short (really walked, street by street, in real time; `crates/sim/src/route.rs` finds the way, out of the checkpoints' sight where another street will do). `DAYS_BOT_LOG=1` prints each search, checkpoint, filtration, detention and change in suspicion as it happens, and what happened on each trip; `DAYS_BOT_LOG=2` also prints every message on each walk, with the patrols near. `DAYS_BOT_SHELTER=basement` or `home` runs one shelter only. `DAYS_BOT_HELP=1` has it go up and give a ration or coal to a neighbour who has come to ask, while it keeps a little for itself.
- `places_report` lists every building you can go into and every checkpoint, with where its door is (`out/places.md` is one such list).

Time the release build: the dev build keeps Bevy's and wgpu's debug checks on. The settings that trade looks for speed are environment variables, listed in `crates/game/src/graphics.rs`; what each costs is in `docs/rust-r3-receipt.md`. The colours of the city are in `data/heihe/look.json`, each with the photograph it was read from; the colours without snow (grass, leaves, open water, roofs) came from summer and autumn photographs (`docs/research/seasons-look.md`). `cargo run -p sim --release --bin scene_report -- <day>` counts what is drawn on a given day of the year.

The buildings are OpenStreetMap's, filled in from CMAB (see `CREDITS.md`). To cut the CMAB layer again:
1. Download `heilongjiang.zip` from figshare 27992417 into `data/raw/cmab-v7/`.
2. Extract `processed_1809_20230514_all.*` into `data/raw/cmab-v7/heihe/`.
3. Run `python -I tools/cmab/slice_heihe.py data/raw/cmab-v7/heihe/processed_1809_20230514_all.shp data/heihe/cmab.json` with a Python that has `pyshp`.

## On a phone (Android)

This repository is the phone build: lijiabao1998/northeastwar's `main` (58755d2, L4 finished) with an Android package added. The game is the same code; `crates/game` is a library that the desktop program (`src/main.rs`) and the Android library (`crates/mobile`) both start.

Install: every green `main` here is published as a GitHub Release. The newest APK is always at `releases/latest/download/Northeast-arm64.apk`. It needs Android 12 or newer, an arm64 phone and Vulkan. It is signed with the public AOSP test key (`android/test-signing/README.md`), so it is a test build, not a store release, and the phone has to allow installing from unknown sources. A newer test APK installs over an older one and keeps the saves.

On the phone the town is the desktop's town at the desktop's detail, except that shadows start hard (`NORTHEAST_SHADOWS=soft` is the desktop's). The words and buttons are sized for the phone in your hand: the start and pause menus have 界面大小 (自动, 小, 中, 大, 特大), which lays the screen out 720, 620, 540 or 480 logical pixels tall (and never narrower than 860). 自动 picks from the screen's real height in dp: under 352 dp 特大, up to 400 dp 大 (most phones, 360 to 393 dp), up to 462 dp 中, a tablet 小. The choice is kept in `saves/settings.txt`. On a phone the start menu has its words on the left and its buttons on the right, the pause menu two buttons to a row, and the 操作与按键说明 page scrolls with a finger when it is taller than the screen; the tactical map shrinks to fit, and the HUD's boxes move out of each other's way when their words wrap to more lines.

| On the phone | Does |
| --- | --- |
| Stick, lower left | Walks, eight ways (W A S D) |
| 跑 | Runs while held (Shift); running is heard |
| A tap on the ground | Aims there: a cyan ring on the ground, or a red one on a Russian soldier if the tap lands within 2.5 m of one, and then the ring follows him. The aim stays until the next tap; setting off with the stick takes away a ring on the ground (not one on a soldier) |
| 开火 | Fires at the aim while held (the left mouse button); with nothing aimed at, the way you face. A tap on the ground never fires |
| 民兵 | Sends a militiaman to the aim (the right mouse button) |
| E 动作 | E: doors, searching, talking, picking up |
| Q 绷带, Z 吃, X 喝, C 暖贴 | Q, Z, X, C |
| L 手电, T 顶门 添火 or T 扑火 during a small fire | L, T |
| 上楼, 下楼 | Page Up, Page Down; shown only in a building with more than one floor |
| J 睡觉 | J: sleep, or pass days |
| 更多 | Opens a drawer: N 换枪, U 换炮, F 发射, Y 手雷, V 火瓶, O 烟, I 放FPV, R 电台 (these go to the aim), 工事种类 (1 to 8 in turn) and B 修工事 (at the aim), K 窗帘, G 民兵令, H 召集, 删手机 (Backspace), 0 手机 |
| 菜单, 地图, 快进 (a row at the top right) | Esc, M, Tab |
| 放大, 缩小 (the same row) | Zoom, like the mouse wheel |
| Two fingers spread or pinched, off the buttons | Zoom the street in or out, in step with the fingers. A pinch never aims: if the first finger set an aim, the pinch puts back the one before |
| On the tactical map | Two fingers zoom about the point between them, one finger drags the map, a tap sends a militiaman there; 关闭地图 closes it (so do 地图 and Back) |
| Back (button or edge swipe) | Esc: opens and closes the pause menu |

Each button shows its key, so the game's own words ("按 E", "按 T") point at it; the line of keys under the body's numbers is left out on the phone. The menus and the pause and speed buttons at the top left take a tap. When the app goes to the background (home, another app, the screen going off), the game saves to the "auto" slot and opens the pause menu, so a game Android ends in the background is under 继续, and one it keeps comes back paused. Bevy runs once per process, so if Android rebuilds the game's activity (a theme change, such as a new wallpaper's colours), the app ends its process rather than hang, and the game starts again from the start menu (继续 has the last save). The launcher opens a blank landscape screen first (`StartActivity`), so the game is never made in the middle of the turn from an upright home screen.

Frame times: the middle of the top of the screen shows the median frame time of the last two seconds, the frames a second it comes to, and the slowest frame in twenty. Every five seconds a line goes to the log, which a computer can read over USB with `adb logcat | grep NEPERF`:

```
NEPERF median_ms=… p95_ms=… fps=… frames=… rss_mb=… started=… paused=… player=x,y ammo=…
```

`NEPAD` lines give where each screen's buttons are, `NESCALE` the screen, its density, the 界面大小 and the logical size it comes to, `NESIZE` each new 界面大小, `NEAIM` each new aim, `NEFINGER` each finger put down, `NEPINCH` each pinch on the street, `NEMAP` each zoom, drag and order on the tactical map, `NESCROLL` where a menu came to after a finger dragged it, `NELIFE` the saves on going to the background, and `NEBACK` each Back. To try the phone's layout on a desktop, with the mouse as one finger:

```bash
NORTHEAST_TOUCH=1 cargo run -p northeast --release
```

`NORTHEAST_WINDOW=1200x540` sets the window (in the desktop's own pixels, so on a 200 % display that is 2400×1080, a 20:9 phone), `NORTHEAST_DENSITY=2.625` the phone's density (pixels per dp ÷ 160) that 自动 reads, and `NORTHEAST_UI_SIZE=auto|small|medium|large|huge` the 界面大小 without the settings file. With `--menu-shots`, `--combat-shots` or `--interior-shots` they take the pictures a phone of that size would show.

Building the APK (what CI does, `.github/workflows/ci.yml`): Rust 1.99.1 with the `aarch64-linux-android` target, `cargo-ndk`, the Android NDK and SDK, and JDK 17.

```bash
cargo ndk -t arm64-v8a -P 31 build --profile android -p northeast_android
mkdir -p android/app/src/main/jniLibs/arm64-v8a
cp target/aarch64-linux-android/android/libnortheast_android.so android/app/src/main/jniLibs/arm64-v8a/
bash scripts/stage-apk-assets.sh        # data, fonts and sounds into target/apk-assets
bash scripts/gradle-assemble.sh assembleDebug
```

The APK carries `data/` (without the raw OpenStreetMap download) and `assets/`. On the first start after an install or an update, `crates/mobile` copies them into the app's own folder and points `NORTHEAST_DATA` there, so the game reads its files as it does on a desktop; saves go beside them in `saves/`. CI also starts an x86_64 APK on an emulator (`scripts/emulator-smoke.sh`): it picks the armed 18:10 start and taps 开始生存, taps the ground and holds 开火 until the rounds go down, opens 更多, spreads and pinches two fingers on the street (sent as raw multi-touch events), opens the map and zooms it with two fingers, drags it with one, sends a militiaman with a tap and closes it, pauses, steps 界面大小 round all five sizes, opens 操作与按键说明 and drags it up (it is taller than the emulator's screen), and goes on with Back, walks with the stick, goes to the home screen and back (the game must save, come back paused in the same process and draw again), and checks for a crash and for the NEPERF lines. The emulator draws on the CPU, so its frame times say nothing about a phone's.

## Co-op on a local network (联机)

Up to four players, on phones and computers together, on the same Wi-Fi or the same phone hotspot (the phone sharing its hotspot can play too). On the start menu, 联机 (同一 Wi-Fi · 手机热点) opens a page with this device's address, 建立房间 (host with the start picked on the start menu; 用上次的存档建立房间 when there is a save), the rooms found near, and 输入房主的地址加入 with a keypad (a computer can type). Rooms are found two ways at once: each host says so on every local network once a second (UDP 47432), and the page asks every address of each /24 it is on (TCP 47431), which gets through where a hotspot drops broadcasts or a firewall stops them coming in. The game is TCP 47431; Windows asks about its firewall the first time a room is opened.

The world runs on the host's device; the others send what they press and draw the world the host sends back, twenty times a second (about 8 to 9 KB a frame, 150 to 190 KB/s for each guest). Each player has their own body, inventory, torch and floor; the stash at home is shared. Squads go after the nearest player, blasts hurt whoever they reach; a fallen guest drops what they carried and gets up beside the host after 30 seconds, and the game ends when the host falls. Everyone has to press J to sleep. The host sets the clock; nobody can pause, and the host's pause menu does not stop the world. A guest saves nothing on their device. The rules are in `crates/sim/src/survival.rs` (`Mate`, `Seat`, `add_mate`, `view_as`), the network in `crates/net`, the screens in `crates/game/src/coop.rs`; the receipt is `docs/mobile-m3-receipt.md`.

Builds from one commit play together (CI stamps `NORTHEAST_BUILD`); a build made here is `dev` and plays with any. Every green `main` release also has `Northeast-windows-x64.zip`. `net_bot` is a player with no screen, for trying a room from a terminal:

```bash
cargo run --release -p net --bin net_bot -- host          # open a room, wait for someone to walk in it
cargo run --release -p net --bin net_bot -- join 192.168.1.23
cargo run --release -p net --bin net_bot -- find          # list the rooms near
cargo run --release -p net --example frame_size          # how big a frame is
```

CI plays the emulator against `net_bot` on the runner (`scripts/emulator-coop.sh`): the phone finds net_bot's room by itself and joins and walks; joins again by typing 10.0.2.2; then hosts, and net_bot joins through `adb forward` and walks in the phone's world.

## Map data

Streets, footprints, the river bank and the place names come from OpenStreetMap through the Overpass API. The importer is `tools/osm_import/import_osm.py`. It writes `data/heihe/city.json`, which the game builds the town from. It was written for the Godot build and also makes a glTF mesh for it, which the Rust build does not use; it has not been run since the Godot project was retired. The same tool is how later cities (Harbin, Changchun, Shenyang) should come in: add a region file, fetch, build.

```bash
python3 tools/osm_import/import_osm.py fetch
python3 tools/osm_import/import_osm.py build
```

The committed extract is enough to build without calling Overpass again. Map data in `data/heihe/` is © OpenStreetMap contributors, ODbL. The game code is not. See `LICENSE`, `data/heihe/ODBL.txt` and `CREDITS.md`.

The in-game corner credit is part of that attribution. Please leave it in.
