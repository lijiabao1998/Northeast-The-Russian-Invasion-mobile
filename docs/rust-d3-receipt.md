# D3 receipt: where a round goes

16 December 2026. Repository `Northeast-The-Russian-Invasion-mobile`, branch `claude/d3-armour-ballistics` (from main 70fc992).

On 11 December the owner asked for truer tanks, finer guns and ballistics, and explosions and damage with a physical state. D1 broke the walls and D2 burned the flat next door. On 16 December the owner picked the part still open, and listed it: the tanks' armour by place, the guns' ballistics, and shooting out only by doors, windows and holes (「坦克的部位裝甲、槍的彈道，還有『只能從門窗和洞口往外打』」).

This part makes three things true:
- a round leaves a room by an opening, or it goes into your own wall;
- it flies, takes time, strays from where you point, and meets whatever is in its way;
- where it meets a vehicle decides whether it goes in and what it breaks.

The phone and the desktop have the same rules and the same marks on the screen.

## Where the numbers come from

Two new files hold every number, each with a `_src` naming its section of `docs/research/armour-ballistics.md` and a `_basis`: reported (the source gives it), derived (worked out from reported figures) or play (chosen for play). Two tests fail if one lacks either.

| file | numbers | reported | derived | play |
|---|---|---|---|---|
| `data/ballistics.json` (flight, spread, what a hit does to a man, back blast) | 87 | 16 | 15 | 56 |
| `data/armour.json` (what each weapon goes through, what follows) | 106 | 22 | 15 | 69 |
| its 17 vehicles, one basis to a row | 17 rows | 1 | 8 | 8 |

The research file says how sure each section is. Firm: the plate of the T-72 and T-62, the PG-7VL and PG-7VR against bare sides, the RPG-7's hit table, rifle speeds and flight times, the American manuals on rooms and back blast. Soft: all Chinese tank armour, reactive armour against tandem rounds on the side, every chance in the table of what follows a penetration, and spread by stance. No room size was found for the PF-98, so it is treated as the AT4.

The code: `crates/sim/src/shot.rs` (what a line meets), `ballistics.rs` (flight and spread), `armour.rs` (vehicles' boxes and plates), and two parts of `survival`, `rounds.rs` (firing and flight) and `strike.rs` (damage to vehicles). The new state carries `#[serde(default)]`, and a test reads a save from before this part.

## Shots leave a room by its openings

One trace answers every question about a line between two points: can he see you, can you hit him, where does a rocket burst. It has heights, so the storey matters.

- Glass and curtains let a bullet through. Boards and a shut door do too, as before; a barricaded door does not.
- A wall, the sill under a window, a floor and a ceiling stop it. A 120 mm partition lets one 7.62 round in two through and one 5.45 or 5.8 round in ten, with 40% of its harm left.
- Upstairs, the sill hides the pavement below until you stand within 1.2 m of the window and lean out.
- Soldiers use the same trace from outside. If you can hit him through a gap, he can hit you through it, and through nothing else.

A bullet fired at your own wall is spent: it chips the brick, and a message says what is in the way. A rocket at your own wall, sill, floor or shut window is refused and not spent. So is one at something nearer than it would be safe to hit (4 m for the RPG-7, 10 for the PF-98, 18 for the HJ-12, 8 for the Shmel). Grenades and petrol bottles stay in your hand when a wall is in the way; thrown out through a shop window, they take the pane with them.

A rocket indoors needs room behind it. The RPG-7 asks for 3 m clear behind and a room of 36 m³, or an opening behind. Less than that costs 25 health; a wall within 2 m of your back costs 45.

## Rounds in flight

Your shots and the militia's are rounds that fly. Where one lands is decided by its flight, not by a roll on a table: the spread is drawn when it is fired, and it hits whoever is in its way when it gets there, head, chest or limb. Drones are hit the same way.

Spread depends on the gun, on how still you are and on what it rests on. It settles over a second or two after a step or a shot. You shoot twice as wide as the trained figure, wider still when you are cold or when it is dark and the torch is off. This is the share of shots that hit a man standing in the open:

| gun | distance | a second between shots | trigger held | walking | the old table, whatever you do |
|---|---|---|---|---|---|
| AK-74M | 10 m | 1.00 | 0.87 | 0.57 | 0.57 |
| | 20 m | 0.84 | 0.51 | 0.23 | 0.44 |
| | 40 m | 0.48 | 0.21 | 0.05 | 0.27 |
| | 60 m | 0.29 | 0.09 | 0.03 | 0.17 |
| QBU-191 | 40 m | 0.56 | 0.29 | 0.06 | 0.27 |
| PKM, standing | 10 m | 0.54 | 0.45 | 0.25 | 0.57 |
| | 20 m | 0.22 | 0.17 | 0.06 | 0.44 |
| Saiga-12 | 10 m | 1.00 | 1.00 | 0.87 | 0.57 |
| | 20 m | 1.00 | 0.97 | 0.63 | 0.44 |

The PKM is made to be rested: fired from the shoulder it is worse than before.

The soldiers' fire and the vehicles' machine guns keep the hit table in `data/russia/forces.json`, whose numbers came from its own research. Their rounds are drawn flying, and the same trace decides whether they have a line at all.

## Vehicles by place

Each vehicle is three boxes the size of its model: running gear, hull and turret, the turret turned by its own angle. The line of a round meets one of them on a face. That gives the plate, its slope to the round, whether a reactive block or a bar screen covers the spot, and what is behind it: driver, crew and ammunition, or engine.

A reactive block that goes off is gone for the next round. A tandem rocket (PF-98, HJ-12) loses a quarter of what a block would take from a single one. The HJ-12 comes down on the roof.

Hits on one place before the vehicle is lost, on average:

| vehicle | rocket | front | side | wheels | rear | engine deck | roof |
|---|---|---|---|---|---|---|---|
| T-72B3 | RPG-7 | 6.7 | 4.3 | 1.8 | 3.6 | 2.0 | 1.9 |
| | PF-98 | 2.4 | 1.5 | 1.5 | 2.0 | 2.0 | 1.5 |
| T-90M | RPG-7 | 25.0 | 5.0 | 2.0 | 3.6 | 2.0 | 2.4 |
| | PF-98 | 3.1 | 1.8 | 1.7 | 2.0 | 2.0 | 1.7 |
| | HJ-12 | 2.3 | 1.8 | 1.7 | 2.0 | 2.0 | 1.7 |
| T-62M | RPG-7 | 4.5 | 2.5 | 2.2 | 2.0 | 2.0 | 1.9 |
| BTR-82A | RPG-7 | 1.8 | 1.8 | 1.7 | 1.7 | 1.7 | 1.7 |
| BMP-3 | RPG-7 | 1.7 | 1.6 | 1.6 | 1.6 | 1.6 | 1.5 |

25 is where the test stops counting: from the front a T-90M does not give way to an RPG-7. "Lost" includes a vehicle its crew has left.

A hit that goes in takes part of the vehicle's strength and rolls for what is behind the plate:

| what breaks | what it does |
|---|---|
| a track or the wheels | it stops where it is; the track needs no penetration, half of the hits there break it |
| the engine | it stops, or burns for a minute, unless the crew puts it out |
| the gun | it does not fire |
| the turret's motor | the gun points where it pointed |
| the sights | the crew does not see you for 25 seconds |
| a crewman | the gun or the wheel is empty for 8 seconds while another moves over |
| the ammunition | the end of it |

A crew whose vehicle cannot move, cannot shoot or burns leaves it 70% of the time, within 10 to 40 seconds. The wreck shows how it ended: the turret lying beside the hull, burnt black, or standing whole.

Rifles do not go through any of them. They hole tyres, which slows a wheeled vehicle, break sights and hit the gunner in the open hatch of a Tigr-M. Petrol lights the engine from above or behind; elsewhere it blinds the crew for a while. A drone's charge, a Lancet, the radio mortar and the other side's guns use the same plates.

## On the screen

`crates/game/src/gunnery.rs` draws all of it, the same on the desktop and the phone.

- **The ring** is as wide as the shot strays at that distance. Cyan on a spot, red on a soldier or a vehicle, grey when something stops the shot.
- **The cross** is where it would stop. For your own wall, sill, floor or shut window a line of text says so.
- **The label** over the vehicle you point at: its name and distance, what is broken, and what the rocket in hand would do at that spot. The words come from the same sum as the roll (a test holds them together). 多半打得穿 is 75% or more, 不一定 35% or more, 很难 above 4%. It warns you when the back blast would hurt you.
- Pointing at a vehicle finds the part under the pointer, so pointing at the track hits the track. A vehicle that neither you nor the camera can see is not found: pointing over a roof does not tell you what is parked behind it.
- On a phone, a tap on a vehicle holds that place on it as it moves. Near it is enough. Labels stay clear of the buttons.
- Rounds are drawn piece by piece as they fly, with dust, snow, splinters or sparks where they land. A rocket has a smoke trail and a puff behind the tube.
- A stopped vehicle sits down on the side where the track lies beside it; a burning one has flames over the engine.
- Upstairs rooms now have their windows drawn, front and back, so you can see where to stand.

**Co-op.** The pointed-at height travels with each player's input, and impacts with the host's frames. The protocol number goes from 2 to 3: everyone in a game needs this version.

## Checks

**Tests.** `cargo test -p sim` passes 263 tests (one more, a timing print, is ignored as before) and `cargo test -p net` 11. 25 of the sim tests are new, with `shot.rs`, `ballistics.rs`, `armour.rs`, `rounds.rs` and `strike.rs`. The game's 36 pass too (`cargo test -p northeast`, which CI does not run); two are new. Among the new ones:
- a shot leaves by a window and not through the wall beside it, from every room in the town, and none through a side wall;
- of 9,504 places to stand at a window, all but 45 have a line to something outside;
- a rocket is not fired into your own wall, and its back blast wants room;
- the odds on the label are what the rolls come to;
- rifles go through no vehicle;
- a crew that cannot move leaves, and the wreck says how it ended;
- rounds in the air and hurt vehicles are saved, and a save without them still loads;
- pointing at a tank finds the part you see, and finds nothing behind a building.

**Old tests that changed.** Four played the rule this part replaces. The multi-storey test threw petrol and fired a rocket from a stairwell through the front wall; it now stands at the window, and checks that a bottle thrown at a wall stays in the hand. The test of shooting out of a building now uses a window. The HJ-12 test now waits for the missile, and wants up to three for a TOS-1A. The test of a tank round on a front wall asks the new trace. Three more only follow a changed call or give the shell they explode its own strength.

**The game.** The release build and the phone's way of building (`--no-default-features`) have no warnings. All 29 interior pictures, the combat pictures and the menu pictures were taken and looked at; the old ones look as before but for the upstairs windows.

**Co-op.** On this machine the game opened a room and `net_bot` joined and walked in it, and the game joined a room of `net_bot`'s and drew its world. Two people shooting at one tank has only been run in tests.

**A month at home, before and after.** `DAYS_BOT_SHELTER=home DAYS_BOT_LOG=1 days_bot 4 30 market`, once from main (70fc992) and once from this branch; the tables are in `docs/shots/rust-d3/`. All four seeds are alive at the end in both. The flat got to 19 °C in the new runs and only to 9 °C in the old, so I looked for the cause:
- The windows of the flat stayed whole in these four new runs. In the old ones bursts in the vehicle battle outside, 19 to 26 m off, broke both by 22:16.
- The blast still breaks glass within 18 m. Over 24 first nights each, the town lost about 16 panes a night in both versions.
- Before, the first night's vehicle battle was almost the same in every game: 8 wrecks, the same 8 Russian and 4 Chinese vehicles left, the flat's windows broken in 12 of 12. Now where each shell lands counts, so it differs: 6 to 10 wrecks, and the flat's windows broken in 4 of 12.

So a game more often starts with whole windows, and the first weeks are then easier. No number was changed to bring that back.

**Time.** 52 to 127 ms of computer time per game hour against 49 to 80. The 127 is seed 0, which was held for 3 days where the old run was held for 28, and held days cost next to nothing. A first night of fighting, the heaviest part, takes about a quarter longer (2.1 s against 1.7).

## Pictures

In `docs/shots/rust-d3/`, from `--interior-shots` (`NORTHEAST_INTERIOR_FROM=26` takes only these):
- `26_upstairs_window`: a shot going out by a first-floor window at a soldier behind a parked car.
- `27_wall_in_the_way`: the same room, pointing through its side wall: the cross, the words, the grey ring outside.
- `28_rocket_on_a_tank`: a T-72B3 13 m away with its track off, its gun out and its engine alight, under a PF-98.
- `29_how_they_end`: a T-72B3 whose ammunition went, a T-90M its crew left, a BTR-82A burnt out.
- `phone_28_rocket_on_a_tank`: the third one at a phone's size.

## Not done

- **Nobody has played it by hand yet.** The rules run in tests, the marks are in the pictures, and CI's emulator taps and fires on the phone build. How it feels to aim is for the owner to say.
- **Bullets do not hit your own side.** A militia man in the line is passed by.
- **Their rifles still hit by the table,** as above.
- **The boxes are boxes.** A glacis is a flat front with a sloped plate's figure, and nothing hits a gun barrel.
- **Upstairs panes do not break** from a round through them; on the ground floor they do.
- **The thrown turret** is placed beside the wreck, not flown there by the desktop's physics.
- **The vehicle guns** still land the moment they fire.
- **No deafness or dust** after a rocket fired in a room, which the manuals describe.
