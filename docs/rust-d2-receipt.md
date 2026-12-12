# D2 · Fire next door

12 December 2026, mobile repository, from D1 on main at `374af90`.

## The choice on the first night

At 19:45 the neighbours send word that the ground floor in the flat beside yours has caught fire. An orange ring on the map marks its entrance. You can spend one drinking water to save the room, or leave with the water. A hole you cut between the flats in D1 gives the fire a way through. Boards on either face of that opening stop it.

Go inside the burning flat on the affected floor. The phone's usual T spot changes to **T 扑火**. The warning counts down at the game's current speed. At normal speed you have about 24 seconds from ignition. The cost comes from the person who acts. No water, wrong room, wrong floor, a late or repeated press all leave the pack alone. E stays free for doors and stairs. Once the room is fully alight, the button warns you to leave.

The game wakes sleepers in the affected flat or next door, including when a guest is asleep there. A routine day stops for the decision. Loading an old game on a later day skips the first evening's event.

## What lasts

One floor of an enterable interior is one compartment. This is a game rule. Times are game minutes, with 15 game seconds per second of normal play. The reference for the stages and chances is the [D1 research table](research/destruction.md#fire). The single timetable, damage, cost, stair threshold and staged first incident are balance choices.

| Time | Change |
| --- | --- |
| Start | A small fire. The first evening provides one guaranteed opportunity in an undamaged game. Timed fires inside and some newly broken slabs can start others. Street barrels and stoves keep their own rules. |
| 5 min | Ground-floor glass and coverings go. Saving the flat now still leaves the windows to repair. |
| 6 min | The room is fully alight. It costs 6 HP per play second to stay. An open passage to another flat carries fire once at this point. |
| 8 min | Smoke reaches the next landing and costs 1.5 HP per play second on that floor. The two damage rates do not stack. |
| 12 min | Fire has one chance to go up. A hole in the ceiling guarantees it. Otherwise a breached upper front gives 80%, a sound one 50%. The roll uses the run seed, flat and floor. |
| 30 min | The fire burns out. Loose loot on that floor is gone and the building loses that floor's furniture allowance. Downstairs, the furniture colliders, door leaves, covers and unfinished work go too. The player's cupboard and hidden belongings survive. A burnt floor cannot reignite. |

Heat takes 35 points from the upper slabs at the fire and immediately above it. Sound concrete can survive both adjacent flats burning. Once three of six panels upstairs or four on the ground are gone, the stair bay drops through the building. The other bays still stand. A single lost landing cuts only the flights touching it. The player and companions can fall through gaps. The up/down keys, E, stair graphics and route used by moving characters all consult the landings.

## State and cost

- `crates/sim/src/fire.rs` advances in one-second steps. It queues spread until every floor has had its turn. Time in a queue, sleep, days at a glance and detention use the same progression. The clock fraction is saved.
- The host advances the fire once. The guest sends a room and floor, and the host verifies both before charging water. Fire travels in the existing floor state. Network protocol 2 keeps older clients from misreading the new command. The save format stays at 1. Old floors default to clear.
- The phone and desktop share the rule and the rendering. One shared flame mesh, three pooled smoke puffs per visible fire and the existing warm light cover the effect. The street shares a single glow on the nearest burning building. Geometry rebuilds at stage changes. Blackened window bays and broken floors remain after the effects end.
- This models separate flats and storeys. Rooms within one flat share the fire. The neighbouring bay and the rest of the city's building shell remain standing when the landing goes. There is no whole-city evacuation simulation.

## Checks

`cargo test -p sim -p net` includes first-night timing, walls boarded from either side, no-cost failed actions, a burning save, a pre-fire save shape, smoke, sleep, routine interruption, a missing landing, a collapsed bay, and a guest spending water over loopback. The existing test that reused a destroyed landing now starts its independent upper-floor case in a fresh world. It retains the original checks.

The local suite covers the doorway prompt, the no-water warning and the return of the normal T action once the fire is out. The ordinarily ignored wall report also passed when run explicitly. D1 and D2 each ran the two-morning home bot with seed 0. Both reached 19 January at 07:00 alive with the same supplies and body readings. This checks one route through the first two nights.

A separate run used D1's `days_bot 1 2 hide` at home, seed 0, writing into an isolated save directory. D2 read the real compressed save at hour 55.001, resumed for 200 ticks to hour 55.043 with 714 interiors, then saved and reloaded an active fire. The first-night fire did not replay.

The pictures are staged game renders on Windows with touch controls enabled, using `NORTHEAST_TOUCH=1`, `NORTHEAST_INTERIOR_FROM=23` and `--interior-shots`. The same building has a hole and two pre-weakened slabs in all three views. No physical phone was used.

| Inside the flat | Spread upstairs | The next day |
| --- | --- | --- |
| ![Small fire and T action](shots/rust-d2/23_first_smoke.jpg) | ![The street view of both floors](shots/rust-d2/24_fire_upstairs.jpg) | ![Broken floor and stair bay](shots/rust-d2/25_stairwell_down.jpg) |
