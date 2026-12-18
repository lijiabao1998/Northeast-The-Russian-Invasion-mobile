# G2 receipt: a finer town

18 December 2026. Repository `Northeast-The-Russian-Invasion-mobile`, branch `claude/finer-town` (on top of G1's `claude/finer-models`, fec596c).

G1 gave the game finer vehicles, people and trees and left the town itself for later. The owner took that up next (「城市本身做得更精細：牆、窗、路面」). Until now a house here was a block in one colour with panes stuck on it, a street a grey strip, and everything behind the houses one sheet of snow. One picture of noise lay over all of it.

Nothing a rule knows about has changed: no wall, door, window, hole, price or patrol. Saves and the co-op protocol are as they were.

## What is new

| | before | now |
|---|---|---|
| What things are made of | a colour each, one picture of noise over all | fifteen surfaces with a picture of their colour and one of their height: render, tile, brick, stone, concrete, roofing felt, sheet steel, asphalt, pavers, granite slabs, concrete bays, snow, trodden snow, grass, wood |
| A window | a pane on the wall | an opening with sill and jambs, the glass 10 cm back in it, its sashes, curtains, and a room behind that shifts as you move |
| A shop | a coloured board; 90 of them lettered, with names from the map | every one lettered, in Chinese over Russian: 48 kinds of shop, nobody's name |
| A street | strips laid one over another | one surface with rounded corners, kerbs of separate stones, patches, cracks, covers, worn paint |
| Behind the houses | one sheet from street to street | lanes, trodden paths, parking bays, railings, washing lines, trees |
| A roof | a flat slab with a few boxes | felt behind a parapet, or painted sheet on rafters, with everything that stands on one |
| A hole in a wall | a dark piece laid on the wall | a hole through the wall, broken along its bricks, with a dark room behind it |
| A house that is cut away | an empty field where it stood | its ground floor: the walls cut off a hand high, the floors, the stairs |
| The river | one even sheet, ice or water | ice the wind has swept bare in places, floes jammed together in November, and in summer water that moves and takes its light from the sky |
| Rain | drops in the air | wet roofs, dark streets with water standing on them, a grey river |

**Walls.** The camera never turns, so only the walls that face it are ever seen. Those now have a face of their own, 12 cm out from the building's outline, with real openings in it. Round them go a grey plinth, bands at each floor, pilasters, cornices with dentils, gables, and the crimson panels of the newer blocks. What people and weather have added since:
- white plastic windows beside old double wooden ones, some behind bars; sills with snow on them and what rain and rust have run down the wall under them;
- balconies glazed in, clad in sheet or left open, with boxes of leeks and cabbage and a quilt over the rail; iron arms with washing on them;
- air conditioners and their hoses, rain pipes with ice at their feet, the gas pipe along the first floor and up to the kitchens, telephone and cable sagging between clips;
- stair doors with a canopy, a lamp, a bell box and a number plate; meter boxes, notices, telephone numbers painted over;
- bare ends with the render gone and the brick showing, streaks, the number of the block.

**Shops.** Glass fronts with shelves behind them, roller shutters, tiled or granite risers, steps with rails, boards that hang out over the pavement, striped awnings, cartons and crates, winter quilts in the doorways, New Year couplets. The stalls before the shops you can enter are new as well: haws, cabbages, tangerines and frozen pears in slatted boxes, coal when the power is out.

**Roofs.** A parapet with a coping and snow drifted against it, kitchen flues, vents, stair heads, solar water heaters, dishes, aerials, big outdoor units; or sheet on rafters with gutters, ridge caps, chimneys and icicles. Nothing on a roof stands where it could hide somebody the walls do not hide already.

**Streets.** Where roads meet, what is driven on is one surface and the kerb goes round the corner in a curve. Some kerb stones have sunk, some have lost an end, a few are gone. The pavement is new in one street and forty years old in the next, with tactile strips and a pit of earth for each tree. The asphalt is patched with tar round the patches and cracked by frost; covers over the heating mains keep themselves free of snow. Crossings and lines are worn where tyres run. Ruts, drifts from the plough and puddles of thaw follow the season.

**Yards.** A strip of concrete round every house, a lane past the stairs, and the paths people have trodden from every door to the street. The paths are found, not drawn: the shortest way round whatever is in between. Beside the lanes are bays with cars in them, some of them empty since before the last snow; knee-high railings, washing lines, bins, and trees nobody has cut back.

**By the river.** The promenade wall in cream slabs with posts of split stone, lanterns and flags, drawn after a photograph of 2010; the wire at the edge of the ice with its notices (禁止下江, 严禁越界); steps down to the ice; the boat house; pavilions, the monument, the border guards' towers; plates of ice pushed up on the bank. Over them the big wheel with its 48 cabins, the television tower, the ropeway across, and Blagoveshchensk.

**The river** has three faces. Frozen through, it is snow with the ice showing where the wind has been. While it freezes it is floes with dark gaps between them, young ice in the gaps, and snow only along the shore, as in a photograph of 29 November 2023. Open, it is water the brown of silt where a wave leans towards you and the colour of the sky where it leans away, with gusts running over it. Under rain cloud the sky it takes is grey: the picture gives (121, 123, 126) where the photograph of the river in rain has #76797B (118, 121, 123).

**Rain** wets what is under the sky: roofs, ledges and streets go dark, water stands in the low places of the paving, about a fourteenth of it, and the streets dry in steps once it stops. Grass drinks it. Floors inside stay dry.

**Central Street and the squares.** The granite balls, the lamps, clipped towers, Pushkin, the red bag with its shoppers, the rainbow arch, the square chimney, the arches over the goods street, the Mother on her square. Six of these are models, made the way G1's are (`tools/models/landmarks.py`).

**What the war does.** A hole is cut out of the drawn wall. It is broken along the bricks, shows how thick the wall is, and has a dark room behind it; what hung there has come down and the render is off round it. The broken edge stays on screen when the house turns to glass because you stand behind it, so you can still see where the holes are. Windows are blown out or boarded up, doors hang off, and a flat that has burnt out is black with soot up the wall. Where a hole upstairs would fall on a balcony it is drawn up to 1.2 m to the side of where the rules have it.

**A house you stand in, or behind,** is cut away as before. Where it stood you now see its ground floor: the outside walls cut off a hand high in brick or concrete, rows of rooms with planks, tiles or cement, the stairs inside each door. The rooms you can enter stand in it.

## How it is drawn

**The scene says what things are made of.** `crates/sim/src/surface.rs` has a pen: `soup.pen(Surface::Brick, snow, wear)`, and every face drawn after that is brick, with that much snow on it and that worn. It costs two numbers a corner. `assets/shaders/town.wesl` takes it from there: where a picture goes follows from where the face stands in the world, in metres, so a brick is 240 by 53 mm on every wall. The colour stays the one measured for `data/heihe/look.json`; the pictures only vary it, and the mean of each is one (a test holds them to it).

**The pictures are made here.** `tools/surfaces/make.py` works them out from noise and arithmetic; nothing is photographed or downloaded:

```bash
python -I tools/surfaces/make.py                # all of them, into assets/surfaces
python -I tools/surfaces/make.py brick asphalt  # just these
```

They are 1024 pixels square (half that on a phone) and cover 2 to 14 m. So that a long wall does not show its picture over and over, each is looked up in two places and mixed along wandering lines (once on a phone).

**Windows are worked out in the shader**: the sashes, the frost up the panes, the curtains, and a room behind with a back wall, a floor and things in it, so they cost two triangles each. The light in them goes with the power.

**Snow lies in patches and in the joints** before it covers anything, and goes the same way in spring. The shader knows how much there is in all; the scene only says where it would lie.

**Shade has shape.** The sky is drawn brighter on the side where the sun stands, so a wall in the shade still shows its bricks and its sills.

**Nothing is random.** What differs from house to house comes from a hash of the place (`hash01`), the one the scene had before, and never from the rules' own random numbers.

**One building is redrawn at a time.** When a wall breaks, the building is drawn again with the hole in it on another thread, and the old one stands until the new one is whole. That takes 2 to 5 ms with a few holes in the walls and about 30 ms with three dozen, for the middle one of some two hundred buildings, and 0.1 to 0.2 s for the slowest.

**The next season is drawn while this one stands.** When the snow goes or the leaves come, all of the town has to be drawn again. G1 did that between two frames and the game stood still for it, 0.5 to 0.8 s on this laptop and up to 1.1; with all that is in the town now it would have been 1.3 to 2.2 s. So that too is done on another thread, and the old town stays on the screen until the new one is whole: putting it up takes one long frame, about 30 ms and at most 0.14 s. Only after a save from another time of the year is loaded does the game wait for it.

## Colours and photographs

Nine colours are new in `data/heihe/look.json`, each with the photograph it was read from:
- the boat house's red roof, its hull and waterline, from a photograph of the river front by Sharon Hahn Darlin (2013, CC BY 2.0);
- the promenade's stone and its three flags, from one by Rogis95 (2010, CC0);
- the lamps' grey and the square chimney's yellow, from the photographs of Pushkin and of Central Street already in the table.

Four of them were read in the shade and set right by a white wall in the same picture, and the chimney's yellow and the green flag were made lighter; the table says which and by how much. The Mother faces south, by the shadows in her photograph (Amarespeco, CC BY-SA 4.0). The name on the boat house, 镜泊湖, was read from letters twelve pixels high. The photographs are listed in `docs/HEIHE_LOOK_SOURCES.md`; none of them is in the repository.

## What it costs

Measured on the morning of 18 December on the laptop this is made on (Intel Arc 140V, 3200 by 1800, plugged in), G1 (fec596c, which this branch stands on) and this branch taking turns, five runs each. Other projects were building and running on it at the same time, from a third of a core's worth to two and a half. The tables give the middle run, in milliseconds a frame.

The town as it is when nothing happens (`--bench`), and in brackets the part of that which is the town itself being drawn, the main pass on the graphics card:

| | G1 | here |
|---|---|---|
| 01 Central Street at noon | 15.6 (8.2) | 18.1 (12.2) |
| 03 housing at noon | 13.5 (8.4) | 18.8 (13.6) |
| 06 the whole town in one view | 24.1 (10.2) | 34.6 (22.4) |
| 08 housing at night | 17.4 (12.1) | 21.6 (16.4) |
| 09 Central Street at night | 17.6 (11.0) | 23.4 (16.8) |
| 10 shop boards from close by | 11.5 (7.0) | 16.9 (12.0) |

The main thread took 3.2 to 3.9 ms in both: what costs more is the drawing, not the game.

The pictures of `--interior-shots`, which show the town as it is in play:

| | G1 | here | | G1 | here |
|---|---|---|---|---|---|
| 01 a shop, lit | 13.9 | 17.6 | 22 the room panel | 17.6 | 19.6 |
| 02 an ambush indoors | 12.6 | 15.4 | 23 first smoke | 18.8 | 15.6 |
| 03 home, the stove | 12.0 | 15.4 | 24 fire upstairs | 18.6 | 18.4 |
| 04 day 2, noon | 12.7 | 15.4 | 25 the stairwell | 14.0 | 11.4 |
| 05 the basement | 11.3 | 14.8 | 26 an upstairs window | 15.2 | 14.8 |
| 06 March, 5 pm | 16.0 | 19.4 | 27 a wall in the way | 14.9 | 14.6 |
| 07 the curfew | 12.5 | 17.0 | 28 a rocket on a tank | 17.9 | 13.9 |
| 08 days passing | 12.0 | 16.7 | 29 how they end | 18.8 | 14.8 |
| 09 April thaw | 10.1 | 11.6 | 30 Russian vehicles | 15.0 | 12.8 |
| 10 May, the river open | 13.5 | 13.6 | 31 Chinese vehicles | 14.5 | 13.6 |
| 11 July noon | 16.6 | 26.7 | 32 two from close by | 14.2 | 14.7 |
| 12 July rain | 13.7 | 15.8 | 33 works | 15.7 | 16.3 |
| 13 October | 16.5 | 19.6 | 34 after the fight | 18.1 | 18.9 |
| 14 November freeze-up | 15.1 | 20.7 | 35 soldiers, militia | 14.8 | 15.3 |
| 15 the checkpoint | 16.6 | 23.7 | 36 townspeople | 14.4 | 15.4 |
| 16 the morning market | 16.7 | 25.4 | 37 a shell burst | 18.0 | 17.7 |
| 17 neighbours | 16.0 | 26.6 | 38 parked cars | 16.1 | 14.7 |
| 18 home-made | 19.6 | 24.4 | 39 shelled across the street |  | 17.7 |
| 19 the home panel | 19.5 | 23.0 | 40 the same wall in April |  | 14.5 |
| 20 knocked through | 22.3 | 23.7 | 41 the same wall lit |  | 26.4 |
| 21 shelled front | 16.7 | 17.5 |  |  |  |

The 38 pictures G1 has as well took 666 ms in all, against 593: an eighth more. The dearest are views down a street (11, 15, 16, 17: 7 to 11 ms more). Six came out 1.4 to 4 ms faster (23, 25, 28 to 30 and 38), looking into a house or at vehicles in the street and on the ice; the town is drawn in fewer, bigger pieces now (867 buildings, where G1 had 2,596 meshes), which is probably what tells there.

Memory, measured as for G1 (the most a run of the pictures takes), in turns:

| | G1 | here |
|---|---|---|
| the program itself, pictures 30 to 38 (every vehicle, car and person at once) | 2,000 to 2,023 MB | 1,844 to 1,898 MB |
| on the graphics card (which shares the laptop's memory), the same | 1,401 MB | 1,750 MB |
| the program itself, all the pictures | 2,023 MB | 1,899 MB |
| on the graphics card, all the pictures | 1,926 MB | 1,960 MB |

Standing still in winter the town takes 350 MB more on the graphics card: 96 MB of it are the pictures of the surfaces, the rest is what there is more of in the town. Going through all the pictures, and so through the seasons, the most either version takes is about the same.

- **Same picture, less work.** Before these were measured, the town's shader was made cheaper without changing what it draws. It asked every picture for its size before each look-up, which on this graphics card costs as much as the look-up (1.4 to 2.7 ms a frame); it worked out the raised edge of the snow on all trodden snow, where there is no edge (0.5 to 0.8 ms); and it worked out the light three times. Now the sizes come in its table, the edge is worked out only where there is one, and the light once. Before and after differ by at most 2 of 255 in sixteen places across the year and at night; in rain only the moving water differs, and by as much as two runs of the same shader do.
- **The whole town in one view** is where it shows most: its main pass went from 10 to 22 ms. Leaving out the relief, the windows and the snow's picture when the camera is that far out would save about 4 of those 22 ms and change the picture; it is not done. The owner said to leave detail as it is unless the game stutters in play.
- **Triangles.** In winter the town is 4.5 million triangles where G1 had 3.6 million, and 1,724 trees where G1 had 818 (3.5 million triangles if all were drawn; only those in front of the camera are).
- **Starting.** From the window opening to the first frame took 2.8 s with G1 and 3.0 s now. The pictures of the surfaces (15 of them, 96 MB on the graphics card) are made ready on other threads in about 3 s; until then the town is drawn in its plain colours.
- **A house's plan** is drawn the first time the house is cut away, on the spot: 0.13 ms for the middle one of 867, 5.9 ms for the slowest.
- **The files** add 16 MB to the download, on the phone and on Windows: 14 MB of surfaces and 3 MB of landmarks.

## Checks

**Tests.** `cargo test -p sim` passes 285 tests (one more, a timing print, is ignored as before), `cargo test -p net` 11, and the game's 47 (`cargo test -p northeast --lib`, which CI does not run). G1 had 267, 11 and 41. Among the new ones:
- each surface's pictures leave its colour alone (their mean is one), and they are the size the code says;
- the shader reads the table the game writes, field for field: a mismatch would leave the town undrawn;
- no two things on the ground lie at the same height, on a grid of points 0.4 m apart over the whole town (see below);
- the kerb runs round every block with the road on its left; nothing that belongs beside a road lies on it; a crossing is on one road only; nothing lies over anything in a bend; paving runs along its street;
- every trodden path goes round the houses to a street;
- a plan stays in its house and under its rooms, and the street stays out of the plans;
- one sees into every hole: of 192,619 looks in at windows and holes, none goes right through the house; a hole is as big as it says, and the rest of the building stays;
- fire comes out of a window; the rooms one can enter show from the street;
- everything faces outward; posts are spread from end to end; a line is cut where it is open;
- every shop's words have their place on the sheet of letters;
- the old town stands until the next season is drawn.

**The rules have not changed.** `cargo run --release -p sim --example world_hash` gives the same three fingerprints as G1: 89fb6fe76e2efee5, 82a4a9a334838bd9 and 9598e0e90023ea7c.

**Holes.** A test puts a hole in every third metre of each wall that a room one can enter has towards the street and the camera, on one floor or another, and draws them: 1,688 places, 9 of which fall in no wall of the outline. All the others are drawn, as 1,669 holes (where two touch they are one), 309 of them on balconies and at most 1.18 m from where the rules have them.

**The game.** The release build and the phone's way of building (`--no-default-features`) have no warnings. All 41 interior pictures, the combat and menu pictures and the eleven of `--shots` were taken, compared one by one with G1's side by side, and after the last change to the shader taken and looked at again.

## Mistakes found on the way

- **Two things at one height.** The ground is drawn in thin layers, and which layer a road or a lane got was its number modulo a few, so two that cross could get the same. Where that happened they fought for the pixels, and stripes ran over the ground. On a grid of points 0.4 m apart, 135,000 of them had two such faces. Strips that cross now get layers of their own, and a test goes over the whole town on a finer grid: 137 places of 9.8 million are left in winter and 78 in July, all of them inside sharp bends or where a slope meets the flat.
- **The street inside the houses.** The roads, the trees and the outlines of the houses come from two maps that do not quite agree. Snow banks, a lamp, a car and eight trees stood partly inside a house. Nobody saw it while a cut-away house was a blank; now its floor shows. The lamp stands outside its wall, the car and the trees are gone, and a test keeps the street out.
- **Rain out of a blue sky.** Picture 12, the river in July rain, had always been taken in full sun: the picture tool never told the sky what the weather was. The game itself always did. The first true picture showed what nobody had looked at before: pools lying all over the lawns, on the pavilion's floor and in the rooms of houses cut away. Grass takes the water now, and what has a roof over it stays dry.
- **White slivers on models.** `tools/models/build.py` left some pixels at the edges of its pictures bare. They are filled now.

## Pictures

In `docs/shots/rust-g2/`. The first seven are G1 on the left and this on the right, the same piece of the same picture of `--shots` at full size (the whole town made small):
- `01_central_street_noon`: a corner of Central Street.
- `03_housing_noon`: blocks of flats, their roofs and a crossing.
- `04_mother_square`: the Mother on her square.
- `05_river_and_far_bank`: the promenade, the boat house, a pavilion and the wheel.
- `06_whole_town`: all of it.
- `08_housing_night`: a street at night.
- `10_shop_boards_close`: shops from close by.

The rest are pictures of `--interior-shots`, made smaller:
- `09_april_thaw_street`: Central Street on 20 April.
- `12_july_rain_river`: the river front in July rain.
- `14_november_freeze_up`: the river freezing, 25 November.
- `17_neighbours`: houses cut away round where you stand, one of them down to its plan.
- `39_shelled_across_the_street`: a shelled front.
- `41_the_same_wall_lit`: the same wall at dusk.

`--interior-shots` takes 41 pictures now; the last three are new. `NORTHEAST_INTERIOR_ONLY=21,24,39` takes only the pictures it names.

## Not done

- **Fences and sheds** that would stop a person. The rules do not know them: you would walk through them, and a patrol would see you behind them. Everything in the yards is low or thin, and only for the eye, like the stalls and the landmarks.
- **A door that opens.** The stair doors and the shop doors are drawn shut.
- **Wet people and cars.** Rain darkens the town and not what moves in it.
- **The wire in summer.** Its posts stand at the edge of the ice, so from May to October they stand in the water at the foot of the wall.
- **Frames.** Most views take 2 to 5 ms a frame more than with G1, the whole town in one view 10 ms more (see above). Nothing has been thinned out for it.
- **Doors in a house that is cut away.** The stair door and the doors of the rooms one can enter stay upright, standing in the plan where its walls are cut off a hand high.
- **A real phone.** Nobody has looked at this on one yet.
