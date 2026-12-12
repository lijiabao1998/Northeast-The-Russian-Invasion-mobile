# D1 receipt: walls that break

11 December 2026. Repository `Northeast-The-Russian-Invasion-mobile`, branch `claude/destructible-city` (from main e0847b4).

The owner asked where the game goes next and described the aim: a This War of Mine kind of survival lived day by day on a big map, doors and walls that come apart, truer tanks, finer guns and ballistics, and explosions that leave damage behind. They said the desktop should carry the heavy physics on its own (「我覺得 桌機另開高物理」), and chose to start with the town that breaks (「先做打得壞的城」).

This part makes the walls something that breaks and something you work on:
- walls in cells about a metre wide, of three kinds of brick, each knowing what lies past it;
- holes from blasts, by weapon and by wall, and shells that burst on the first wall in their way;
- 「动手」 in any room: take a door off, break up furniture, knock through a wall, board a hole up;
- what holes do: heat, light, noise, a way through for you and for others, and what searches make of them;
- the holes drawn inside and on the outside of the building;
- on the desktop, bricks, splinters and glass that fly under real physics (avian3d); the phone throws fewer, without it.

D2 is fire that spreads and a town that wears down; D3 is tanks' hit zones and armour, and the guns' ballistics.

## Where the numbers come from

Every number is in `data/walls.json`, with a `_src` naming its section of `docs/research/destruction.md` (or of `home.md`, `living.md` and the code it ties into) and a `_basis`: reported (the source gives it), derived (worked out from reported figures) or play (chosen for play). A test fails if any number lacks a source or a basis, or still says PROVISIONAL.

Of the 56 numbers, 2 are reported, 32 derived and 22 play.

`docs/research/destruction.md` was written for this part, and `docs/research/blast-and-fire.md` checked its blast and fire figures. One correction changed D1: destruction.md's 82 mm row is for a US bomb with 0.9 kg of TNT, the Russian one carries 0.4 kg, so its effect on brick sits between the OG-7V and that row. The others (lung and eardrum thresholds, how long a flat burns) are for D2. destruction.md covers:
- the old brick-concrete block (砖混): walls, slabs, doors, windows, floors;
- bullets against walls, doors and cover (the US Army's tables, Soviet manuals);
- breaching walls by weapon, by hand and in real battles from Stalingrad to Ukraine;
- blast on buildings and people, and a blast inside a room against one outside the wall;
- doors, furniture and floors as boards and fuel;
- fire in a brick block, and the damage states of apartment blocks (for D2).

What it did not find:
- anything specific to Heihe;
- tests of 5.45, 5.8 or 12.7×108 against brick;
- a measured time for a mousehole with a sledgehammer, or for breaking up a wardrobe or chopping up a door;
- failure pressures for interior doors and brick partitions;
- a TNT figure for TOS-1A or TBG-7V.

The rules are in `crates/sim/src/walls.rs`. The jobs are in `crates/sim/src/home.rs`, next to H1's. The new state carries `#[serde(default)]`, so saves from before this part load (a test strips every new field from a save, drops the two new flats and reads it back).

## What changed

**Walls in cells.** Each room's walls are cut into cells about a metre wide:
- the front, the back, the two sides, and the wall between the two halves of a flat;
- each cell has a material: the 490 mm outside wall, the 240 mm wall between flats, the 120 mm partition;
- each cell knows what lies past it: solid building, the street, another room, or the same flat.

That is worked out once from the town's layout and not saved. Of 714 rooms' cells, 17,973 back onto solid building, 9,215 onto the street, 1,336 onto another room and 5,181 onto the same flat; 139 rooms share a wall with another room. Your flat now has a flat on each side (the two rooms added at the end of the town's list, so every other room keeps its number and the run's sweeps, loot and people come out as before).

**Holes.** A hole in a cell is a crater, a crawl hole (0.9 × 0.75 m) or a walk hole (0.9 × 1.9 m). Damage adds up on the cell until it crosses the wall's threshold:

| wall | crawl hole at | walk hole at |
|---|---|---|
| 490 mm outside wall | 200 | 300 |
| 240 mm between flats | 98 | 147 |
| 120 mm partition | 49 | 73 |

The points are a 125 mm tank HE round's 240 bursting on the wall, less a fall-off with distance. The thresholds are in proportion to the brick's thickness and are set so the research's table of hits holds (below). A hole you walk through lets you through; a crawl hole lets you through more slowly; boards over a hole stop you and block sight, but not bullets.

**What each weapon does to brick.** A burst hurts doors and slabs as before; walls take the weapon's own share (`walls.json` `weapon`):

| weapon | points on the wall | 490 mm | 240 mm | 120 mm |
|---|---|---|---|---|
| tank 125 mm HE (T-72B3, T-80BVM, T-90M) | 240–260 | crawl hole, a breach with a second | breach | breach |
| TOS-1A | 360 | breach | breach | breach |
| 100 mm HE (BMP-3, BMD-4M) | 130 | 2 hits for a crawl hole | crawl hole | breach |
| 30 mm burst (BTR-82A) | 15 | 17 bursts for a crawl hole | 8 | 4 |
| 82 mm mortar bomb | 82 | crater | crawl hole on a second | breach |
| the mortar you call on the radio | 190 | crater | breach | breach |
| Lancet-3 | 140 | crater | crawl hole | breach |
| FPV drone | 60 | crater | crater | crawl hole |
| RPG-7 (PG-7VL) | 47 | crawl hole after 5 on one spot | after 3 | after 2 |
| RPO-A Shmel | 200 | crawl hole within 2 | breach | breach |
| hand grenade | 38 | nothing | nothing | cracks |

A test checks these rows against `destruction.md`'s table of explosive hits.

**Shells burst on the first wall.** A tank or an armoured vehicle firing at someone in a room hits the wall in its way, unless the round comes in through a window, an open door or a hole you can see through. Someone behind an unbroken brick wall is sheltered from a burst outside it, as before.

**By hand (「动手」).** E in any room, away from the cupboard, opens 「动手」 for the room you stand in. It lists the wall in front of you, the holes, the doors and the furniture, with what each job needs, how long it takes and how far it is heard. A job runs as H1's do: stand at the yellow ring until it is done.

| job | war-clock minutes | uses | tools | gives |
|---|---|---|---|---|
| take a door off (拆门) | 10, 5 with a crowbar | | hammer | 2 boards, 1 wood |
| break up furniture (劈家具) | 25, 15 with a sledgehammer | the piece | hammer | 3 wood |
| knock through a wall (凿墙) | partition 30, between flats 68, outside wall 150; a third less with a sledgehammer; the second cut, to walk through, 0.6 of that | | hammer | a crawl hole, then a walk hole |
| board a hole up (封洞) | 20, twice for a walk hole | 2 boards, 12 nails (twice for a walk hole) | hammer | |

You cannot knock through a wall with furniture in front of it (break it up first), into solid building, or out of an upper floor into the street. The crowbar (撬棍) and the sledgehammer (大锤) are new tools, found in hardware shops and flats. Away from your own flat, the jobs use what you carry, not the cupboard.

**What holes do.**
- Heat: a hole to the street lets the cold in like part of a gone window (a walk hole 0.76 of one, a crawl hole 0.3); a hole into the flat next door cools the flat like part of an open door (0.95, 0.38); boards over a hole keep out all but 0.05 of it.
- Light: a hole in an outside wall lets light out, so the flat is no longer blacked out.
- Noise: knocking through is heard at 78 dB at 10 m; a hole in an outside wall lets the work's sound out like a broken window, a boarded one like a boarded window.
- Searches: men going through the flat see a hole knocked through by hand, and one boarded over half the time, and ask who made it and where it goes (suspicion +10).

**Drawn.**
- Inside: the wall is built with the hole cut out, a brick sill and ragged edges, boards nailed across a boarded hole, dark behind a hole that goes nowhere, pocks for a crater; the door taken off is gone, and so is the furniture broken up.
- Outside (`crates/game/src/facade.rs`): the street side of the building shows the holes, soot around those blown by a shell, boards over the boarded ones and brick in the street under a hole blown out, whether or not you are inside.
- Debris (`crates/game/src/debris.rs`): every break throws bricks of the national size (240 × 115 × 53 mm, GB/T 5101), half bricks and lumps, planks and splinters, or glass. On the desktop they fly and settle under avian3d's physics, on the street or on a floor laid for them upstairs, and stay four minutes; `NORTHEAST_PHYSICS=0` turns the physics off. The phone build has no avian3d: it throws a third as many and lets them fall on a simple arc.

**Co-op.** Holes, doors taken off and furniture broken up travel with the rooms from the host. Every player's 「动手」 goes to the host as their input, and the breaks are drawn on every screen.

## Checks

**Tests.** `cargo test -p sim` passes 209 tests and `cargo test -p net` its 14; CI runs both on Linux. 13 of the sim tests are new, in `walls.rs`:
- your flat shares a 240 mm wall with the flat next door;
- knocking through by hand takes 68 minutes, opens both sides, and you crawl through and back;
- boards over a hole stop you, and a wall with the building's mass behind it cannot be knocked through;
- a T-72B3's round on the front wall upstairs makes a crawl hole, a second a breach, and the next comes in through the hole (downstairs the front is glass, which a round comes through);
- the hits to hole each wall follow the research, for the tank, the PG-7VL, the Shmel, a grenade, the 30 mm and the 82 mm;
- a grenade does not hole brick but blows a wooden door in;
- a door comes off for boards, and furniture breaks up for the stove;
- holes are saved;
- a save from before this part still loads, and the flats next door are added to it;
- holes let the cold in and the light out, boards keep most of the cold out, and men searching the flat see a hole knocked through;
- three on the table itself, among them that every number in it says where it comes from.

The first full run caught one rule of mine. `multi_story_climbing_real_doors_and_tank_blasting_floor_slab_drops_actor` fires an RPG-7 from the stairwell one floor up at a tank in the street, and the rocket went off on the room's own wall. The game has always let you shoot out of a room through its walls; the rule is out (see Not done) and the test passes as it was.

**The game.** `cargo build -p northeast --release` builds with no warnings, and so does `cargo check -p northeast --no-default-features`, the phone's way, without avian3d. `--interior-shots` makes three new pictures (`docs/shots/rust-d1/`; `NORTHEAST_INTERIOR_FROM=20` takes only these):
- `20_knocked_through`: 15:50 on the fourth day, in the flat next door with the torch on. A walk hole knocked through from your flat, with its broken brick edge, and a crawl hole two cells along, boarded on your side. It is taken from next door because the cutaway cuts down the walls nearest the camera, and your party wall is one of them.
- `21_shelled_front`: 11:30, two T-72B3 rounds on the first and second floors of a block near yours whose street side faces the camera: two holes with soot round them and brick on the pavement. The holes are drawn in front of the facade's window frames, so a hole where a window is drawn takes the window with it.
- `22_room_panel`: 「动手」 open in your flat, facing the party wall: knock through (68 minutes, a third quicker with a sledgehammer, heard 71 m off by day) and break up the furniture beside you (85 pieces left, 25 minutes, heard 50 m off).

**A month at home, before and after.** `DAYS_BOT_SHELTER=home DAYS_BOT_LOG=1 days_bot 4 30 market` played four seeds from home for 30 mornings, once built from main before this part (e0847b4) and once from this branch. The tables are `docs/shots/rust-d1/days_bot_market_before.md` and `days_bot_market_after.md`.
- **The bot does no jobs,** so holes come only from the war. Seeds 0 and 1 end the same in every column but the time.
- **The flats next door are in the search waves.** A wave spreads its hours over every room in the neighbourhood, so with two more rooms each room's turn moves by a minute or so: seed 0's first search comes at 11:07, not 11:06.
- **Seed 2 went another way.** The neighbour's roll to warn you is taken on the wave's time, and with the time moved they came down to warn you on 24 January. From there the run went its own way. Before, the bot died of pneumonia on 16 February at 04:22; after, it was alive on the thirtieth morning, its illness at 88 at the worst.
- **Seed 3** has the same shift: two more searches, one warning, a little less food bought; it ends alive on the same day.
- **Time.** 58 to 94 ms of computer time per game hour, against 60 to 121 before: no slower.

## Not done

- **Shooting out of a room.** From inside you still shoot out through your own walls, bullets and rockets alike, as before (the old tests play it that way). A first try had rockets burst on the room's own wall unless they left by a window, a door or a hole; with bullets still going through, the two disagreed, and the burst came down on you. Firing out only by the openings belongs with the ballistics in D3.
- **Bullets.** Brick stops every bullet and boards stop none, as before. The research's table of rounds through each wall and partition, and the 40% of flats with gypsum partitions that stop nothing, are for D3.
- **Slabs.** Floors and ceilings break as they did (slab cracks); holes through a floor, and a stairwell section coming down, are for D2.
- **Fire.** The research on fire in a brick block is in, the rules are for D2.
- **The days bot does no jobs.** A month with holes knocked through and doors burnt is shown only by the tests.
- **Soldiers do not use the holes.** A search comes in by the door; nobody comes through the wall at you yet.
- **Not tried by hand.** The panel was drawn in the shots and its commands run in the tests, but nobody has clicked through it in the running game on the desktop or a phone.
