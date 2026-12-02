# L3, second part, receipt: phones, checkpoints, filtration and search waves

2 December 2026. Branch `claude/rust-heihe`. The owner said 先做 L3 後半. L3's first part (`docs/rust-l3a-receipt.md`) brought the sweep, the curfew, searches, hiding and detention. This part brings what made the occupation's weeks in Kherson, Mariupol and Melitopol what they were:
- what a search reads on your phone;
- what it reads on a man's body;
- checkpoints inside the town;
- the order to register, filtration and its slip;
- search waves through a neighbourhood, with a warning from the building's group, and reprisals.

## Where the numbers come from

As in the first part, every number is in `data/occupation.json`, with a `_src` naming its section of `docs/research/occupation.md` and a `_basis`:
- reported: the source gives it;
- derived: worked out from reported figures;
- play: the source gives the shape but not the number.

The new parts are `clean`, `phone`, `body_check`, `checkpoints`, `filtration` and `waves`, read through `crates/sim/src/occupation.rs`. The state they act on is `WorldSim::occ` (`occupation::Occupied`). It has `#[serde(default)]`, so saves from before this part still load.

## What changed

**The phone (occupation.md 1.2, 1.3).** You have one, and it holds what the night sent you:
- **The militia's messages.** Lao Zhou's messages and the midnight pick-up add 1 each, the SOS and the Hailan Street supplies 0.5, and raising the militia 2.
  - A search that reads them takes you 60% of the time (play) and adds 20 to what they know, tier 1 of the lists (2.2).
- **The building's group chat.** It fills over 30 days with neighbours cursing the occupiers and saying where the soldiers are.
  - Full, it takes you 15% of the time (a 16-year-old was detained over pro-Ukrainian channels) and adds 5.
- **A phone wiped clean** looks wiped for a week, and that is a flag too (1.3), 3%.

How often a search reads the phone depends on its kind:

| kind of search | the phone read |
|---|---|
| the sweep, a search wave | 50% |
| a patrol's stop | 30% |
| a checkpoint | 60% |
| a visit, filtration | 100% |

Filtration plugs it into a computer for 20 minutes (1.3).

You control it with two keys:
- **Backspace** deletes the messages and chats; you stay in the group.
- **0**, at home, leaves the phone there or takes it again.
  - Left at home, a stop in the street cannot read it, but out there the group's warnings do not reach you.
  - A search of your home while you are out can still read it.

Detention keeps the phone: after it you have none.

Over 300 seeded searches each (test `the_phone_gives_you_away_unless_wiped`), share shot or taken:

| | taken |
|---|---|
| search wave at home, the militia's messages on the phone | 31.7% |
| the same, wiped | 2.3% |
| stopped in the street, phone carried | 20.3% |
| stopped in the street, phone left at home | 1.0% |

**A man's body (1.3).** Handling a gun leaves oil on the fingers for a day. That means hiding it, taking it out, or firing it. Firing a gun or a heavy weapon leaves a bruise on the shoulder for a week. Men are examined:
- always at filtration;
- at 2 of 30 checkpoints (one man's count between Kherson and Vasylivka);
- less often elsewhere (play).

Marks found take a man half the time and add 15. At filtration a fresh bruise takes a man 52% of the time and a woman 1% (test `a_gun_leaves_marks_on_a_man`).

**Clean, each kind of search has its own odds.** The first part used the sweep's 8% for every search, so a patrol's stop was as bad as the sweep. Now a man with nothing on him is taken:

| kind of search | a clean man taken |
|---|---|
| the sweep, a visit | 8% (unchanged) |
| filtration | 3% |
| a patrol's stop | 1% |
| a checkpoint | 0.5% |
| a search wave | 0.2% (derived from Kherson's 0.1% a month) |

A woman's chance is the man's divided by 7.3, the ratio of men to women among the UN's detainees (2.3).

Any search now takes at most 8 of each kind of supply, however much you have: what a few men can carry off. Without this cap, the year-long test starved by May.

**Checkpoints (2.1, 6.11).** From 06:00 on 19 January three posts stand inside the town:
- 王肃街·邮政路口（江边）, on the riverfront;
- 海兰街·官渡路口（区政府）, by the district government;
- 文化街·邮政路口.

Each has staggered concrete blocks across the road, sandbags at the kerb, and three men.

**By day:**
- The men hold the post and work the line.
- Walk within 9 m and you are in it. You stand 5 to 45 minutes; at the riverfront post, the worst one, 1 to 4 hours (Kherson's island checkpoint). Then papers, pockets, the phone, and for some men the hands.
- Seen within 25 m going past without joining is noted (+5).
- The line is stood still in the street. At −25 °C a still body without a better coat loses about 1.2 °C an hour in this model. Below 35 °C you leave the line, so in January the riverfront post's longer lines cannot be stood out: you go round it, or come back later or warmer.

**In the curfew** there is no line, and the men shoot like any patrol.

**A post shot up** stays empty until 07:00 the next day.

Over 60 seeds (test `a_checkpoint_is_a_line_and_a_search`):
- 60 of 60 clean passes went through;
- the longest line at an ordinary post was 0.74 h, at the riverfront 2.25 h;
- 46 of 60 carrying a gun were shot or taken.

**Order No. 2, registration and filtration (2.1, 3.1).** At noon on 21 January the commandant's office orders every resident to register by 18:00 on 31 January, at the district government building (爱辉区人民政府). In Mariupol the filtration slip became the pass everyone needed.
- **The line.** E at its door, from 08:00 to 17:00, puts you in the line, which runs into the building's unheated hall.
  - It takes 4 to 12 hours in the first three days, then 1 to 4.
  - At five the office closes, and you keep your place for the next morning.
  - Leaving because of the cold keeps it too.
- **Filtration** is fingerprints, photographs, the phone read, and men examined. Pass it and you get the slip, shown on the HUD.

Over 30 seeds on a quiet morning (test `registering_at_the_office_gives_the_slip`), 30 came away with the slip, the longest after 4.2 hours.

The line was first put in the street. There, standing still at −25 °C, 19 of 30 left with their body below 35 °C before their turn, which is why it is in the hall now.

**After the deadline**, any search that finds you without the slip takes you to the office. You are held 1 to 3 days on the corridor floor, then filtered. In 40 seeds (test `after_the_deadline_no_slip_means_being_taken_to_filtration`), 39 came out with the slip after a day or more; the other was taken. With the slip, a patrol lets you go on.

**Search waves (1.2, 3.9, 6.4).** From the fourth morning, a wave starts about once a fortnight through each of three neighbourhoods:
- west of Guandu Road;
- between Guandu Road and Post Road;
- east of Post Road.

It goes along the street building by building, between 09:00 and 16:00. If the phone is at hand and you are in the group, it warns you 30 to 60 minutes before (Kherson residents warned each other over messengers). Boots on the stairs come ten minutes before. Everyone stands against the wall and is searched; a cache is found 30% of the time, and they take a quarter of the food.

**Reprisals.** Calling artillery on the radio, launching an FPV, firing at troops or raising the militia, once the assault is over, brings a wave with dogs within three days through the neighbourhood where you did it. The dogs find a cache 60% of the time. The Melitopol mayor said every resistance action was followed by detentions, and after flags were torn down troops searched with dogs.

Tests:
- `search_waves_come_with_the_groups_warning`: the group's warning came 0.83 h before, boots 0.08 h before, then the search. Without a phone, only the boots.
- `something_done_against_them_brings_a_wave_with_dogs`: firing at troops brings a wave with dogs. Without it, one wave every 14.5 days per neighbourhood over 400 mornings.

**Days at a glance (`crates/sim/src/routine.rs`)** now also stop for:
- Order No. 2;
- the deadline passing without the slip;
- the group's warning;
- boots on the stairs from a wave;
- having been searched.

**The client.**
- Backspace and 0 as above.
- The HUD's top right shows where the phone is, whether you have the slip, and the checkpoint ahead. While militia messages are on the phone it says so, with the key.
- The office door says the hours or the line.
- The menu's key list and the bottom key line have both keys.
- `--interior-shots` has `15_checkpoint_line`.

## Checked

- `cargo test -p sim`: 151 pass, 8 of them new, all in `survival`:
  - the phone gives you away unless wiped;
  - a checkpoint is a line and a search;
  - registering at the office gives the slip;
  - after the deadline, no slip means being taken to filtration;
  - search waves come with the group's warning;
  - something done against them brings a wave with dogs;
  - a gun leaves marks on a man;
  - a save from before the checkpoints still loads.

  The numbers they print are the ones quoted above. The test that runs a year at a glance now starts with the slip and no phone, so it measures the year and not the checkpoints. Without that, the group chat's detentions ended it in the spring.
- `cargo build -p northeast --release` builds. `--interior-shots` has a new picture, `docs/shots/rust-l3b/15_checkpoint_line.jpg`: 10:30 on 20 January, 12 m short of the post by the district government. It shows:
  - the three men across the crossing;
  - the sandbags at the kerb;
  - the HUD's 手机在身上（有民兵的消息，Backspace 删） · 前面是海兰街·官渡路口（区政府）检查站.

  The bottom key line first had ⌫ for Backspace, which the game's font does not have; it now reads 退格删手机.
- `days_bot`, 4 seeds per shelter, 20 days, three plans:
  - `hide`: the gun and the radio go behind the cupboard, and the phone is wiped;
  - `keep`: they stay on the player;
  - `register`: as `hide`, and once Order No. 2 is up it goes in the morning through the checkpoint by the district government into the office's line.

  The tables are in `docs/shots/rust-l3b/`. Each run ends at 07:00 on 6 February, or later if the player was being held then.

| plan | never taken | taken, came back | shot when searched | died in custody | died otherwise | got the slip |
|---|---|---|---|---|---|---|
| hide | 4 of 8 | 4 (3, 15, 38 and 110 days) | 0 | 0 | 0 | 0 |
| keep | 0 of 8 | 7 (5 to 109 days; two of them twice) | 1 | 0 | 0 | 0 |
| register | 4 of 8, one of whom died | 3 (2, 17 and 38 days) | 0 | 1 | 1 (pneumonia, 31 January) | 4 |

What the runs show:
- **Hiding still keeps most people out of the cells, but less than in the first part.** There, 7 of 8 were never taken in ten days. Over twenty days with waves, 4 of 8 were.
- **A wave can find the hiding place.** In the flat the hiding place is the gun behind the cupboard. In the flat's seed 0, traced with `DAYS_BOT_LOG=1`, a wave on 26 January found it, took it, and added 30 to what they know. Every later search's odds rise with that. The flats end the hide plan known (suspicion 15 to 42), against 0 to 15 in the basement. Three of four flats were taken at some point, against one of four basements.
- **The basement gets the slip; the flat mostly does not.**
  - **Basement.** Every run that was at home when the order came got the slip. A line of 4 to 12 hours does not fit between the morning and the office closing at five, so they went through the checkpoint two or three times, on different days.
  - **Flat.** Only one of four got the slip, and late. Three went within three days of the order (`DAYS_BOT_LOG=1 DAYS_BOT_SHELTER=home`, trace in `docs/shots/rust-l3b/register_home_trace.txt`). They got through the checkpoint and left the line unfinished, because the office closed or the cold in the hall drove them out. They kept their place, but never went back.
    - One died of pneumonia on 31 January.
    - One was taken on 1 February, when a wave found the gun behind the cupboard, and died in custody.
    - One was taken for two days and came back without the slip.
    - The fourth was taken in the sweep before the order and came back on 4 February, after the deadline. It got the slip two days later.
  - **Why the flat never went back.** The bot goes out only with the body above 36 °C. The flat's room stays between −10 and 9 °C, so the body is seldom that warm. A player would go back colder, and stand the hall's line at a greater risk of leaving it again.
- **Keeping the gun on you is worse.** Of 8, 7 were taken and 1 was shot where he stood, as in the first part.
- **The bot's first run caught one mistake of its own.** It left a man released from filtration standing at the office door, where he froze (see "Not done").

## Not done

- **The line and the checkpoint are not drawn as such.** The posts use the barricade models already in the game (concrete blocks, sandbags) and three standing soldiers; there is no line of people, and waiting in it is time passing.
- **`days_bot` does not walk to the office or back.** It is put at the checkpoint and the office door, and back at the stove after, so the streets in between are not played. Its first run also left a man released from filtration standing at the office's door, where he froze. Filtration lets you go at the office and you walk home; the bot now goes back to the stove, as it does after detention.
- **The phone is not replaced.** After detention you have none, and having no phone is not itself suspicious yet.
- **Women are never examined.** The sources describe men's bodies examined; whether women were, and for what, is not modelled.
- **Search waves keep one rate for the whole run.** A year sees two dozen at your home. How searches thin out, or come back, over months and years belongs to L5, with the research on long occupations.
- **The checkpoint's places and many shares are play**, because the sources give the shape but not a rate: what reading the phone, the marks, the group and a wiped phone do, how long the lines are, and where the posts stand.
