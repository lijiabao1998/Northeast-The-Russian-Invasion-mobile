# L4, first part, receipt: money and the market

2 December 2026. Branch `claude/rust-heihe`. The owner said 開始 L4. DESIGN.md's L4 is people and money: neighbours, informers, aid, cash and prices, the market. This first part is the money:
- cash in your pocket and savings behind your phone;
- a money changer between the two;
- prices on two tracks;
- the morning market back on its street;
- selling what you own;
- the occupier's hub, with water and aid;
- cash lost to searches and to detention.

The second part, neighbours and informers, comes next.

## Where the numbers come from

Every number is in `data/money.json`, with a `_src` naming its section of `docs/research/money.md` and a `_basis`:
- reported: the source gives it;
- derived: worked out from reported figures;
- play: the source gives the shape, or nothing, and the number was chosen for play.

A test fails if any number lacks a source or a basis, or still says DRAFT.

`docs/research/money.md` was written for this part by two research passes:
- **Part A, Heihe's own money:** prices in Heihe's shops and on its morning market, pay and savings, cash and phone payments in China, what happened to money and food in Chinese emergencies (Zhengzhou, Wuhan, Shanghai, Zhuozhou, Heihe's own lockdowns), and roubles and money changers in Heihe.
- **Part B, the occupied towns of Ukraine, 2022–2024:** aid, water, markets, the two currencies, cash and the dealers' commission, errands and stops, and shops reopening.

The state is in two new parts of the world, `WorldSim::purse` (`money::Purse`) and `WorldSim::market` (`money::Market`). Both have `#[serde(default)]`, so saves from before this part still load; the purse is dealt when they do. The rules are in `crates/sim/src/money.rs`.

## What changed

**The purse (money.md A2, A3).** You start with ¥300 in cash and ¥30,000 in the bank:
- **Cash.** A young urban adult keeps little; the HUD shows it as 现金 ¥.
- **The bank.** Heihe's deposits average about ¥128,500 a resident, pulled up by a few savers. ¥30,000 is ten months of the ¥3,009 urban monthly income.

**The bank is behind the phone (money.md B6.1, B6.2).** You cannot spend the bank's money at a stall; sellers take cash only. The only way to get it out is the money changer:
- You transfer to him from your phone, and he counts out cash less his cut.
- His cut grows as the banks go: 3% at first, 8% by day 10, 10% by day 30, 13% by day 75, 15% from day 150. The Ukrainian dealers took 1–5% while banks worked, 7–10% as they closed, and 10–15% from month 3, with spikes to 18–20%.
- He has ¥1,000 a day for you, ¥500 a transfer (play).
- No phone, or the phone left at home, means no transfer. Detention takes the phone, and with it the bank.

**Prices on two tracks (money.md B0, B4.3).** Each good follows one track, with a day's spread of ±12% on top:

| track | goods | day 10 | day 30 | day 90 | day 180 |
|---|---|---|---|---|---|
| packaged | tins and noodles, bottled water, hand warmers | 4× | 3.5× | 2.5× | 2× |
| local | potatoes and cabbage, rice | 1.5× | 1.4× | 1.1× | 1.1× |
| medicine | antibiotics, bandages | 2.1× | 3× | 4× | 4.7× |
| fuel | coal | 2.1× | 3× | 2.6× | 2× |

What the tracks rest on:
- **Packaged.** Packaged and imported goods cost 3–5× in the first month (Kherson; Enerhodar 5×), 2–3× by month 3, and about 2× from month 5.
- **Local.** Local produce was back near pre-war prices by months 5–8, and the spike faded fast where villages fed the town. In Heihe's winter, stored potatoes and cabbage stay cheap.
- **Medicine.** Drugs cost three to five times more by month 3, and pharmacies were the last to come back.

The prices before the war come from Heihe:

| good | unit | base price | from |
|---|---|---|---|
| potatoes and cabbage | one ration, 1,000 kcal | ¥4 | potatoes at ¥3.0 a kg |
| rice | 1 kg, three rations | ¥5.2 | Commerce Bureau |
| tins and noodles | one ration | ¥10 | noodles ¥3 a bag, luncheon meat ¥15 a tin |
| bottled water | 5 L | ¥10 | |
| coal | two 2 kg scoops | ¥3 | ¥750 a tonne |
| antibiotics | a box of amoxicillin | ¥19 | |

**The morning market (money.md A6a, B4.1, B4.4).** Heihe's real morning market (大早市) is held on 文化街, from 邮政路 east towards 公园路. That is where it comes back:
- **Where.** From the seventh day of the occupation, ten sellers stand on 文化街's south pavement, starting 40 m east of the 邮政路 crossing, 8 m apart. Kherson's stalls stood 5–10 m apart. The crossing is where L3b put a checkpoint.
- **Who.** Villagers selling potatoes and rice, traders with tins, water and hand warmers, coal, medicine from under the coat, the money changer, and a man who buys what you bring.
- **When.** 06:30 to 11:00. Heihe's winter market runs 05:00 to 08:00, but here it cannot start before the 06:00 end of curfew.
- **How you buy.** Each seller has one thing. E buys one unit for cash. The prompt shows today's price against the usual one, and what is left.
- **Stock.** It is drawn each morning from the run's seed, and sells out.

When the market opens, the building's group says so (or you hear it, if the group no longer reaches you).

**Selling what you own (money.md B4.5).** Six things worth selling sit in the cupboard at home:
- a gold ring;
- an old phone;
- a down coat;
- a watch;
- a drill;
- two bottles of baijiu.

E at the cupboard puts them in your pockets. The buyer pays 30% of what they cost new at first, and 20% from day 30. No source gives what anything fetched (play). E at the cupboard first gives the cupboard's stash, then the valuables, then what is hidden behind it.

**The hub (money.md B1, B3).** From day 3 the occupier hands out water and aid at the 工人文化宫, 08:00 to 16:00. The notice says so, with the tricolour over the door and a man with a camera:
- **Water.** 5 L once a week, after a line of 4–8 hours in the hall. That is Mariupol's ration from the water trucks, 5 litres a week a person, with queues of 4–8 hours. It is a ration, not a supply; snow and rain remain the water.
- **Aid.** A parcel of 4 rations once a week. It holds a pack of noodles, a can of condensed milk, a can of fish and a can of meat, Balakliia's set of about 4,000 kcal. The line takes 1–3 hours. Who gets it changes:
  - no papers for the first 45 days (Kherson in April);
  - from day 45, only with the registration slip from L3b (passport data and lists from months 2–3);
  - from day 135, nobody of working age (from months 4–5 the handout narrowed to pensioners, the disabled and large families).
- **The hall is not heated.** A line drives you out when the body falls to 35 °C, as at the office (L3b).

**Losing it (occupation.md 2.2, 2.4; money.md B7.1).**
- **Searches.** A search can take cash:

  | search | odds it takes cash | share it takes |
  |---|---|---|
  | the sweep, a visit, a wave (at home) | 50% | half |
  | a patrol's stop | 20% | 30% |
  | a checkpoint | 5% | 30% |

  On the street the odds come from research B's play model for stops: goods taken from a car in a fifth of stops in month 1, and a twentieth later (money.md B7.3). A patrol takes cash as often as in that model's first month. A checkpoint, a standing post with an officer, takes it as often as in the later months. A first draft took half the cash in 30% of patrol stops, and over a month of market trips the soldiers then took more than the bot spent.

  The search's message says how much.
- **Detention.** It takes all the cash and whatever you carry to sell.
- **A home searched while you are out** loses a third of the valuables still in the cupboard, the dearest first.
- All these odds and shares are play.

**Dressed for the street (living.md 6c; money.md A6a).** From the first morning of the occupation, going out costs 0.3 of the invasion night's cold (`body/dressed_out` in `data/living.json`):
- **Why.** L2 kept the night's rule harsher than the research on purpose: on the first evening you are out in whatever you had on. In the occupation's days that rule froze the market bot to 29–33 °C on a morning's errand. Every line then ended at once, the hub's aid line every time. But Heihe's market sellers stand three to five hours at −20 to −30 °C each winter (Tencent News 2020), and a clothed adult at −10 °C or warmer cools under 0.3 °C an hour (Tikuisis 1995).
- **What it costs now.** Out on the street, dressed, the body loses about 0.22 °C an hour at −10 °C and 0.37 at −25 °C, less in a coat. Four hours on the market at −25 °C cost about 1.5 °C.
- **What stays.** The invasion night keeps its rule. Rooms keep theirs (0 °C costs about −0.05 °C an hour), with one exception. Dressed, a room colder than about −5 °C costs no more than the street at the same temperature: an unheated hall at −20 °C had cost 0.51 °C an hour against the street's 0.32.
- **What it changes beyond L4.** L3's checkpoint and office lines are stood longer before the cold ends them.

**Days at a glance (routine.rs).** Passing days stop when the food at home will last three more days (`Stop::LowFood`, 家里的吃的只够几天了). Going out is played in real time, not passed at a glance. This is the order DESIGN.md set for errands: the patrols and checkpoints on the way are live.

**Finding the way (`crates/sim/src/route.rs`).** A grid over the playable land at 2 m, with the buildings solid, is searched with A*, then pulled straight where nothing stands in between. Two ways to walk a path:
- `route::walk` walks it in real time with the world live: the clock, the cold, patrols. It stands still when called to, edges past anything that holds it up for four seconds, and stops if you are taken.
- `route::go` walks to a place along the streets, keeping out of the checkpoints' sight where another street will do. A metre in sight (within their 25 m, plus 4 m) costs as much as 25 metres out of it. To the market's first stall that is 112 m instead of 108 m from home, and 322 m instead of 248 m from the basement shelter. When a checkpoint's men have you in sight all the same, it goes through the checkpoint, into its line, rather than round it: walking round in their sight is noted (L3b), and it adds up.

**A patrol that cannot reach you (a fix to L3).** When a patrol calls 站住 and you stand still, its men walk up to search you. If a door or a stair kept them from you, they stood outside for good. In one market run a patrol stood 5 m from the bot's door for four days. When the bot stepped out in the morning, it counted as moving away from where it had been told to stand, and the patrol shot it. Now, if they have not reached you within 45 seconds of play (`infantry_group/detain_s` in `data/russia/forces.json`), they come in all the same, and the search happens where you stand. A test holds this: a patrol at the door of a home whose occupant stands by the stove.

**A patrol that sees you at home (a second fix to L3).** With that fixed, a patrol passing the home bot's window saw it by the stove, called 站住, came in and searched it, about every two hours: 89 searches in one month's run, each with its odds of taking cash. In the occupation's days that is not what the sources describe: homes were searched in the sweeps of the first days, on visits and in the search waves (occupation.md 2.2, 2.4), all of which L3 already has. Now, from the first morning of the occupation, a street patrol that glimpses someone indoors without a rifle in hand lets them be for a minute and walks on. Out on the street, and on the invasion night, nothing changes; a rifle in hand still brings them in shooting. A second test holds this: over a minute, a patrol that has the occupant by the stove in sight never calls, never comes in, and searches nobody.

**On screen.**
- The sellers stand on the pavement behind folding tables while the market trades.
- The HUD's first line has 现金 ¥.
- The passing-days screen has 现金 and 卡里.
- `--interior-shots` has a new picture, `16_morning_market`.

**Tools.** `cargo run --release -p sim --bin places_report` lists every building you can enter and every checkpoint, with where its door is. `days_bot` has a fourth plan, `market` (below).

## Checked

**Tests.** `cargo test -p sim` passes 167 tests, 16 of them new:
- eleven for the money: every number has a source and a basis; the two tracks; the market's day, place and cash; the changer, his cut and the phone; the hub's water and aid and who gets them; selling; what detention and soldiers take; an old save is dealt a purse;
- two for finding the way: home to the office and the shelter, and keeping out of the checkpoints' sight;
- one for passing days stopping when the food runs low;
- two for the fixes to L3's patrols. Both fail with their fix switched off.

**The game.** `cargo build -p northeast --release` builds. `--interior-shots` makes `16_morning_market` (`docs/shots/rust-l4a/16_morning_market.jpg`).

**A month of market mornings.** `DAYS_BOT_LOG=1 days_bot 4 30 market` played four seeds from each shelter for 30 mornings. Each seed goes to the market whenever food, coal or hand warmers run short, and to the hub for aid and water. The table is in `docs/shots/rust-l4a/days_bot_market.md`.
- **Trips.** 40 trips. 38 came back; 2 ended in detention; none ran into the curfew. They bought 385 rations, and the hub gave 3 parcels and 1 water ration.
- **Two seeds hardly went.** Basement seed 0 was taken on day 3 and held 38 days. Basement seed 1 went once.
- **One died.** Home seed 2 died of pneumonia on day 29, the cold flat's illness from L2.
- **Searches at home.** Home seed 3 was searched 23 times, down from 89 before the second fix. The searches at home that remain are L3's sweeps, visits and search waves.

What the month showed:
- **The soldiers take about as much as you spend.** Home seed 1 spent ¥4,631 at the market and lost ¥4,248 to searches and detention. Cash cannot be hidden yet (below).
- **Patrols stop walkers often on the home's side of town.** Home seed 1 was stopped 32 times on 13 trips, up to five times on one. Home seed 3 was stopped 18 times on 10 trips. From the basement it was two stops every three trips. Stops add to suspicion: home seed 1's reached 20 by its 23rd morning, and that day it was taken from home and held 44 days.
- **Detention takes the bank with the phone.** Home seed 3 came back from its first detention without its phone. Its ¥30,000 was out of reach. From 12 February it went to the market each morning with ¥36 to ¥52 and came home with nothing to eat.
- **The hub's lines are stood when the body is warm.** The aid line was stood in every attempt: 1.1 to 2.5 hours in a hall at −12 to −17 °C, the body falling about half a degree. The water line was stood once in three attempts (5.9 hours). The other two ended in the cold. In a January this hard, snow is the water.

## Not done

- **Neighbours and informers** are L4's second part.
- **Roubles.** Prices are in yuan only. The rouble and a street rate that moves with the war's news (money.md B5) come with the occupier's money and papers in L5.
- **The network cut.** When the network goes, the changer cannot take a transfer and the bank is gone for everyone (money.md A4a). That is L5's.
- **The occupier's money.** The 10,000-rouble one-off payment, benefits and jobs (money.md B6.3) need the papers ladder of L5.
- **No haggling, no credit, no barter.** A stall sells at its price for cash. Shop credit (赊账) and barter appear in the sources (money.md A4f, B4.5).
- **One seller per good, and no shops.** Seized supermarkets reopening under new names (money.md B8) are for later.
- **Aid leaves no trace in your file.** Every application went into the occupier's files (money.md B1.7), but no source shows harm coming from it. It is not modelled yet.
- **A cold flat still costs the lines.** At home in an unheated flat the body settles near 35.3 °C (L2's indoor rule), just above the 35 °C at which a line ends. Someone who lives in a cold flat can hardly stand the hub's lines, warm clothes or not. Whether L2's indoor rule is too harsh is a question for L2's numbers, not changed here.
- **Cash cannot be hidden.** The gun and the radio go into the cupboard's hiding place; cash does not. A search at home takes half the cash in the pocket half the time, so a month of market trips loses about as much as it spends. Hiding cash at home is the next thing the money needs.
- **No new phone.** Detention keeps the phone, and with it the only way to the bank. Getting another phone or SIM under the occupation is not modelled.
- **How often patrols stop a walker is L3's.** Near the home a trip is stopped two or three times. After a search a patrol leaves you be for one minute of play (`calm_after_search_s` in `data/russia/forces.json`), about 15 minutes of the game's clock, so a patrol whose round passes the market can stop the same shopper again. Whether a patrol remembers whom it has searched is a question for L3.
- **What a stop costs is play.** The odds that a stop takes cash follow research B's model for cars (money.md B7.3), which is itself fitted to a base rate rather than counted. They do not yet fall after the first month as that model's do. How often patrols stop a walker is L3's.
