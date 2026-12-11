# Blast and fire: thresholds, fills, burning flats

Research for 東北：俄羅斯入侵 (long-term survival), for the same layer as [`destruction.md`](destruction.md): what a blast does to the old brick block and the people in it, how much explosive the Russian munitions carry, and how a flat burns when no one comes to put it out. Compiled 2026-12-11. `destruction.md` is final and is not changed here: this file adds the figures it does not carry, and its last part lists figures in `destruction.md` that this research would change ("Corrections to destruction.md"). Rows that already stand in `destruction.md` with the same value are not repeated; they are cited by section ("destruction.md 4a").

Purpose: game balance. Everything here is about observed effects: pressures, distances, damage states, injury thresholds, times. Nothing here describes how to make, place or improve an explosive charge or a weapon.

## How to read this file

Every number has one tag:

- **R**: the source gives it.
- **D**: derived here. The working is shown.
- **P**: no source found, or the source gives only the shape. A suggestion for play.

A **†** after a link means the page was not read in full: only a search snippet, an abstract, or a page that refused the fetch. Pages without † were opened and read; PDFs were read from their text layer, so wording is paraphrase. Units: 1 psi = 6.895 kPa, 1 ft = 0.305 m, 1 ft/s = 0.305 m/s, 1 kgf/cm² = 98.1 kPa.

Working used throughout:

- **Distance for a pressure.** R = Z · W^⅓ (W in kg of TNT), with Z from the Kinney–Graham free-air curve quoted in destruction.md 4c ([formula](https://www.dlubal.com/en/support-and-learning/support/formulas/000875)), solved numerically. Z (m/kg^⅓): 1 kPa 84; 5 kPa 17.8; 7 kPa 13.3; 22 kPa 5.88; 28 kPa 5.12; 35 kPa 4.54; 70 kPa 3.23; 80 kPa 3.04; 180 kPa 2.13; 330 kPa 1.64; 1.38 MPa 0.86; 2.76 MPa 0.61. Checks: Z = 5 gives 29 kPa, Z = 10 gives 10 kPa.
- **Reflection** off a wall facing the blast, as destruction.md 4a: Pr/Ps = 2(7P0 + 4Ps)/(7P0 + Ps). Extra values: 22 kPa 2.2×; 83 kPa 2.6×; 200 kPa 3.3×; 330 kPa 3.9×; 690 kPa 5.0×.
- **Casing and ground.** Fisher's factor f = 0.2 + 0.8/(1 + M/C), M = case mass, C = fill mass ([Hutchinson, CEJEM](https://yadda.icm.edu.pl/baztech/element/bwmeta1.element.baztech-article-BAT1-0038-0006/c/httpwww_wydawnictwa_ipo_waw_plcejem2-2010fullhutchinson.pdf)†). A burst on the ground counts as about 1.8–2 × W (commonly quoted, not found in a source read here). A cased munition bursting on the ground: distances × (2f)^⅓.

---

## 1. Blast on buildings

| Quantity | Value | Tag | Source |
|---|---|---|---|
| Generic damage table (large charges) | 1 kPa typical glass failure; 2 kPa some damage to ceilings; 3 kPa limited minor structural damage; 7 kPa houses partly demolished, uninhabitable; 15 kPa roofs and walls of houses partly collapse; 50 kPa steel-girder framed buildings collapse; 70 kPa all unreinforced buildings destroyed | R | [Mercx, Weerheijm, Verhagen (TNO), IChemE SS124, Table 1](https://www.icheme.org/media/11988/xi-paper-17.pdf) |
| Why the tables mislead for small charges | built from bomb attacks, huge HE tests and nuclear tests, then reused for every kind of explosion; they ignore the wave's duration. On a pressure–impulse diagram, for short pulses "the pressure can increase without causing more damage" | R | same, pp. 256–258 |
| The UK wartime bomb-damage relation | R = K · W^⅓ / [1 + (3175/W)²]^⅙ (W in kg); it was meant for bombs whose explosive is about half the total weight, so about half the energy went into the fragments. The K values were not in the copy read | R | same, eq. (1) |
| What that relation implies for small charges | for the same damage class, radii shrink faster than W^⅓ as charges get smaller: the extra factor [1 + (3175/W)²]^(−⅙) is 0.67 at 1 t, 0.43 at 250 kg, 0.12 at 5 kg, 0.03 at 0.11 kg | D | from the relation above; K cancels when comparing charges |
| When pressure alone decides | Glasstone's wall and glass failure pressures hold for elements that vibrate with periods up to about 0.05 s, under a long wave. Brittle elements show little difference between the pressure for no damage and for complete failure | R | [Glasstone and Dolan 1977, ch. 5, §5.145](https://fourmilab.ch/etexts/www/effects/eonw_5.pdf) |
| Walls with windows | damage to a wall panel depends on the net load; if its windows fail early, the pressure equalises on both sides and the load drops considerably | R | same |
| Other wall elements | corrugated asbestos siding shatters at 7–14 kPa; corrugated steel or aluminium panels buckle at 7–14 kPa; standard wood siding: a whole panel is blown in at 7–14 kPa; unreinforced concrete or cinder-block panels 200–300 mm shatter at 10–38 kPa | R (the scanned table's columns are misaligned; values matched by order) | same, Table 5.145 |
| FEMA 426, other rows | minor damage to some buildings 3.4–7.6 kPa; metal panels buckle 7.6–12 kPa; steel-frame building seriously damaged 28–48 kPa; wood frame collapses above 34 kPa; total destruction of most buildings 69–83 kPa (a general row, not one for reinforced concrete) | R (the text layer shifts the table by one row; mapped by order) | [FEMA 426 ch. 4, Table 4-3](https://www.fema.gov/pdf/plan/prevent/rms/426/fema426_ch4.pdf) |
| How buildings carry a blast | the load lasts milliseconds; the building's own mass resists because the load is gone before the mass moves; damage is worst on the face toward the blast, but in a town reflections off nearby buildings raise damage on the far side | R | same, §4.1 |
| Cinder-block panel, US Army | an unreinforced panel shatters at 10.1–20.2 kPa | R | [FM 8-9, part I ch. 4](https://nuke.fas.org/guide/usa/doctrine/dod/fm8-9/1ch4.htm) |
| Russian civil defence, brick buildings of 1–2 storeys (nuclear wave) | weak / medium / strong damage at 10–15 / 15–25 / 25–34 kPa (0.10–0.15 / 0.15–0.25 / 0.25–0.35 kgf/cm²) | R | [TPU exercise 4, Table 3](https://portal.tpu.ru/SHARED/s/SVETANAZ/academics/Tab5/%D0%BF%D1%80%204.pdf) |
| Where the 1.66 comes from | the worked example is a FAB-250 bomb (62 kg tritonal, K_eff 1.53) bursting 15 m from a workshop: the explosive pressure (141 kPa) is divided by 1.66 before the nuclear damage table is read | R | same, worked example §1.2 |
| Soviet TNT factors | TNT 1.0; tetryl 1.12; RDX 1.3; PETN 1.39; tritonal 1.53 | R | same, Table 1 |
| Soviet surface-burst formula | ΔP = 1.06/R̄ + 4.3/R̄² + 14/R̄³ kgf/cm², with R̄ = R / (1.12 · ∛(C · K_eff)) | R | same |
| Where glass starts to break, by author | ANSI 0.4 kPa; Clancey (small windows) 0.7 kPa; Kinney and Graham 1–1.5 kPa; Glasstone 3.5–7 kPa; Fletcher: 50% somewhere between 0.6 and 6 kPa | R | [Gi, Brown, Aftosmis 2018](https://arxiv.org/pdf/1802.07299) |
| Ordinary windows of 0.5–1.5 m² | 0.01–0.7% broken at 0.2 kPa; 0.4–7% at 0.5 kPa; 25–60% at 3 kPa. A 6 mm pane needs about 4× the pressure of a 2 mm pane | R | same |
| Chelyabinsk 2013 | about 20% of windows broke at an estimated 1.6–2.6 kPa | R | same |

**How sure.** The tables are primary, but nearly all of them come from long waves (nuclear tests or charges of tonnes). The TNO paper and Glasstone both say short pulses need more pressure for the same damage; the TPU factor of 1.66 was worked for a 62 kg bomb fill, and no source gives the factor for a grenade or a shell. The wartime relation shows the direction (radii shrink much faster than W^⅓ for small charges) but without its K values it cannot set a number.

Looked for and not found: the K values of the wartime relation; DDESB and UFC 3-340-02 tables (DENIX and DTIC refused or timed out); measured failure pressures for interior doors, plasterboard and 120 mm brick partitions; any Russian table broken down by building element.

---

## 2. Blast on people

| Quantity | Value | Tag | Source |
|---|---|---|---|
| What Glasstone's body table is for | fast-rising pulses lasting 0.1 s or more; the pressure is the "effective" one, which for a person against a wall is the reflected pressure (the most hazardous place to stand); a few feet from the wall the direct injury is less but the throw is worse | R | [Glasstone and Dolan, ch. 12, §12.35, §12.38](https://fourmilab.ch/etexts/www/effects/eonw_12.pdf) |
| How long a wave must last to count fully | longer waves hurt more up to several tens to a few hundred milliseconds; beyond that only the peak matters | R | same, §12.36 |
| Short pulses from small charges | with positive phases under about 1 ms, deaths would need 200–400 psi (1.4–2.8 MPa) or more, against roughly 50 (or less) to 100 psi for nuclear waves lasting about a second | R | same, §12.37 |
| Short-pulse factor | about 4× the long-wave pressure (200 ÷ 50 and 400 ÷ 100) | D | same |
| Lethality, long wave | near 100% at 92 psi (634 kPa) | R | same, Table 12.38 |
| Eardrums, more of Glasstone | 50% at 30–35 psi (207–241 kPa) for people under 20; ruptures recorded from 5 psi up to 40–50 psi; based on limited data | R | same, §12.38 |
| US Army medical manual | eardrum threshold about 22 kPa, 50% at 90–130 kPa; lung threshold about 68.9 kPa for an unreflected wave; as little as 193 kPa can kill, people have survived 262 kPa; serious injury from debris and being thrown likely at about 20.3 kPa | R | [FM 8-9, part I ch. 4](https://nuke.fas.org/guide/usa/doctrine/dod/fm8-9/1ch4.htm) |
| US Navy security handbook | eardrum threshold about 3.2 psi (22 kPa), 50% at 13–19 psi (90–131 kPa); lung threshold about 10 psi (69 kPa); serious indirect injury likely at 3 psi (21 kPa); above 10 psi direct blast injuries are a very small share of casualties because indirect ones dominate | R | [MIL-HDBK-1013/14, App. D](https://navalfacilities.tpub.com/1013_14/1013_140120.htm) |
| Nuclear-effects manual | eardrum 1% at 3.4 psi (23 kPa), 50% at 16 psi (110 kPa) | R† | [DNA-EM-1, 1978](https://archive.org/download/DnaEm1CapabilitiesOfNuclearWeapons/ADA955394%20Capabilities%20of%20nuclear%20weapons%20DNA-EM-1%20revised%201978%20Personnel%20Casualties%20including%20WWII%20British%20data%20for%20duck%20and%20cover%20in%20houses.pdf)† |
| Sheep exposed to explosive charges | lethality threshold 100–120 psi (690–830 kPa); 50% at 130–180 psi (0.9–1.2 MPa) | R† | [OSTI report](https://www.osti.gov/scitech/servlets/purl/4401967)† |
| Being thrown, more detail | at 5.3 psi a standing dummy with its back to the blast reached its top speed, about 21 ft/s (6.4 m/s), after 9 ft (2.7 m) within 0.5 s. At 6.6 psi (46 kPa) in a dusty, non-ideal wave a standing dummy went about 250 ft (76 m) and a prone one over 125 ft (38 m) | R | Glasstone §12.44 |
| Striking a hard surface | casualties 1% at 8 ft/s (2.4 m/s), 50% at 22 ft/s (6.7 m/s). Whole body: mostly safe 10 ft/s (3 m/s), deaths begin 21 (6.4), 50% at 54 (16), near 100% at 138 ft/s (42 m/s). Skull: mostly safe 10 ft/s, fracture threshold 13 (4.0 m/s), 50% at 18 (5.5), near 100% at 23 (7.0) | R | same, §12.49, Table 12.49 |
| Tumbling over open ground | casualties 1% at 30 ft/s (9.1 m/s), 50% at 75 ft/s (23 m/s) | R | same, §12.50 |
| Hit by a heavy object | a 10 lb (4.5 kg) object on the head: concussion threshold 15 ft/s (4.6 m/s), skull fracture threshold 13 ft/s (4.0 m/s), near 100% at 23 ft/s | R | same, Table 12.48; FM 8-9 |
| Flying window glass (velocities after 2–4 m of flight) | 1.9 psi (13 kPa): median 1.45 g at 33 m/s, up to 4.3 pieces per ft² (46 per m²). 3.8 psi (26 kPa): 0.58 g at 51 m/s, up to 159 per ft² (1,700 per m²). 3.9 psi: 0.32 g at 43 m/s, 108 per ft². 5.0 psi (34 kPa): 0.13 g at 52 m/s, 388 per ft² (4,200 per m²). Stones at 8.5 psi: 0.22 g at 87 m/s, 40 per ft² | R | same, §12.43, Table 12.43 |
| Glass through the abdominal wall (1% / 50% / 99%) | 0.1 g: 72 / 125 / 223 m/s. 0.5 g: 49 / 84 / 148. 1 g: 43 / 75 / 131. 10 g: 35 / 55 / 108 m/s | R | same, Table 12.46 |
| What that means at a window | at 13 kPa the glass mostly cuts (median piece too slow to go deep); from about 26 kPa the pieces reach the speed at which 1 in 100 half-gram pieces goes in, and there are over a thousand per m² | D | Tables 12.43, 12.46 |
| Glass in a real bombing (Oklahoma City) | 40% of survivors in the Murrah building cited glass among their injuries; 25–30% of people in nearby buildings had lacerations | R | [FEMA 426 §4.1](https://www.fema.gov/pdf/plan/prevent/rms/426/fema426_ch4.pdf) |
| Indoors against outdoors, pooled bombings | median immediate deaths 4% in confined spaces, 1% in the open | R† | [Prehospital and Disaster Medicine, mass-casualty bombings](https://cambridge.org/core/journals/prehospital-and-disaster-medicine/article/masscasualty-terrorist-bombings-epidemiological-outcomes-resource-utilization-and-time-course-of-emergency-needs-part-i/2A3CF115B41599F56BB0EF98C13C7EE4)† |
| How short the munitions' waves are | at the 83 kPa distance the positive phase lasts about 0.8 ms (grenade), 0.7 (VOG-25), 1.1 (OG-7V), 1.2 (82 mm), 2.0 (120 mm), 3.0 (Shmel, 5.5 kg), 10.5 (FAB-500) and 15 ms (FAB-1500) | D, from a formula not found in a source read here (Kinney–Graham duration fit, commonly quoted without source) | — |

**How sure.** The long-wave figures are primary and agree within a factor of 1.5 across Glasstone, FM 8-9 and the Navy handbook; FM 8-9 and the Navy handbook put the eardrum and lung thresholds lower (22 and 69 kPa) than Glasstone (34 and 83). The short-pulse rule is one sentence in Glasstone, based on small chemical charges; grenades sit inside it, 82–152 mm rounds between it and the long wave. The glass figures are from nuclear tests with long waves and houses a few metres away.

Looked for and not found: the Bowen curves as a table (lung damage against duration); UFC 3-340-02 personnel tables; HSE probit constants; any measured eardrum or lung data for grenades in rooms.

---

## 3. Munitions: fills, casings, distances

Fills that destruction.md 4c already uses are not repeated. Distances are for a bare charge in free air at 7, 35 and 70 kPa; the last column is the factor for the munition's own casing bursting on the ground, (2f)^⅓.

| Munition | Fill and weight | 7 / 35 / 70 kPa, bare | Casing f; on the ground × | Tag | Source |
|---|---|---|---|---|---|
| RGD-5 | 110 g TNT in 310 g; about 350 fragments; deadly to about 3 m, wounding to 25 m | 6.4 / 2.2 / 1.5 m | 0.48; × 0.99 | R / D | [Wikipedia, RGD-5](https://en.wikipedia.org/wiki/RGD-5) |
| F-1 | 60 g TNT in about 600 g | 5.2 / 1.8 / 1.3 m | 0.28; × 0.82 | R† / D | [Wikipedia, F-1](https://wikipedia.com/wiki/F1_grenade_(Russia))† |
| RGO / RGN | 90 / 97 g A-IX-1 (W 0.117 / 0.126 at 1.3) | 6.5 / 2.2 / 1.6 and 6.7 / 2.3 / 1.6 m | not found | R† / D | [RGO](https://en.wikipedia.org/wiki/RGO_hand_grenade)†; [RGN](https://en.wikipedia.org/wiki/RGN_hand_grenade)† |
| VOG-25 | 48 g A-IX-1 in a 250 g grenade | 5.3 / 1.8 / 1.3 m | 0.35; × 0.89 | R† / D | [GP-25 table](https://wikiwand.com/en/articles/GP-25)†; [Arcus VOG-25](https://arcus.bg/40mm-vog-25-he-high-explosive-grenade/) |
| VOG-17M (Bulgarian IO-30) | 32 g A-IX-1; round 0.35 kg, 132 mm long; kill radius from fragments at least 6 m | 4.6 / 1.6 / 1.1 m | 0.27; × 0.82 | R / D | [Arcus VOG-17 sheet](https://arcus.bg/wp-content/uploads/2020/04/Arcus-VOG-17-Technical-Specs.pdf) |
| OG-7V (RPG-7 fragmentation) | 210 g A-IX-1. The Bulgarian OG-7: 1.35 kg grenade, at least 850 fragments of 0.9 g | 8.6 / 2.9 / 2.1 m | — | R / D | [Wikipedia, RPG-7](https://en.wikipedia.org/wiki/RPG-7); [VMZ, OG-7](https://vmz.bg/en/production/ammunition-for-rpg-7v-portable-anti-tank-rocket-propelled-grenade-launcher/izstrel-og-7v-s-granata-oskolocna-40-mm-og-7) |
| PG-7VL / PG-7VR (RPG-7 anti-tank) | 730 g / 1.43 kg OKFOL | PG-7VL 13.1 / 4.5 / 3.2 m, an upper bound (much of the energy goes into the jet) | — | R / D | Wikipedia, RPG-7 |
| TBG-7V (RPG-7 thermobaric) | 1.9 kg thermobaric mix plus 0.25 kg A-IX-1; no TNT equivalent found | — | — | R | Wikipedia, RPG-7 |
| RPO-A | warhead 2.1 kg of mix | — | — | R† | [Wikipedia, RPO-A](https://en.wikipedia.org/wiki/RPO-A_Shmel) |
| Shmel-M | 5.5 kg TNT equivalent (about a 155 mm shell); another account: 3 kg of mix, 5–6 kg TNT | 23.4 / 8.0 / 5.7 m (5.5 kg); 24.1 / 8.2 / 5.9 m (6 kg) | — | R / R† / D | same; [www1.ru, 26 Oct 2024](https://www1.ru/news/2024/10/26/vydox-preispodnei-ognemet-smel-stal-samym-opasnym-oruziem-rossiiskoi-pexoty.html)† |
| TOS-1A rocket | MO.1.01.04M rocket 217 kg; a 90 kg warhead reported for a newer rocket; no TNT equivalent | — | — | R† | [Great Russian Encyclopedia](https://bigenc.ru/c/220-mm-modernizirovannaia-tiazhiolaia-ognemiotnaia-sistema-tos-1a-solntsepiok-cd53ec)†; [Army Recognition, 2012](https://www.armyrecognition.com/archives/archives-land-defense/land-defense-2012/russia-11-april-2012-news-uk)† |
| 82 mm O-832 / O-832D | 0.4 kg in a 3.1 kg bomb | 9.8 / 3.3 / 2.4 m | 0.30; × 0.85 | R / D | [Potapov, mortar ammunition](https://losthistory.net/vif2/guns/project_4.html) |
| 120 mm OF-843A; VOF-843B | 1.58 kg in 15.9 kg; 1.4 kg TNT in 16.5 kg | 15.5 / 5.3 / 3.8 m; 14.9 / 5.1 / 3.6 m | 0.28; × 0.82 | R / D | Potapov; [Arcus VOF-843B](https://arcus.bg/?p=21953) |
| 125 mm 3OF26; 3OF19; 3OF82 | 3.4 kg A-IX-2 in 23 kg; 3.148 kg TNT; 3.0 kg A-IX-2 | 3OF26 (W 4.59): 22.1 / 7.5 / 5.4 m | 0.32; × 0.86 | R / D | [Wikipedia, 125 mm ammunition](https://en.wikipedia.org/wiki/125_mm_smoothbore_ammunition) |
| 152 mm OF-540; OF-530 | 5.9 kg in 43.6 kg; 6.86 kg in 40 kg | OF-540: 24.0 / 8.2 / 5.8 m | 0.31; × 0.85 | R / D | [Potapov, separate-loading rounds](https://losthistory.net/vif2/guns/project_2.html) |
| FAB-500M-62 | 200–300 kg (sources disagree) in about 500 kg | 78 / 27 / 19 m (200 kg); 89 / 30 / 22 m (300 kg) | 0.60; × 1.06 (250 kg fill) | R† / D | [Kommersant](https://www.kommersant.ru/doc/6688040)†; [Wikipedia, FAB-500](https://en.wikipedia.org/wiki/FAB-500)† |
| FAB-1500M-54 | 675.6 kg in 1,552 kg | 117 / 40 / 28 m | 0.55; × 1.03 | R† / D | Kommersant† |
| TNT factors in Western tables | RDX 1.60, HMX 1.70, Composition B 1.33, A-IX-2 1.35, Octol 1.54 (uncited table); the A-IX-2 page gives 1.54 | — | — | R / R† | [Wikipedia, TNT equivalent](https://en.wikipedia.org/wiki/TNT_equivalent); [A-IX-2](https://en.wikipedia.org/wiki/A-IX-2)† |

**How sure.** Fills come from a maker's sheet (Arcus, VMZ), Potapov's tables or consistent reference pages; the bombs' fills are from press reports. A-IX-1 and OKFOL are counted at 1.3 (the Soviet factor for RDX); with the Western factors (1.6 for RDX, 1.7 for HMX) W rises by a quarter to a third and distances by 7–9%; with 1.54 for A-IX-2 the 125 mm distances rise by 4%. The real distance for each munition lies between the bare figure and the bare figure × (2f)^⅓; the ground factor of 2 is commonly quoted, not sourced here.

Looked for and not found: TNT equivalents of RShG-1/2 beyond the makers' claims in destruction.md 3a, of TBG-7V and of the TOS-1A warhead; primary fill sheets for VOG-17 (original) and OG-7V; measured TNT equivalence of A-IX-1 and A-IX-2.

---

## 4. Explosion inside a room

| Quantity | Value | Tag | Source |
|---|---|---|---|
| Afterburn | a fuel-rich explosive keeps burning with the room's oxygen after the blast; in the tests the pressure rose fast, then kept rising for about 10 ms more in air and not in nitrogen; the second shock in air was almost double that in nitrogen | R | [Farrimond et al. 2024, Proc. R. Soc. A](https://eprints.whiterose.ac.uk/id/eprint/215029/1/farrimond-et-al-2024-experimental-studies-of-confined-detonations-of-plasticized-high-explosives-in-inert-and-reactive.pdf), §4 |
| Air needed to burn TNT's products fully | 3.17 kg of air per kg of TNT (Edri et al.) | R | same, §2 |
| A 12 m² room (32 m³) | 38 kg of air, enough to burn the products of up to about 12 kg of TNT: every munition in section 3 except the bombs gets full afterburn in one room | D | 32 m³ × 1.2 kg/m³ ÷ 3.17 |
| Pressure after the shock dies down | measured pressure fell steadily from its peak as heat went into the walls, not only through openings | R | same, conclusions |
| Room pressures, detonation energy only, other cases | 1.4 kg in 32 m³ → 73 kPa; 5.5 kg in 150 m³ (a flat) → 61 kPa | D | 0.4 × W × 4.184 MJ/kg ÷ V, as destruction.md 4d |

**How sure.** The formula and the afterburn behaviour are measured; the size of the afterburn effect for TNT in a furnished room is not given as a number in the paper, so the detonation-only pressures in destruction.md 4d are a floor.

---

## 5. Fire in a brick-concrete block

| Quantity | Value | Tag | Source |
|---|---|---|---|
| Chinese high-rise flats, spread | living room 52–383 MJ/m²; bedroom 48–1,181; kitchen 111–1,822; log-normal across rooms | R | [Yin et al. 2023, *Fire* 6(4):147](https://www.mdpi.com/2571-6255/6/4/147) |
| Finnish blocks of 1966 (Holm and Oksanen), mean / 80th percentile | whole flat 391 / 443 MJ/m²; furniture alone 247 / 300; living room 354 / 422; bedroom 505 / 670; kitchen 511 / 574. Furniture is about 60% of the load, 85% in living rooms | R | [VTT working paper 139](https://publications.vtt.fi/pdf/workingpapers/2010/W139.pdf) |
| Other surveys | USA 1970s: whole flat 320, living room 350, bedroom 390, kitchen 290 MJ/m². Canadian multi-family flats: kitchen 807, living room 412, main bedroom 534, second bedroom 594 | R / R† | same; [Fire Technology, Canadian survey](https://link.springer.com/article/10.1007/s10694-009-0130-8)† |
| Eurocode dwelling fire growth | medium: 300 s to reach 1 MW; peak 250 kW per m² of floor | R† | [Fire Technology 2019, dwelling design fires](https://link.springer.com/10.1007/s10694-019-00925-6)† |
| Room fire size and timing | a modern furnished room peaked at about 7.5 MW 450 s after ignition; the older-style room peaked at about 6 MW after 2,200 s | R | [Kerber 2012](https://technicalpanels.fsri.org/docs/Analysis_of_Changing_Residential_Fire_Dynamics_and_Its_Implications_on_Firefighter_Operational_Timeframes.pdf) |
| Windows in fire, detail | furnace tests to UL 9; failure = a quarter of the glass gone. Older single glazing (2.4 and 2.8 mm glass held in putty, room to expand): single results 6:34–16:00, averages 9:37 and 14:06. Modern double glazing (2.2 mm glass held tight in gaskets): 3:39–5:55, averages 4:14–5:12 | R | same, Table 5 |
| The Heihe window | old wood or steel double sash with 3 mm glass in putty (destruction.md 1a, game numbers) is the older kind: count 10–14 min; plastic-steel double glazing 4–5 min | P (from the above) | — |
| Interior doors in fire, detail | panel furnace to UL 10C, failure = flames on the far face: hollow composite 5:02, hollow oak 5:12, solid six-panel 5:15 (it burned through at the thin panels; the thick frame stayed). Wood species made no difference | R | same, Table 6 |
| Burning rate set by the window | about 6 kg of wood a minute per m^2.5 of A√H (A window area, H window height) | R† | [NBS report 8147](https://nvlpubs.nist.gov/nistpubs/Legacy/RPT/nbsreport8147.pdf)† |
| Burn time with Chinese loads (15 m² room, one 1.5 × 1.5 m window, 16.5 kg/min) | living room (181 MJ/m²) 10 min; kitchen (441) 24 min; bedroom (499) 27 min; average room (339) 18 min | D | 15 m² × load ÷ 16.7 MJ/kg ÷ 16.5 kg/min |
| Burn time, whole 60 m² flat | at 339 MJ/m²: 1,218 kg of wood equivalent; two windows open (33 kg/min) 37 min; three (49.6 kg/min) 25 min. At 780 MJ/m²: 85 and 56 min | D | same method |
| Stored fuel in a winter flat | each 100 kg of wood or furniture adds about 6 min to a room with one window and 2 min to a flat with three | D | 100 ÷ 16.5; 100 ÷ 49.6 |
| Fire climbing the façade, detail | in a test with 110 MJ per m² of internal surface, the wall outside took about 140 kW/m² and the window above about 75 kW/m²; the German test counts about 80 kW/m² at the window above as spread; flames often reach well over 900 mm above the window head; rules of a 900 mm wall between windows or a 600 mm ledge have no known origin | R | [BRANZ SR32, Moss 1990](https://www.branz.co.nz/documents/522/SR32_Facade_fire_spread_in_multi-storey_buildings.pdf) |
| How the leap happens | flames from the lower window ignite things behind the upper window | R† | [Construction Specifier, The Leap-frog Effect](https://www.constructionspecifier.com/the-leap-frog-effect/print)† |
| Smoke, Chinese drill, more | with the fire at a shut door, the room behind filled in about 17 min | R† | [Zhejiang Legal Daily, 12 Dec 2025](https://zjfzb.zjol.com.cn/images/2025-12/12/zjfz2025121200004v01n.pdf)† |
| Carbon monoxide limit | 800–1,200 ppm (BS PD 7974-6), about 5 min before escape is impaired; visibility usually fails first | R† | [PolyU, CO modelling](https://ira.lib.polyu.edu.hk/bitstream/10397/108004/1/Cheung_Modelling_Carbon_Monoxide.pdf)† |
| China, winter fires, more (2019–23 yearly average) | 262,000 fires (38% of the year's) and 849 deaths (45%); high-rise homes 4.8% of home fires but 12.2% of home fire deaths; 57.5% of fires in the countryside | R | [National Fire and Rescue Administration via The Paper, 22 Nov 2024](https://m.thepaper.cn/newsDetail_forward_29423707) |
| China, 2024, all fires | 908,000 fires; electrical 32.3%; careless use of fire 21.8% | R† | [Xinhua, 24 Jan 2025](https://www.xinhuanet.com/politics/20250124/65bd956b37f241f68399eec554fc64e8/c.html)† |
| A long fire bringing down a block (Hengyang, 2003) | 9-level reinforced-concrete frame with brick walls; fire began in the ground-floor warehouse at 04:39, first call 05:39; two wings fell at 08:33, about 4 h in; 412 residents got out, 20 firefighters died; plastic stored by five columns overheated them | R | [Wikipedia, 2003 Hengyang fire](https://en.wikipedia.org/wiki/2003_Hengyang_fire) |
| Mariupol, more blocks | Mytropolytska 98: a fire in the basement did not spread; Myru 42: fire damage, smoke on satellite images of 24 Mar; Kuindzhi 130a: upper floors destroyed and burned, on 26 Mar the east side completely burned | R | [HRW, *Our City Was Gone*](https://www.hrw.org/feature/russia-ukraine-war-mariupol/report) |
| Mariupol, other accounts | a fire began on the ground floor by the stairwell with no water to fight it; the next block's first three floors burning; a nine-storey block seen burning entirely on 22 Mar | R† | [KHPG](https://khpg.org/1608810838)†; [Kyiv Independent](https://kyivindependent.com/national/voices-of-sieged-mariupol-its-not-even-comparable-to-hell/)† |

**How sure.** The fire loads, window and door times and the Chinese statistics are measured. The burn times use a rule for fires that are short of air; with every window blown out the fire may instead run short of fuel and burn faster, so the minutes are good to about ±50%. No survey covers older Chinese brick flats, and a flat lived in through a siege winter holds stored fuel that no survey counts.

Looked for and not found: fire through the gaps of hollow-core floor planks; fire spread by balconies holding stored goods; the text of the Chinese rule for solid wall between windows of successive floors (1.2 m is quoted, not confirmed); sourced fully-developed fire temperatures (800–1,100 °C is commonly quoted without source); measured minutes for a 5–9 storey stairwell to fill with smoke; fires caused by stoves in Chinese statistics; counts of burned floors per Mariupol block.

---

## Corrections to destruction.md

`destruction.md` is not edited. Where this research would change a figure in it, the row is here: where it is, what it says, what it should say, and why.

| Where in destruction.md | It says | This research | Tag | Why |
|---|---|---|---|---|
| Game numbers, blast radii: the note under the table | the large bombs use the thresholds without the 1.66 factor, so FAB-500 breaks windows out to 84 m and a few panes to 310 m, FAB-1500 to 117 and 440 m | keep the 1.66 factor for the bombs too: the table's own radii stand (FAB-500 windows out 55 m, a few panes 180 m; FAB-1500 75–77 m and 250 m). Read straight off TNO's row for 1 t of TNT, FAB-1500 (676 kg) gives ceilings and panes 156 m, partitions wrenched 77 m, roof and walls partly down 45 m, beyond repair 27 m, demolished 19 m; for FAB-500 (250 kg) the same row gives 112 / 55 / 32 / 19 / 13 m, upper bounds | R / D | TPU applies the 1.66 to a FAB-250 (62 kg fill), and TNO's table shows a 1 t charge still needs 1.5–2.4 times the pressure of a 100 t charge for the same damage (section 1) |
| Game numbers, blast radii: "Lung injury (83 kPa)" | lung injury at 83 kPa: grenade 1.4 m, VOG 1.2, OG-7V 1.9, 82 mm 2.2, 120 mm 3.5, 125/152/Shmel 5 m | 83 kPa is for waves of 0.1 s or more. For waves under about 1 ms (grenade, VOG, OG-7V) use about 4 × 83 = 330 kPa: grenade 0.8 m, VOG 0.65, OG-7V 1.1 m. For 82 mm to Shmel (1–3 ms) the radius lies between 330 kPa (82 mm 1.2, 120 mm 1.9, Shmel 2.9 m) and the table's figure. The bombs keep 83 kPa as an upper bound | R / D | Glasstone §12.37, §12.38 (section 2); durations from a formula not found in a source |
| Game numbers, blast radii: "eardrums at risk (33 kPa)"; 4b eardrums | eardrum threshold 34 kPa | 22 kPa in FM 8-9 and the Navy handbook (Glasstone records ruptures from 34 kPa). At 22 kPa: grenade 2.8 m, VOG 2.3, OG-7V 3.8, 82 mm 4.3, 120 mm 6.8, Shmel 10, FAB-500 37, FAB-1500 52 m (against 2.2, 1.9, 3, 3.5, 5.5, 8, 30, 41) | R / D | section 2 |
| 4b, lungs and death | lung threshold about 83 kPa; deaths from the wave begin at about 276 kPa | the same two US manuals give a lung threshold of 69 kPa; FM 8-9 says 193 kPa can kill and 262 kPa has been survived. Long waves, so for grenades the short-pulse factor above applies | R | section 2 |
| 4b, window glass as missiles | at 13 kPa fragments fly at 33 m/s; serious wounds from a 10 g piece begin at 30 m/s | the 30 m/s is for 10 g pieces, but at 13 kPa the median piece is 1.45 g, and 1 g pieces need 43 m/s before 1 in 100 goes through the belly wall: at 13 kPa glass mostly cuts. Deep glass wounds begin at about 26 kPa (0.58 g at 51 m/s, up to 1,700 pieces per m²) | R / D | Glasstone Tables 12.43, 12.46 (section 2) |
| 4c, the casing and ground factor | × 0.8 for a cased shell bursting on the ground | right for shells (× 0.82–0.86), the F-1 and VOG-17 (× 0.82) and VOG-25 (× 0.89); the thin-cased RGD-5 (× 0.99) and the bombs (FAB-500 × 1.06, FAB-1500 × 1.03) should use × 1.0 | D | (2f)^⅓ per munition (section 3) |
| 3a mortars; game numbers, explosive hits, 82 mm and 120 mm rows (data/walls.json `mortar_82_mul`) | 82 mm direct hit ≈ 0.9 kg TNT; 120 mm ≈ 4.5 kg | these are FM 3-06.11's figures for US rounds. The Russian 82 mm O-832 carries 0.4 kg (0.44 of FM's figure) and the 120 mm OF-843A 1.58 kg, VOF-843B 1.4 kg (0.31–0.35), the fills destruction.md 4c itself uses. The Russian 82 mm hit on a wall sits between the OG-7V row (0.27 kg) and the current 82 mm row; the Russian 120 mm hit near the current 82 mm row | R / P | Potapov; Arcus (section 3) |
| 6, "How long a room burns"; game numbers, fire: "Room burns, then out: 30 min; whole flat 60 min" | whole 60 m² flat with 4.5 m² of openings about 56 min | 56 min needs 6.75 m² of window (three 1.5 × 1.5 m); 4.5 m² gives 85 min (the slip is in the figures handed over for destruction.md). With the Chinese fire loads in the same table: a room 10–27 min (average 18), the whole flat 25 min (three windows) to 37 min (two). Game numbers: about 20 min for a room and 30 min for a flat, plus about 6 min a room or 2 min a flat for each 100 kg of stored wood or broken furniture | D | section 5 |
| 4a, reinforced concrete | reinforced concrete: most buildings destroyed at 69–83 kPa | FEMA's 69–83 kPa row is "total destruction of most buildings", a general row; FEMA gives reinforced concrete only "severe damage" at 41–62 kPa | R | FEMA 426 Table 4-3 |

Two points that change no number but bound how far the numbers reach:

- **The 1.66 factor for grenades and shells.** The source worked it for a 62 kg bomb fill. For charges of 0.1–6 kg nothing gives the factor, and the TNO paper and Glasstone both say short pulses need more pressure for the same damage, so the building-damage radii in destruction.md's blast-radius table (3, 12, 20 and 33 kPa rows) are upper bounds for the grenade, VOG and OG-7V columns.
- **Afterburn in a closed room.** destruction.md 4d's room pressures use the detonation energy only and say so. In air the products keep burning for about 10 ms, and a 12 m² room holds enough air for full afterburn of every munition in section 3 except the bombs, so those pressures are floors; destruction.md's own "treat a grenade as 12 kPa" (double the 6 kPa) sits on the safe side of this.
