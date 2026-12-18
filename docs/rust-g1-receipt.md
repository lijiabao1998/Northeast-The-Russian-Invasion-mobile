# G1 receipt: finer models

16 December 2026. Repository `Northeast-The-Russian-Invasion-mobile`, branch `claude/finer-models` (from main cf4a605).

When D3 was green the owner asked for finer modelling next, with two videos GPT had found as the mark to aim at (「然後做更精細的建模吧，你看GPT的 兩個參考視頻」). Until now a tank here was about 600 triangles of plain colour, a man jointed boxes and cones, a burst a glowing box and a few white ones.

## What the two videos show

Both look down on a small part of a town, as this game does.

- **Defilade**, a snowed-in village. The vehicles carry their whole fit: gun ring, plates, bar screens, stowage, snow lying on the roof, paint worn at the edges. Soldiers have a man's proportions and can be told apart by what they wear. A burst throws up brown earth that billows and hangs; craters have a rim of dark spoil. Wheel ruts cross the snow.
- **PESTBOUND**, a ruined town. Cars are dented and rusty, and no two alike. Everything lying about has an edge, a shadow and dirt on it.

They were watched for that and nothing else. No model, picture, sound or code of either is in this repository.

What to take from them: shape first (parts that stand off the body and throw their own shadows), then a picture on it with dirt, wear, snow and dark hollows, then variety.

## What is new

There are 56 models in `assets/models/`: 17 vehicles, 7 people, 9 things carried in the hand, 6 that stand at the kerb, and 17 that are put up, sold, flown or left lying in the street. With three sheets of smoke, fire and bursts they come to 20 MB.

| | before | now |
|---|---|---|
| A tank | 444 to 768 triangles, one flat colour to a part | 8,000 to 11,000 triangles, colours and a mask at 1536 |
| A carrier, an armoured car | 252 to 348 | 4,100 to 7,900 |
| A person | 768 to 928 | 3,200 to 4,600, pictures at 768 |
| A gun in the hand | 48, the same for every gun | 600 to 720, each its own, pictures at 512 |
| A parked car | 40 to 60 | 1,900 to 2,200, pictures at 1024 |
| A tree | a trunk with sticks, or cones and boxes | fourteen grown trees of 1,700 to 2,400 triangles, up to 4,100 in leaf, each turned and sized its own way |
| A shell burst | a glowing box and white boxes rising | a flip book of smoke lit through its own thickness |

**Vehicles.** The ten Russian ones and the seven Chinese. A T-72B3 has its running gear, with each link of the track, reactive blocks on the glacis and the turret, bar screens, fuel drums, the log, the sight, the machine gun and its cable; the T-90M, the T-80BVM, the T-62M with its mesh roof, the TOS-1A with its pod of 24 tubes and the BMPT each have their own. The PLA's wear the pixel pattern in winter colours, blue panels on their roofs, stars and numbers. A hull and a turret are separate, so the turret turns and can be thrown off.

**People.** The Russian soldier in a white oversuit, plate carrier, pouches, pack, helmet with night vision and red bands; the militiaman; the player, a man or a woman, in two coats each; the men, women and old people in the street, their coats dyed in different colours. They hang on the same joints as before, so every motion GPT made for them still plays. A coat goes round the knees and not through them: a corner of it that a knee has come past is pushed out of the trouser leg.

**In the hand.** AK-74M, Type 81, QBZ-191, QBU-191, PKM, Saiga-12, the jammer gun, a petrol bottle, a radio. The fists close round the grip and the handguard.

**The street.** Four kinds of car in the colours they come in, one under a cover, the town's motor tricycles, bins; the eight things you can put in the street; the supply crate, the pack, the market stall; the quad, the FPV and the Lancet, with the blur of their propellers; the wheel or the track that lies beside a vehicle that lost it. Snow lies on what has stood still.

**Trees and snow.** Fourteen trees are grown for each look of the year and stood up all over town: for the avenues four old ones and four young ones still on their stakes, for the park by the river three birches and three spruces, the spruces with snow along their boughs. The snow swept up round them, along the walls and beside what has stood still runs out into the street instead of ending in an edge.

**Crossings.** Roads had been dressed one at a time, so the banks of ploughed snow and the yellow lines of each ran straight on across the others, and 71 trees and 53 street lamps stood in somebody's lane. Snow and paint now stop at a crossing, and between two roads that run side by side; a bank of snow ends round. The wheel ruts run on along a whole road and fade where another one is laid over it. Those trees are gone and those lamps stand at the corner. That moves the pools of light with them, for the eye and for the rule that you are seen under a lamp alike; the lamps go out at 19:30 on the first evening.

**Bursts, smoke and fire** are flip books worked out from lumps of smoke thrown up and lit by the low sun. One sheet serves for earth, snow, soot and brick dust: the game colours it. Craters have a rim of frozen clods round a pit, and a fan of earth lies over the snow and over the ploughed bank by the road. They stay. Cars near a shell burn out, and stay burnt.

**Damage on a vehicle** shows in steps: whole, one wheel or track off and lying beside it, burnt black and rusty, the turret thrown off. The burnt look comes out of the same pictures as the whole one.

## How a model is made

Nothing is shaped by hand and nothing is bought or downloaded. Each model is a Python function in `tools/models/` that Blender runs in the background:

```bash
. /c/RUST/.toolchain/blender/env.sh
"$BLENDER" -b --factory-startup --python tools/models/build.py -- --only t72b3 --look out/look
```

1. The function makes two versions at once: the shape the game draws, and everything too small for that (bolts, grilles, weld beads, letters, the folds of a coat).
2. Faces no camera over the street can see are dropped, the rest is laid out flat, and the parts seen least get less of the picture.
3. Two pictures are baked from the fine version onto the plain one: the colours, with camouflage, wear on the edges, slush thrown up from the road and dark in the hollows; and a mask.
4. The mask says where snow would lie, how open each place is, and how worn (on a car, where its paint is; on a person, which cloth takes a dye).

The game mixes the two into what the moment calls for, on another thread, the first time it is about: a vehicle under snow, the same one in summer, the same one burnt out, one saloon in a dozen colours, one down jacket in five. So no shader of its own is needed, and the phone draws the same models with pictures half the size.

`crates/sim/src/model.rs` reads the files without a renderer, so the rules can measure the models and the tests can read every one.

## The sizes

A vehicle is drawn to its published length, width and height where one was found. Hull lengths here include what hangs on the stern (drums, log, bar screen), which the published ones leave out, so ours run longer on the Russian tanks.

Metres, then triangles:

| | hull, published | hull here | gun forward, published | here | width, published | here | triangles |
|---|---|---|---|---|---|---|---|
| T-72B3 | 6.95 | 7.36 | 9.53 | 10.02 | 3.59 | 3.78 | 11,018 |
| T-80BVM | 6.98 | 7.39 | 9.65 | 9.99 | 3.6 | 3.68 | 9,356 |
| T-90M | 6.86 | 7.36 | 9.63 | 10.02 | 3.78 | 3.78 | 10,933 |
| T-62M | 6.63 | 7.03 | 9.33 | 9.71 | 3.52 to 3.56 | 3.51 | 8,101 |
| TOS-1A | 7.24 | 7.27 | – | – | 3.58 | 3.51 | 8,434 |
| BMPT | 7.2 | 7.36 | – | – | – | 3.78 | 10,370 |
| BMP-3 | 7.14 | 6.94 | – | – | 3.2 | 3.22 | 7,651 |
| BMD-4M | 6.1 | 6.12 | 6.36 | 6.92 | 3.11 | 3.04 | 6,887 |
| BTR-82A | 7.58 | 7.69 | – | – | 2.985 | 3.38 | 6,013 |
| Tigr-M | 5.6 to 5.7 | 5.74 | – | – | 2.3 to 2.4 | 2.72 | 4,393 |
| ZTZ-99A | 7.3 to 7.6 | 7.46 | 11 | 10.32 | 3.5 to 3.7 | 3.66 | 8,712 |
| ZTZ-96B | 6.33 | 6.86 | 10.65 | 9.52 | 3.45 | 3.51 | 8,568 |
| ZTQ-15 | 7.5 | 7.44 | 9.2 | 9.22 | 3.3 | 3.37 | 8,669 |
| ZBD-04A | 7.2 | 6.97 | – | – | 3.2 | 3.26 | 7,886 |
| PGZ-09 | 6.7 | 6.67 | – | – | 3.2 | 3.22 | 7,367 |
| ZBL-08 | 8.0 | 8.11 | – | – | 3.0 | 3.06 | 5,923 |
| CSK-181 | 5.6 | 5.77 | – | – | 2.4 | 2.76 | 4,110 |

Widths here take in the mirrors (Tigr-M, CSK-181) and what hangs on the sides (BTR-82A). The game turns every turret about the middle of its hull. That leaves the guns of the ZTZ-96B and the ZTZ-99A 1.1 m and 0.7 m short of the published figures, and puts the BMD-4M's 0.6 m too far forward.

Guns: lengths over all as published, AK-74M 943 mm, QBZ-191 950 mm, PKM 1,160 mm, Type 81 955 mm, Saiga-12K 910 mm. No length is published for the QBU-191; it is the QBZ-191's plus the difference in barrel.

D3's armour boxes were the size of the old models. They are now read off the new ones, and a test fails if the two part ways.

## What it costs

Measured on the evening of 16 December on the laptop this is made on (Intel Arc 140V, 3200 by 1800, plugged in). Other projects were running on it and it was warm: main took 12 to 15 ms a frame where it had taken 5 to 6 in the afternoon. So the difference between two columns says more than the numbers in them. The two versions took turns, three runs each; the tables give the middle one, in milliseconds a frame.

The nine new pictures, with main (cf4a605) given the same scenes to draw with its own models:

| | main | here |
|---|---|---|
| 30 ten Russian vehicles | 13.2 | 18.7 |
| 31 seven Chinese ones | 13.7 | 17.2 |
| 32 two from close by | 13.9 | 15.9 |
| 33 works in the street | 15.3 | 17.5 |
| 34 after the fight | 12.4 | 20.7 |
| 35 soldiers and militia | 11.8 | 16.8 |
| 36 townspeople | 11.5 | 16.2 |
| 37 a shell burst | 13.1 | 18.5 |
| 38 parked cars | 13.6 | 17.1 |

The town as it is when nothing happens (`--bench`):

| | main | here |
|---|---|---|
| 01 Central Street at noon | 19.2 | 19.0 |
| 03 housing at noon | 15.7 | 18.1 |
| 06 the whole town in one view | 26.0 | 32.1 |
| 08 housing at night | 25.3 | 20.1 |
| 09 Central Street at night | 21.7 | 19.8 |
| 10 shop boards from close by | 15.5 | 14.6 |

Here two runs of the same version were often further apart than the two versions. Only the whole town in one view came out dearer every time: all 818 trees are in it, at some 2,000 triangles each. They could be drawn coarser from that far. The owner said to leave them as they are unless the game stutters in play.

Memory while the nine pictures are taken, so with every vehicle, car and person loaded at once:

| | main | here |
|---|---|---|
| the program itself | 2,015 MB | 2,000 MB |
| on the graphics card (which shares the laptop's memory) | 1,145 MB | 1,401 MB |

- The models' pictures are packed into the blocks a graphics card reads, half a byte to a pixel: BC1 on a computer, ETC1 on a phone. That, and letting militia who stand alike share one shape, took 250 MB off.
- The first time something comes into the street its picture is mixed on another thread: 0.15 s for a vehicle on this laptop, 0.06 for a car, 0.04 for a person, 0.02 for a gun. Until then it is one plain colour.
- The files add 20 MB to the download, on the phone and on Windows.
- The 818 trees are fourteen shapes drawn over and over, and only those in front of the camera are drawn.

## Checks

**Tests.** `cargo test -p sim` passes 267 tests (one more, a timing print, is ignored as before) and `cargo test -p net` 11. The game's 41 pass too (`cargo test -p northeast --lib`, which CI does not run). Among the new ones:
- every model reads, faces outward and has its two pictures;
- the people stand on the skeleton the rules move, and nobody tears in any pose;
- no more than 10 cm² of trouser shows through a coat in a walk, a run or with a gun up, seen from six sides at the camera's height, and no more than 40 in a crouch, where a short jacket rides up;
- boots stay on the ground, the fallen lie on it, and both fists close on the gun;
- nothing stands in the middle of a crossing, and neither snow nor paint runs on through one or between two roads that run side by side;
- the pictures packed for the graphics card look like what went in;
- no two parts of a drawing step get in each other's way (one did, and only showed when the game started).

**Old tests that changed.** Six tested the old jointed boxes and went with them. The test that holds D3's armour boxes to the models now measures the new models.

**D3's numbers.** Hits on one place before a vehicle is lost came out the same as in D3's table, to the last digit. Which place a shot meets can change: the new hulls and turrets stand 20 to 60 cm higher than the old ones.

**The game.** The release build and the phone's way of building (`--no-default-features`) have no warnings. All 38 interior pictures, the combat pictures and the menu pictures were taken, and the old ones compared with main's one by one. The last thirteen were also taken in a window cut to a phone's size, with the touch buttons on.

**The phone's packing.** There is no phone here, so the ETC1 pictures were read back with Android's own `etc1tool`: 33 to 38 dB against what went in, which is as good as its own.

## Pictures

In `docs/shots/rust-g1/`, from `--interior-shots` (`NORTHEAST_INTERIOR_FROM=30` takes only the last nine, which are new):
- `14_november_freeze_up`: the park by the river, birches and spruces.
- `29_how_they_end`: D3's three wrecks with the new models.
- `30_russian_vehicles` and `31_pla_vehicles`: all seventeen, drawn up on the ice.
- `32_two_close`: a T-90M and a BMP-3 from close by.
- `33_works`: what you can put in the street, with the burnt-out car.
- `34_after_the_fight`: wrecks, craters and the snow about them.
- `35_soldiers_militia` and `36_townspeople`: the people.
- `37_shell_burst`: one shell at three moments.
- `38_parked_cars`: cars at a crossing.

## Not done

- **The town itself.** Walls, windows and the surface of the road are as they were. In both videos they do as much as the vehicles: air conditioners, pipes, wires, fences, broken kerbs, signs hanging loose. That is the next piece to make finer.
- **Moving parts.** Wheels and tracks do not turn, and no bolt or magazine moves on a gun.
- **Small damage.** A hole where a round went in, a block that has gone off, a dented door: none is drawn, though the rules keep count of the blocks.
- **The light is partly in the pictures.** Dark hollows and the shade of folds are baked, so they do not move with the sun.
- **A real phone.** Nobody has looked at the models on one yet, only on this desktop, also with the window cut to a phone's size.

## Sources for the sizes

All read on 16 December 2026. Where two disagree the table gives the range.

- T-72B3: [Army Recognition](https://armyrecognition.com/military-products/army/main-battle-tanks/main-battle-tanks/t-72b3-russia-uk), [Wikipedia](https://en.wikipedia.org/wiki/T-72)
- T-80BVM: [Army Recognition](https://www.armyrecognition.com/military-products/army/main-battle-tanks/main-battle-tanks/t-80bvm-mbt-main-battle-tank-technical-data), [GlobalSecurity](https://www.globalsecurity.org/military/world/russia/t-80bvm-specs.htm)
- T-90M: [fair.org.ua](https://www.fair.org.ua/en/?p=25498), [GlobalSecurity](https://www.globalsecurity.org/military/world/russia/t-90m-proryv-3-specs.htm)
- T-62M: [Army Recognition](https://www.armyrecognition.com/military-products/army/main-battle-tanks/main-battle-tanks/t-62m-russia-uk), [FAS](https://man.fas.org/dod-101/sys/land/row/t62tank.htm)
- TOS-1A: [Army Recognition](https://armyrecognition.com/military-products/army/artillery-vehicles-and-weapons/multiple-launch-rocket-systems/tos-1a-russia-uk)
- BMPT, BMP-3, BMD-4M: Wikipedia, [BMPT](https://en.wikipedia.org/wiki/BMPT_Terminator), [BMP-3](https://en.wikipedia.org/wiki/BMP-3), [BMD-4](https://en.wikipedia.org/wiki/BMD-4)
- BTR-82A: [the Russian export catalogue](https://esp.fsvts.gov.ru/catalog/919.en.html)
- Tigr-M: [Army Recognition](https://armyrecognition.com/military-products/army/armoured-personnel-carriers/wheeled-vehicles/tigr-m-gaz-233114-russia-uk), [Wikipedia](https://en.wikipedia.org/wiki/GAZ_Tigr)
- ZTZ-99A: [Army Recognition](https://armyrecognition.com/military-products/army/main-battle-tanks/main-battle-tanks/type-99a-99-a2-ztz-99a-main-battle-tank-china-11408171), [Wikipedia](https://en.wikipedia.org/wiki/Type_99_tank)
- ZTZ-96B: [Wikipedia](https://en.wikipedia.org/wiki/Type_96_tank)
- ZTQ-15: [Wikipedia](https://en.wikipedia.org/wiki/Type_15_tank), [Army Recognition on the VT5](https://armyrecognition.com/military-products/army/main-battle-tanks/light-tanks/vt5-light-weight-main-battle-tank-technical-data-sheet-specifications-pictures-video-11711164)
- ZBD-04A, PGZ-09: weaponsystems.net, [ZBD-04A](https://www.weaponsystems.net/system/398-ZBD04A), [PGZ-09](https://www.weaponsystems.net/system/65-PGZ09)
- ZBL-08, CSK-181: Armsnet, [ZBL-08](https://armsnet.duckdns.org/equipment/35a4c46a-3ab3-4652-e35d-08de6e3c1543), [CSK-181](https://armsnet.duckdns.org/equipment/3b020d4c-56bf-49d4-e335-08de6e3c1543). The weakest of these sources: no maker's figures were found.
- AK-74M: [Army Technology](https://www.army-technology.com/projects/ak-74m-assault-rifle-russian-army-military/)
- QBZ-191, QBU-191: [Wikipedia](https://en.wikipedia.org/wiki/QBZ-191)
- PKM: [Modern Firearms](https://modernfirearms.net/machine/rus/kalashnikov-pk-pkm-e.html), [Small Arms Survey](https://www.smallarmssurvey.org/sites/default/files/SAS-weapons-machine-guns-PK.pdf)
- Type 81: [Small Arms Survey](https://www.smallarmssurvey.org/sites/default/files/SAS_weapons-assault-rifles-Type81.pdf)
- Saiga-12K: [Wikipedia](https://en.wikipedia.org/wiki/Saiga-12)
