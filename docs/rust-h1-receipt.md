# H1 receipt: the home you make

10 December 2026. Repository `Northeast-The-Russian-Invasion-mobile`, branch `claude/home-crafting`.

The owner said 我還是覺得我們太往後了，缺乏玩法 ("we are too far down the line and short of things to play"). Of three directions offered (something to do every day; the home and making things; playing together), the owner chose 乙：家和製作, the home and making things.

This part makes your own flat something you work on:
- materials and tools, found in shops and flats;
- jobs at the windows, the door and the floor, done by standing at them;
- what each job does: the heat kept in and the fuel burnt, being seen at night, how long the door holds, how often a search finds what you hid;
- the noise of the work, and who hears it in the curfew;
- the 「家」 panel at the cupboard, on the desktop and the phone, and in co-op.

Water stores, stoves made from tins, and light without power come next (H2).

## Where the numbers come from

Every number is in `data/home.json`, with a `_src` naming its section of `docs/research/home.md` (or of `living.md`, `people.md` and the code it ties into) and a `_basis`:
- reported: the source gives it;
- derived: worked out from reported figures;
- play: the source gives the shape, or nothing, and the number was chosen for play.

A test fails if any number lacks a source or a basis, or still says DRAFT.

Of the 62 numbers, 3 are reported, 8 derived and 51 play. Most of the play numbers are how much a search finds, how long a job takes one person with hand tools, and what the flat starts with. None of these has a study behind it. The research did not find, anywhere:
- a time study of one person boarding a window by hand (30 minutes is board-up firms' figure, for pairs with power drivers);
- a measured figure for a quilt or blanket hung over a window;
- a Chinese source with numbers for 封窗 plastic sheeting;
- how often a search finds a hiding place under the floor.

`docs/research/home.md` was written for this part. It covers:
- windows against the cold: film, sheeting and curtains (measured cuts in heat loss), and Ukraine's advice with the heat off;
- broken windows and boarding up: board sizes, nails, what a boarded window loses;
- tape on the glass against blast;
- improvised stoves, carbon monoxide, smoke that gives you away;
- water at home, snow, making it safe;
- light without power;
- the door: bars, braces, how long a door holds;
- hiding things and people, and searches in occupied Ukraine;
- a tin-can alarm;
- noise: how far hammering and sawing carry, through walls and windows, against the night's quiet;
- tools and materials in Chinese flats and shops.

H1 uses sections 1, 2, 7, 8, 9, 10 and 11. Sections 3 to 6 are for H2.

The rules are in `crates/sim/src/home.rs`. The new state is in fields that already existed or that carry `#[serde(default)]`, so saves from before this part load (a test strips every new field from a save and reads it back).

## What changed

**Materials and tools (home.md 11).** Eight new things to carry and to keep in the cupboard. A person's are their own; the cupboard is shared, in co-op too.

| | the flat starts with | found |
|---|---|---|
| boards (about 0.75 m² of panel each) | none | hardware shops (up to 2); sawn from furniture (2 a piece) |
| nails | 50 (a jar of mixed nails and screws) | hardware shops (30 to 80); flats (up to 20) |
| plastic sheeting (one window's) | none | hardware shops (1 or 2) |
| tape | 1 roll | hardware shops (1 or 2); flats (9 in 10) |
| quilts | 1 | clothes shops (up to 2); flats (1 in 2) |
| empty tins | 3 | every ration eaten leaves one (you keep a dozen at most) |
| hammer | yes | hardware shops (1 in 2); flats (6 in 10) |
| saw | no | hardware shops (1 in 2); flats (1 in 4) |

Shelves are searched as before (E); what they hold now includes these. Each search's roll is its own hash, so it does not shift the run's other random numbers.

**Jobs (home.md 1, 2, 7 to 9).** You start a job in the 「家」 panel. What it uses is paid then: from what you carry first, then from the cupboard. Then you stand still at its place: a yellow ring on the floor marks it. The job goes on while you stand there awake. It stops when you walk away and goes on when you come back. 放下 gives back what it used. Anyone in the flat can work on it, in co-op too.

| job | war-clock minutes | uses | tools | what it does |
|---|---|---|---|---|
| sheet a window (蒙塑料布) | 20 | sheeting, tape | | the flat loses a quarter less heat through it; wind tears it |
| hang a quilt (挂棉被) | 5 | a quilt | | light does not show; a little less heat lost |
| take the quilt down | 2 | | | the quilt back |
| board a window (钉木板) | 45 | 4 boards, 30 nails | hammer | nobody sees in, light does not show; a broken window stops letting the cold in |
| fit a bar to the door (装门闩) | 20 | a board, 8 nails | hammer | T at the door drops or lifts it; a forced entry takes 2 minutes more (1 on a wooden door) |
| mend a forced door (修门) | 60 | 3 boards, 20 nails | hammer | it shuts again, keeps the heat, can be barred and wedged |
| a hiding place under the floor (地板夹层) | 90 | 6 nails | hammer, saw | a search finds what is hidden half as often |
| tins on a string behind the door (罐头铃) | 5 | 3 tins | | you hear them come in: time to hide what you carry |
| saw up a piece of furniture | 10 | a piece | saw | 2 boards |

**Heat (home.md 1c, 2).** Each window's cover scales the whole flat's loss, and the stove's fuel, by its share of the windows:
- sheeting × 0.75;
- quilt × 0.95;
- both × 0.71;
- boards over whole glass × 0.9.

A window that is gone (`living.json`'s `broken_window_mul`, +5.67 each) adds only +0.05 once boarded, or +0.1 with sheeting until the wind tears it. Every morning each sheet tears with chance 0.05, twice that over a gone window. That is the Mariupol flat in `occupation.md` 3.11 that fell to 3 °C when wind tore its film. The same rule runs when days pass at a glance (J).

**Light and sight.** A quilt or boards block sight through that window like drawn curtains. With every window quilted or boarded, the flat counts as blacked out: from the street it is as hard to see you in as in a dark room, whatever is lit inside. Drawn curtains still let a lit room show a little.

**The door (home.md 7).** A dropped bar holds 120 seconds on the steel door and 60 on a wooden one, at the 12 hp a second a patrol wears down a barricade. With you inside, a search lifts the bar from inside rather than breaking the door (you open it). Broken through, the bar is down no longer. A forced door can be mended.

**Hiding (home.md 8, 9).** Searches of every kind find what is hidden under the floor at half their chance:
- the sweep;
- the waves;
- visits;
- a search while you are held;
- an informer's report of an empty flat.

When they come to the door with you in and the bar down or the tins up, you have the moment to push what you carry into the hiding place. Without either, you do not, as before.

**Noise (home.md 10).** The radius at which the work is heard is 10 m × 10^((level − kept in − background) ÷ 20), capped at 300 m:
- level: hammering 75 dB at 10 m, sawing 65;
- kept in: 21 dB through walls and closed windows, 15 through a boarded or sheeted one, 5 through a broken window or an open door;
- background: 30 dB in the curfew, 40 by day; a steady sound (sawing) has to stand 5 dB above it.

With every window whole and shut, that gives 158 m for hammering in the curfew and 50 m by day, and 28 m for sawing at night. The weakest window counts: one boarded or sheeted window lets the hammering carry twice as far (100 m by day), and a broken one lets it all out (300 m). A patrol within that radius in the curfew comes to the door about five minutes later ("刚才谁在敲？开门！"), with suspicion +4. The stairwell hears it too, and an informer can report 半夜在家里敲敲打打 along with the curfew walks (people.json's `reports/curfew`).

**The cupboard is to hand at home.** In your own flat, eating, drinking, a bandage, medicine, a hand warmer and feeding the stove use the cupboard's when you carry none. Days passing at a glance at home count the cupboard's food, water and fuel too.

**The 「家」 panel (`crates/game/src/home_ui.rs`).** E at the cupboard opens it (on the phone, the 「E 动作」 button). It has three pages:
- 动手做: each window with its state and the jobs it can take; the door and the flat's other jobs, what each needs (what you have of it), how long it takes, and how far its noise carries now;
- 东西: what you carry and what is in the cupboard, with 存 and 取, and 拿上吃的喝的和药 and 材料和工具放进柜子;
- 藏东西: what you carry that a search looks for, what is hidden and where, 藏起来 and 拿出来, and the things worth selling (the host's).

The line at the top gives the room's warmth, the stove, the door and the windows. A job under way shows over every page, with 放下. Esc or the phone's Back closes the panel. A finger drags the pages. A lone player's world waits while it is open; a host's goes on for the others. A guest's buttons go to the host with its input.

**What it used to be.** E at your own cupboard used to do several things at once:
- take everything in it;
- then the things worth selling;
- then hide or take out the gun.

Those are now buttons in the panel. E at the basement's and the neighbours' cupboards is unchanged. T is unchanged too: a scrap still wedges a door or boards up a broken window, as on the night of the assault. At your front door, once a bar is fitted, T drops or lifts the bar instead.

**Drawn.** The flat's ground floor is built as it is now, and built again when something in it changes:
- glass only in whole windows, and boards only on the boarded ones (before, boarding one window showed boards on all of them);
- sheeting with tape at top and bottom, and a red and green quilt;
- the bar's iron brackets, and the bar across them or leaning by the door;
- planks over a mended door;
- tins on a string behind the door;
- the cut square in the floor.

Windows shattered by a blast, and a scrap board on one, now rebuild it too.

## Checks

**Tests.** `cargo test -p sim` passes 196 tests and `cargo test -p net` passes its own; CI runs both on Linux. 17 of the sim tests are new, in `home.rs`:
- the cupboard takes and gives, and a new home starts with the kit for the first jobs;
- a job goes on only while you stand still at its place, and is paid when it starts;
- putting a job down gives back what it used;
- a job says what is missing (还缺 锯子) and does not start;
- sawing furniture needs the saw and gives two boards;
- the covers cut the flat's loss as the research works out (0.75, 0.71, a gone window boarded);
- a sheeted flat stays warmer and its stove burns slower, over the same hours;
- hammering is heard as far as the research works out (158, 50 and 28 m; 300 with a broken window);
- the bar drops and lifts with T and holds two minutes on a steel door;
- with you in, a barred door is opened, not forced, and the gun goes under the floor; the floor cache halves the chance; without the bar the door is forced as before;
- a forced door can be mended;
- hammering in the curfew brings the patrol that hears it to the door, with suspicion, and the stairwell counts it;
- sheeting tears some mornings;
- shops and flats turn up materials and tools at the table's rates;
- eating leaves a tin, and at home you eat from the cupboard;
- every number in the table says where it comes from;
- a save from before this part still loads.

Four old tests pressed E at the home cupboard or counted on the stove not reaching the cupboard's fuel. They now use the panel's commands, or empty the cupboard first:
- `home_stash_and_militia_garrison_work_indoors`;
- `you_can_hide_things_behind_the_cupboard`;
- `the_stove_burns_coal_then_wood_then_the_furniture`;
- `money::what_you_bring_from_home_sells_for_a_fraction`.

The first full run also caught the T key: at home T at a window had gone to the panel's jobs and swallowed the old scrap fix. T at a window is back as it was.

**The game.** `cargo check -p northeast` has no errors or warnings, and `cargo build -p northeast --release` builds. `--interior-shots` makes two new pictures (`docs/shots/rust-h1/`):
- `18_home_made`: the flat at 16:40 on the fourth day, lit by the stove, after some work: the bar across the door, the stove, the job under way. Taken by day, or at sunset, the floors above the cutaway wash the room out.
- `19_home_panel`: the 「家」 panel open at the cupboard at 13:10, on 动手做: the job under way at 47%, each window's state and jobs, the door's jobs done in green, and what is missing in red.

**A month at home, before and after.** `DAYS_BOT_SHELTER=home DAYS_BOT_LOG=1 days_bot 4 30 market` played four seeds from home for 30 mornings, once built from main before this part (f8b1ef5) and once from this branch. The tables are `docs/shots/rust-h1/days_bot_market_before.md` and `days_bot_market_after.md`.
- **The bot does not do the jobs.** It takes what it needs from the cupboard at the start, as it always did, now with the panel's commands. So the month should come out the same, and it did, to the same deaths, searches, trips, money and neighbours. Each search's roll for the new materials is its own hash and shifted nothing else.
- **One difference, meant.** Days that pass without you (held, or at a glance with J) used to leave broken windows out of the flat's heat loss. The live rule always counted them, and now both use `home::cover`. Seed 3's flat had a window broken (the only way the two rules can differ here) and fell to −22.7 °C while the bot was held, not −21.3. The bot's body read 0.1 °C colder at one point in seed 2 and one morning in seed 3; nothing else in the logs changed.
- **Time.** 72 to 124 ms of computer time per game hour, against 99 to 158 before. Two other sessions were compiling during the runs, so the times say only that it did not get slower.

## Not done

- **Seeing the windows.** The game's camera looks at the flat from one side, and the street wall with the windows is the near one, cut down when you are inside. From there the sheeting, quilt and boards are seen from behind and in shadow: in `18_home_made` they are hard to make out. The panel's line at the top says what each window has. Drawing the coverings on the outside of the building too, for the street and for the player, is left for later.
- **Not tried by hand.** The panel was drawn in the shots and its commands run in the tests, but nobody has clicked through it in the running game on the desktop or a phone. CI's emulator checks do not open it.
- **H2.** Water stores, stoves made from tins, carbon monoxide and light without power (home.md 3 to 6).
- **Glass.** Blast tape and cuts from broken glass (home.md 3) are not in.
- **Days at a glance.** Passing the days (J) does not do jobs; a job waits until you stand at it.
- **The days bot does no jobs.** A month of play with the jobs done (sheeting, the bar, the floor cache, the hammering heard) is shown only by the tests, not by a long run.
- **Searches take tools.** Soldiers searching the flat do not take the hammer, saw or materials.
- **The wind.** Sheeting tears at a fixed chance each morning; a blizzard does not tear it faster.
