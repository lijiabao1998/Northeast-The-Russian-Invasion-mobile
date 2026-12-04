# L4, second part, receipt: neighbours and informers

3 December 2026. Branch `claude/rust-heihe`. The owner said 開始 L4 後半. DESIGN.md's line for it: named neighbours who can warn you that soldiers are on the street, share water and heat, need help (the elderly die first in the cold), get taken, or report you; empty flats and people known for helping draw visits. This part puts people in the flats above yours:
- who they are, dealt from the run's seed by Heilongjiang's census;
- their food and heat, and the old dying in the cold;
- knocks for help, and what you give;
- trust: warnings, food shared, being told who reported you;
- informers and what they report, the empty flat, the unit head's list;
- the building's men taken in searches, and neighbours back from detention;
- their things, which are theirs while they live.

## Where the numbers come from

Every number is in `data/people.json`, with a `_src` naming its section of `docs/research/people.md` (or of `living.md`, `money.md`, `occupation.md`) and a `_basis`:
- reported: the source gives it;
- derived: worked out from reported figures;
- play: the source gives the shape, or nothing, and the number was chosen for play.

A test fails if any number lacks a source or a basis, or still says DRAFT.

Of the 68 numbers, 2 are reported, 13 derived and 53 play. That is the state of the evidence, not a shortcut. Neither research pass found a count, anywhere, of:
- informers as a share of residents;
- detentions that began with a neighbour's report (1 of 65 documented cases names one, which is a floor);
- rewards actually paid;
- old people who died alone in a cold flat.

The derived numbers carry the household mix, the background death rate of the old, the rate at which people are taken outside the searches, the empty flat's odds, and the day the list is asked for.

`docs/research/people.md` was written for this part by two research passes:
- **Part A, Heihe and China:**
  - who lives in a Heihe walk-up (the 2010 and 2020 censuses: household sizes, old people alone, storeys, lifts, year built, ownership);
  - empty flats and the winter birds who go to Hainan;
  - residents' committees, grid workers, building heads and building WeChat groups;
  - Heihe's own lockdowns;
  - the rewards for reporting border crossers and neighbours (Heihe and Heilongjiang 2020–2022, and the COVID years);
  - Manchukuo's 保甲;
  - neighbours helping, and trust surveys.
- **Part B, the occupied towns of Ukraine, 2022–2026:**
  - who informed, through what channels, and why;
  - what a report led to;
  - building heads, lists, censuses, and empty and "ownerless" flats;
  - neighbours helping, and old people in the cold;
  - fear and trust;
  - people taken from a building.

The state is a new part of the world, `WorldSim::people` (`people::People`), with `#[serde(default)]`. Saves from before this part still load, and the stairwell is dealt on their first tick, the same as it would have been from the seed. The rules are in `crates/sim/src/people.rs`.

## What changed

**The stairwell (people.md A1c–A1f).** Two flats a landing on each floor above yours (one stairwell of a walk-up; Heilongjiang's commonest home is a 6–7 storey block with no lift, built 1980–1999). With the home building's 3–5 floors that is 4 to 8 flats. Each is dealt from the seed:

| household | share of flats | from |
|---|---|---|
| empty | 20% | about 17% empty all year (national urban vacancy 21%; 18% of Heihe's registered people live elsewhere) and a flat or two shut for the winter, the owners in Hainan |
| family (three or more) | 25.8% | 32.3% of Heilongjiang city households, × the 80% of flats lived in |
| couple | 23.8% | 35.3% two-person households, less old couples |
| one person | 20.6% | 32.4% one-person households, less old people alone |
| old person alone (65+) | 5.4% | 6.7% of households (2020 census table 5-5a) |
| old couple alone | 4.5% | 5.6% of households |

- Each flat has a surname not used elsewhere in the stairwell, and a name to go with its household: 王奶奶 or 王大爷 alone, 李大爷老两口, 张姐一家, 刘哥两口子, 小赵, with 单元长 in front for the unit head.
- **Stance.**
  - One household in twenty reports to the occupier. Both research parts suggest this; it is shaped by the 16% of Chinese who distrust their neighbourhood and the 4–5% of Ukrainian council staff and teachers who went over.
  - 16% are helpers: the 15.8% of Chinese who trust their neighbourhood completely (World Values Survey 2018).
  - The rest keep quiet.
- **The unit head.** One household is the unit head (单元长), who keeps the stairwell's file on every flat (A2b): an old household if there is one, else the lowest flat lived in.

**Food and heat, and the old in the cold (living.md 6b–6d, people.md B4.3).** Each flat holds days of food and days of fuel. The old hold less: 4–12 days of food and 2–8 of fuel, against 5–15 and 6–14. Each morning:
- **Using it up.** A day of each is used. A day with less than a day left is a day without.
- **More comes in.** Households that can go out find more about once in five days; the old, about once in twenty (aid reached pensioners weekly at best).
- **The cold.** A flat with no heat settles at outdoor + 3 K (living.md 3c). Below 5 °C, the threshold Public Health England gives for high hypothermia risk, it is cold.
- **The old in the cold.** After 2 days without heat the risk of dying rises by 4% a day, to at most 25% a day (play: no source counts these deaths). In a Heihe January, an old neighbour with no fuel dies within one to two weeks unless someone helps.
- **The background rate.** On top of that, the old die at 2.6% a month (0.0009 a day) of everything a broken city does: medicine run out, falls, sickness. This is derived from Mariupol's excess deaths spread over the 35–40% who were old, and matches the Yahidne basement's 2.9%.
- **Looking in.** Talking to them within the last three days halves the background rate (play).
- **Hunger.** The old starve after 40 days without food, the low end of living.md's 40–60.
- **Found.** The dead are found by the stairwell after 5 days, unless you go up first (in Japan 29% of people who die alone are found after more than eight days).

**Knocks, and what you give.**
- **They ask.** By day (09:00–18:00), a neighbour who is short comes down and knocks: 「王奶奶下楼来敲门：家里没吃的了，能不能匀一点？（上 2 楼找她，按 E）」.
  - An old household with under a day of fuel in a cold flat asks for coal first: the cold kills in a week or two, hunger in forty days.
  - Otherwise anyone with under two days of food asks for food.
  - The old ask anyone; others only once they trust you a little.
- **You give.** Go up, and E by their door gives a ration (half a day: 1,000 kcal against 2,100) or two units of coal (8.2 hours of fire, about a day). Without anything to give, E talks.
- **The days stop.** The days passing at a glance stop for a knock (`Stop::Knock`) and for news in the stairwell (`Stop::Neighbour`).

**Trust.** Each neighbour's trust in you starts low (quiet 0.15, informer 0.1, helper 0.4; under occupation neighbours "refrained from discussing anything among themselves", B5.1). It rises 0.15 for each help and 0.03 for the first talk of a day. With trust they do more:
- **Warnings (0.35, B4.4).** When a search wave is half an hour from the building, or men are on their way to your door, one who trusts you comes down and warns you, 40% of the time (Part B suggests 30–50%).
- **Food shared (0.5, B4.1).** When yours runs out, they bring something to eat, if they keep three days for themselves: 60% a day, the share of neutral households that help when asked.
- **Who reported you (0.6, B5.4).** When an informer reports you, one who trusts you this much knocks and says who it was.
- **After their detention.** A neighbour back from detention trusts half as much.
- **After yours.** When you come back from detention, everyone but the helpers trusts you half as much: release came after signing, or naming someone.

**Informers (people.md A3, B1, B2).** What the stairwell sees of you is held until the next morning:
- nights out in the curfew within 40 m of the door;
- shots in or by the building;
- help given about the building (noticed after three times; volunteers were 57% of the documented abductions of active citizens);
- no registration slip after the deadline.

Each informer at home tells each thing with 25% odds (play: no source counts it), or a third of that if you have helped them. What no one tells is let go. A report adds suspicion on L3's scale (curfew 8, shots 15, helping 5, unregistered 10), and the visits and searches that follow are L3's.

**The empty flat (B3).** If your flat has stood empty for three days, an informer reports it at 2.3% a day: even odds within a month, as Part B suggests (a resident's report "usually" starts Mariupol's ownerless-property process). Soldiers then go through it as a visit, and what is hidden may be found at the search's odds.

**The men in the stairwell (B1.3, B2.2).** Each man is weighed by the informers once. If one tells, he is visited, and the visit takes him at the sweep's odds (8%).

**The list (B3.1, A2b).** On the 30th morning the occupier asks the unit head for the stairwell's list: who lives where, how many, which flats have men. Melitopol's commandant called in the co-op heads about a month in. The unit head hands it over at even odds, or 30% if a helper. Once it is handed over:
- a man of fighting age in your flat gains 5 suspicion;
- searches of the building take its men 1.5 times as often.

**Taken (B6).** Outside the searches, men are taken at 0.18% a month and others at 0.024%. This comes from Melitopol's 0.1% of residents a month, 88% of them men. When the sweep or a search wave reaches your building, each man in it is taken at the odds you face (`inspection/man_taken_p`, `clean/wave_man_p`). A man taken leaves his household behind. Someone alone is taken from it, and comes back after L3's detention lengths, or does not. Some of those who come back signed, and report from then on (`detention/cooperate_p`).

**Their things.** On a floor someone lives on, the cupboards are theirs: E says 「王奶奶的东西，人还住在这儿」 and takes nothing. When they are taken away or dead, or the flat is empty, the floor is yours to search as before.

**On screen.** Each neighbour at home stands in their flat on their floor, a civilian figure turned towards the stairs, drawn in the cutaway when you are on that floor. Prompts say who they are and what they need. `--interior-shots` adds `17_neighbours`: 11:20 on 27 January, the eleventh day, one floor up, by a neighbour who has run out of food. It picks an old household if that floor has one; the shot's stairwell has a couple there, 陈姐两口子.

**The bot.** `DAYS_BOT_HELP=1` goes up to a neighbour who has knocked and gives a ration or coal, if it keeps three rations and six units of coal for itself. The table has three new columns: neighbours at home / dead / taken; knocks / warnings / reports (with the suspicion reports added); given / received. `DAYS_BOT_LOG=1` prints each change in the stairwell.

## Checked

**Tests.** `cargo test -p sim` passes 179 tests, 12 of them new, for the neighbours:
- the stairwell is dealt from the seed, with one unit head wherever anyone lives, an old household if there is one;
- an old neighbour alone in the cold dies unless someone brings heat (8 or more of 10 without help, at most 1 with it);
- an old neighbour with no fuel asks for coal before food;
- a neighbour who trusts you warns of a search on its way, at the warning's odds over 24 seeds; quiet households and informers never do;
- an informer reports a flat left empty, and soldiers go through it;
- nights out in the curfew by the door are told at the informers' odds over 60 seeds, and less by an informer you have helped;
- each man in the stairwell is weighed by the informers once;
- E by a neighbour in need gives them a ration;
- a neighbour at the door stops the days passing;
- a search of the building takes its men at the odds you face;
- an old save is dealt its neighbours;
- every number in the table has a source and a basis.

**The game.** `cargo build -p northeast --release` builds. `--interior-shots` makes `17_neighbours` (`docs/shots/rust-l4b/17_neighbours.jpg`).

**A month in the stairwell.** `DAYS_BOT_SHELTER=home DAYS_BOT_LOG=1 days_bot 4 30 market` played four seeds from home for 30 mornings, once as before and once with `DAYS_BOT_HELP=1`. The tables are `docs/shots/rust-l4b/days_bot_market.md` and `days_bot_market_help.md`.
- **Knocks.** Two of the four stairwells had an old unit head who ran short. Seed 0's old Suns knocked 5 times from 23 January; seed 1's Granny Xu knocked 6 times from 27 January. Seeds 2 and 3 had no knocks in the month.
- **Help.** With help on, the bot took the Suns two units of coal on three days running (25 to 27 January). They kept a day of heat each time, and their trust went from 0.30 to 0.60. The Suns were alive at the end of both runs.
- **Granny Xu.** The bot took her two units of coal on 31 January. The next day it had six left, what it keeps for itself, and gave nothing. She died on 2 February, and the stairwell found her on the 7th. Without help she died the same day. Two units of coal are a day of heat; an old neighbour with no fuel needs them every day, and the bot's coal did not stretch to two flats.
- **Coal first.** That rule came from the first run. There Granny Xu asked for food, was given two rations, and died of the cold on the same day. Old neighbours in a cold flat now ask for coal first, and a test holds it.
- **Taken.** In three of the four stairwells a man was taken, each in a search of the building.
- **No warnings, no reports at home.** In the month at home no neighbour warned and no informer told anything. Only the Suns came to trust the bot past 0.35, after its gifts, and the next morning the bot was taken on its way to the market. With one household in twenty an informer and four to eight flats, most stairwells have none.
- **Seed 1 parts after the gift.** One gift changes the rolls that follow. Without help the bot was taken on 9 February and held 44 days; with help, on 7 February and held 102 days (L3's long tail: one detention in five is 31 to 120 days).
- **The basement, from the first run.** The first run played both shelters on a build from before the coal-first rule; its table is `docs/shots/rust-l4b/days_bot_market_help_both_shelters.md`. In basement seed 2's stairwell an informer reported the empty flat on 24 January, the seventh morning, and soldiers went through it. On 16 February the unit head handed the list over, and the bot, a man of fighting age, gained 5 suspicion.

What the month showed: the old knock and die in the cold within days of running out, and one player's coal keeps one flat warm, not two. Informers are few, so their reports land late or not at all within a month; the flat left empty is the one they found.

## Not done

- **Sharing heat.** DESIGN.md has neighbours share water and heat. They share food when yours runs out, but nobody takes you in for the night when your flat is cold (Part A suggests 15% of neutral households and half of friendly ones would). The room temperature and the body would have to follow you upstairs. Water is not shared either.
- **Ownerless flats.** In Mariupol a flat reported empty was listed within 10 days, its owner had 30 days to appear with a Russian passport, and after three months a court could hand it to the city (people.md B3.4). That needs L5's passport ladder. Here an empty flat that is reported is searched, nothing more.
- **Censuses and collective fines.** The occupier's armed door-to-door censuses before each "vote" (B3.2) and a revived 保甲, with fines for a stairwell when one of its households breaks a rule (A3d), are L5's.
- **Rewards do not change who reports.** Part A suggests twice as many informers when the reward is a month's income or more (Heihe's notices paid 300 to 50,000 yuan). Nobody in the game offers a reward yet.
- **Neighbours stay in their flats.** They stand by their doors on their floors. They do not go out, queue at the hub or walk to the market; more food and fuel coming in is a roll. You cannot hide a neighbour's man from a search, or bury the dead.
- **One stairwell.** Only the flats above yours have people. The other stairwells of the building and the other buildings do not.
- **No building group.** The stairwell's WeChat group (A2b), the place where warnings and exposure both happened (B4.4), is not on your phone. When the occupier reads phones (L3b) it does not read the building group.
