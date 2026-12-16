# Armour and ballistics: zones of a vehicle, bullet flight, firing out of a room

Research for 東北：俄羅斯入侵 (long-term survival). It sits next to [`destruction.md`](destruction.md) (walls), [`blast-and-fire.md`](blast-and-fire.md) (pressures and fills) and [`ukraine-performance.md`](ukraine-performance.md) (what happened in the war), and adds what they do not carry: how well each side of each vehicle is protected, what a hit does to the machine and the crew, how a bullet slows and drops, how far from the aim point it lands, and what happens when someone fires out of a room. Compiled 2026-12-16.

Purpose: game balance. Everything here is open, encyclopedic or manual-level: published dimensions, claimed protection, observed losses, drill-book tables. Nothing here describes how to make, place or improve a weapon. Public figures for modern armour are mostly makers' claims or enthusiasts' estimates; treat every millimetre as a class, not a measurement.

## How to read this file

Every number has one tag:

- **R**: the source gives it.
- **D**: derived here. The working is shown.
- **P**: no source found, or the source gives only the shape. A suggestion for play, with the reason.

A **†** means the page was not read in full: only a search snippet, or a page that refused the fetch. "Not found" means looked for and not found.

- **CE**: protection against shaped charges, in mm of rolled steel (RHA) giving the same protection. **KE**: the same against solid shot. **LOS**: thickness along the line of flight = plate ÷ cos(angle off square): 1.04 at 15°, 1.15 at 30°, 1.41 at 45°, 2.0 at 60°, 2.67 at 68°.
- **K-1, K-5, Relikt**: the three generations of Russian reactive armour (ERA). **Tandem**: a warhead whose small first charge sets off the ERA before the main one.
- **σ**: standard deviation on each axis, sideways and up-down. 1 mrad = 10 cm at 100 m. 1 US mil = 0.98 mrad. R50 (radius holding half the shots) = 1.18 σ.

Often-used sources:

- **WEG**: [OPFOR Worldwide Equipment Guide, TRADOC 2001](https://upload.wikimedia.org/wikipedia/commons/5/53/OPFOR_Worldwide_Equipment_Guide.pdf). **FM ch. 7 / app. C**: FM 3-06.11 [ch. 7](https://www.theblackvault.com/documents/fm/fm30611/ch7.pdf), [app. C](https://www.theblackvault.com/documents/fm/fm30611/appc.pdf). **FM 3-23.25**: [Light Antiarmor Weapons, 2001](https://archive.org/download/MManuals/UsArmyLightAntiarmorWeapons2001.pdf).
- **Tankograd**: [T-72 part 2, protection](https://thesovietarmourblog.blogspot.com/2017/12/t-72-part-2.html), an enthusiast's work from Soviet documents; read in parts.
- **Grau**: [Russian-Manufactured Armored Vehicle Vulnerability in Urban Combat, 1997](https://man.fas.org/dod-101/sys/land/row/rusav.htm).
- **Weaver**: [rifle error budgets, 1990, ADA228398](https://archive.org/stream/DTIC_ADA228398/DTIC_ADA228398_djvu.txt). **MSAL**: [Russian rules-of-fire lecture with the AK-74 table](https://msal.ru/upload/iblock/650/l9rld3s0ho7w1yewbqj4eieyn15de0b7.pdf). **TRADOC 3**: [RPG-7 bulletin, 1976](https://archive.org/stream/DTIC_ADA393159/DTIC_ADA393159_djvu.txt).

Reused, not redone: cartridge weights, speeds and penetration of walls (destruction.md 2a–2d); rockets and shells against brick (destruction.md 3a); fills and blast distances (blast-and-fire.md 3); pressure in a closed room (destruction.md 4d); FPV numbers per tank, Oryx losses, shed-armoured tanks, Lancet payload (ukraine-performance.md 3, 5, 8).

---

## A. Vehicles

### A1. Size

Length is the hull without the gun. Width is over the skirts where the source says so.

| Vehicle | Hull L × W × H (m) | With gun | Tag | Source |
|---|---|---|---|---|
| T-72B3 | 6.91 × 3.58 × 2.19 (T-72B) | 9.5–9.7 | R | WEG; [Wikipedia, T-72](https://en.wikipedia.org/wiki/T-72) |
| T-80BVM | 7.01 × 3.60 × 2.20 (T-80U; BVM's own figure not found) | not found | R | WEG |
| T-90M | 6.86 × 3.78 × 2.22 | 9.63 | R | [Wikipedia, T-90](https://en.wikipedia.org/wiki/T-90) |
| T-62M | 6.63 × 3.52 × 2.40 | not found | R | WEG |
| TOS-1A | 6.91 × 3.59 chassis; 9.5 × 3.6 × 2.22 complete (height without the raised launcher, D) | — | R | WEG; [Wikipedia, TOS-1](https://en.wikipedia.org/wiki/TOS-1) |
| BMPT | 7.2 × 3.8 (3.37 without screens) × 3.44 | — | R | [Wikipedia, BMPT](https://en.wikipedia.org/wiki/BMPT_Terminator) |
| BMP-3 | 6.73–7.14 × 3.15–3.2 × 2.4 | — | R | WEG; [Wikipedia, BMP-3](https://en.wikipedia.org/wiki/BMP-3) |
| BTR-82A | 7.58 × 2.99 × 2.73 | — | R | [Za Rulem, carriers compared](https://www.zr.ru/content/articles/955948-bitva-bronetransporterov/) |
| BMD-4M | 6.1 × 3.11–3.15 × 2.45–2.7 | 6.36 | R | [Wikipedia, BMD-4](https://en.wikipedia.org/wiki/BMD-4); [Army Technology](https://www.army-technology.com/projects/bmd-4m-infantry-fighting-vehicle/) |
| Tigr-M | 5.67 × 2.2 × 2.0 | — | R | [Wikipedia, GAZ Tigr](https://en.wikipedia.org/wiki/GAZ_Tigr) |
| ZTZ-99A | 7.6 × 3.7 × 2.35 | 11 | R | [Wikipedia, Type 99](https://en.wikipedia.org/wiki/Type_99_tank) |
| ZTZ-96B | 6.33 × 3.45 × 2.30 (Type 96) | not found | R | [Wikipedia, Type 96](https://en.wikipedia.org/wiki/Type_96_tank) |
| ZTQ-15 | 7.5 × 3.3 × 2.5 (export VT5) | 9.2 | R† | [Army Recognition, VT5](https://www.armyrecognition.com/military-products/army/main-battle-tanks/light-tanks/vt5-light-weight-main-battle-tank-technical-data-sheet-specifications-pictures-video-11711164)† |
| ZBD-04A | 7.2 × 3.2 × 2.5 (another list: 7.52 × 3.4 × 2.53) | — | R† | [Wikipedia, ZBD-04](https://en.wikipedia.org/wiki/ZBD-04)† |
| ZBL-08 | 8.0 × 3.0 × 2.1 without turret | — | R | [Wikipedia, Type 08](https://en.wikipedia.org/wiki/Type_08) |
| PGZ-09 | 6.7 × 3.2 × 3.4 (4.82 radar up) | — | R | [Wikipedia, PGZ-09](https://en.wikipedia.org/wiki/PGZ-09) |
| CSK-181 | 5.65 (a 6.5 variant exists) × 2.38 × 2.13 without turret | — | R† | [Wikipedia, Dongfeng Mengshi](https://en.wikipedia.org/wiki/Dongfeng_Mengshi)† |

How a tank's side divides, for hit boxes: ground to 0.95 m is wheels, track and lower hull (54% of the side area), 0.95–1.45 m upper hull (28%), above that the turret, about 2.8 m long (17%). D/P: areas 6.9 × 0.95, 6.9 × 0.5 and 2.8 × 0.75 m; the heights are estimates from the T-72's 2.2 m to the turret roof.

### A2. Russian tanks and tank-based vehicles

| Vehicle, zone | Public figure | Tag | Source |
|---|---|---|---|
| T-72B turret front | KE 520–550; CE 900–950 with K-1, about 600–650 without | R | WEG; Tankograd |
| T-72B hull front | KE 480–560; CE 850–900 with K-1, inside a 44° arc; lower plate about 250 mm KE | R | Wikipedia, T-72; Tankograd |
| T-72B with K-5 (T-72B3) | turret KE 770–800, CE 1,180; hull KE 690, CE 940 | R | Wikipedia, T-72 |
| T-72 hull side | 80 mm plate, 70 mm beside the engine; only 20 mm in the lowest quarter, behind the wheels. Turret side about 80 mm (88–118 LOS), turret rear 65 mm | R | Tankograd; [Below the Turret Ring](https://below-the-turret-ring.blogspot.com/2015/06/the-armor-protection-of-t-72-tank.html) |
| T-72 rear, roof, engine deck, belly | 40 mm at 30°; hull roof 20–30 mm; engine access panel 20 mm; belly 20 mm | R | Tankograd |
| Rubber skirts | 10 mm, 0.75 m out from the hull; no use against solid shot; at a shallow 22° the T-72M1 side with skirts was rated about 500 CE | R | Tankograd |
| T-72B3 (2016) side | Relikt soft packs on about two thirds of the protected side, bar (slat) screens on the last third and the rear | R | Tankograd |
| T-80BVM | base hull about 503 KE, plus Relikt; no primary figure. In Grozny 18 of 84 older T-80s were lost ([Wikipedia, T-80](https://en.wikipedia.org/wiki/T-80)) | R† | [a game forum's sums](https://forum.warthunder.com/t/making-russian-tank-protection-more-realistic/14125)† |
| T-90M | KE 1,100–1,200, CE about 1,900 (claims); T-90A 870–910 and 1,250–1,450. 43 rounds: 22 in the carousel, others moved to a turret-rear box with blow-out panels | R | Wikipedia, T-90 |
| T-62 plate | turret 214–242 front, 153 side, 97 rear, 40 roof; hull 102 at 60° front, 79 upper side, 15 lower side, 46 rear, 31 roof | R | [Wikipedia, T-62](https://en.wikipedia.org/wiki/T-62) |
| T-62M | added front blocks bring it near an early T-72 (KE 335–400, CE 450–490) and stop the older RPG-7 rounds there. 2022 refit: K-1 bricks and bar screens on the sides, thermal sight | R | same; early T-72 from Below the Turret Ring |
| TOS-1 | hull as a T-72 without ERA: front KE 500, CE 560. Launcher box: not found | R | WEG |
| BMPT | Relikt on the front and both sides, bars at the rear; the outside weapon mount is proof against small arms only; crew of 5 in the hull | R | Wikipedia, BMPT |
| Russian tanks in general | most have little on the sides; plain side armour cannot stop a hand-held 110 mm rocket | R | [RUSI, technical reflections](https://rusi.org/explore-our-research/publications/commentary/technical-reflections-russias-armoured-fighting-vehicles) |

### A3. Russian light vehicles

| Vehicle, zone | Public figure | Tag | Source |
|---|---|---|---|
| BMP-3 | front 22 mm steel + 60 mm aluminium, stops 30 mm at 200 m; sides and rear 43 mm aluminium; roof 15, floor 10 mm aluminium. Turret: front 16 mm steel + gap + 50 mm aluminium, sides and rear 43, roof 18 mm aluminium. Against 12.7 mm the plain side is pierced to about 500 m (D: 43 mm aluminium ≈ 19 mm steel at 2.3:1); with the add-on kit it holds from 100–200 m | R / D | Wikipedia, BMP-3 |
| BTR-82A | 10 mm front, 7–9 mm sides, 7 mm roof and floor; front proof against 12.7 mm AP at 100 m; upper hull 7.62 mm AP at 100 m; lower hull 7.62 mm only from 750 m. Liner against splinters. The AT / AU kit stops 12.7 mm B-32 ([Za Rulem](https://www.zr.ru/content/amp/articles/960064-usilenie-broni/)†) | R / R† | [Wikipedia, BTR-80](https://en.wikipedia.org/wiki/BTR-80); thickness from a search snippet† |
| BMD-4M | aluminium hull, steel turret; "bullet-proof"; exact figures secret. Front claimed against 30 mm. With the kit: at least 12.7 mm tungsten and 14.5 mm B-32 on the sides (estimate) | R | Army Technology; [Za Rulem, BMD-4M](https://www.zr.ru/content/articles/970541-chem-rossijskaya-mashina-desanta/) |
| Tigr-M | Russian class 5 all round, 7 mm plate (police version 5 mm, class 3/5). One export version is listed at only STANAG level 1 (rifle ball) | R / R† | Wikipedia, GAZ Tigr; [Army Recognition](https://www.armyrecognition.com/focus-analysis-conflicts/army/defence-security-industry-technology/asn-233115-tigr-m-spn-new-modernized-version-of-russian-tigr-armored-vehicle)† |
| What the Russian classes mean (current table) | Br4: 5.45 mm 7N10 and 7.62×39 at 10 m. Br5: 7.62×54R 7N13 and B-32 at 10 m. Br6: 12.7 mm B-32 at 50 m | R | [GOST R 50963-96, amendment 4](https://meganorm.ru/Data2/0/4294816/4294816799.htm). Older vehicles were rated on the older, softer table |

### A4. Chinese vehicles

Nothing official gives millimetres for any of them.

| Vehicle | Public figure | Tag | Source |
|---|---|---|---|
| ZTZ-99A | over 1,000 mm against shaped charges (a commander's interview), Relikt-type ERA, active protection seen on some since 2024; by zone: nothing published | R | Wikipedia, Type 99 |
| ZTZ-96B | FY-4 ERA on the hull front, modular turret blocks; millimetres: nothing published | R | Wikipedia, Type 96 |
| ZTQ-15 | composite with two ERA packages; ammunition in a turret-rear box with blow-out panels; millimetres: nothing published | R | [Wikipedia, Type 15](https://en.wikipedia.org/wiki/Type_15_tank) |
| ZBD-04A | hull front 30 mm AP at 1,000 m; sides 14.5 mm AP at 200 m; rear and turret 7.62 mm AP and splinters; belly small mines | R | [Army Technology, ZBD-04A](https://www.army-technology.com/projects/zbd-04a-tracked-infantry-fighting-vehicle/) |
| ZBL-08 | 12.7 mm AP at 100 m all round; 25 mm at 1,000 m in front | R | Wikipedia, Type 08 |
| PGZ-09 | small arms and splinters; 14.5 mm in front | R | Wikipedia, PGZ-09 |
| CSK-181 | 7.62 mm from 150 m; mark of bullet not stated | R† | Wikipedia, Dongfeng Mengshi† |

What to derive the tanks from (P): ZTZ-99A ≈ T-90A in front (same gun class, later ERA, claim of "over 1,000" matches its 1,250). ZTZ-96B ≈ T-72B with K-5, one step down. ZTQ-15 at 33–36 t has about three quarters of a T-72's mass: front as a T-62M, sides as a heavy carrier. Hull sides are set at 80 mm or less for all three: that is what the T-72 family carries at the same size, and nothing thicker is claimed for them.

### A5. Reactive armour

| Quantity | Value | Tag | Source |
|---|---|---|---|
| K-1 against one shaped charge | cuts penetration by 55% square on, 60% at 45°, 80% at 60°, about 90% at 68°; the institute's own claim is 400–500 mm of steel | R | Tankograd |
| What that leaves of PG-7VL (500 mm) on an 80 mm side | square on 225 mm left against 80: through. At 45° 200 against 113: through. At 60° 100 against 160: stopped | D | 500 × (1 − cut); 80 ÷ cos |
| K-1 in Grozny | 61 of 62 destroyed tanks were killed by hits where there was no ERA | R | Grau. The field record is kinder to K-1 than the sum above |
| K-5, Relikt | shaped-charge protection of the whole front × 1.9–2.0; Relikt also × 1.5–1.6 against solid shot. Relikt cuts a jet by about 600 mm (claim) | R / R† | Tankograd; [ESUT](https://esut.de/en/2019/08/meldungen/ruestung2/14565/t-72-t-80-t90-und-t14-modernisierung-russischer-kampfpanzer/)† |
| Share covered | K-1 export T-72S: turret 62%, hull front 82%, hull sides 32%. T-72B3 (2016) side: about two thirds | R | Tankograd |
| Tandem rounds | largely cancel K-1. Against K-5 and Relikt on the side: no test figure found; the base side is 80 mm, so a PG-7VR needs only a seventh of its 600 mm | R / D | Tankograd |
| Two gunners | the first hit strips the ERA, the second goes through the bare spot | R† | [Australian Army Journal](https://researchcentre.army.gov.au/library/australian-army-journal-aaj/volume-1-number-2/russian-experience-urban-combat-some-lessons-central-asia)† |
| PG-7VR on tank fronts, 1999 trial, 40 m, 5 shots each | T-90: 0 through with ERA, 0 without. T-80U: 0 with, 1 without | R (a forum copy; doubted) | [sg.hu](https://sg.hu/forum/uzenet/1074537255/52188) |
| Bar (slat) screens | share of PG-7 rounds spoiled: not found in an opened source. Use one in two | P | a round that strikes a bar is crushed, one that passes between is not |

**How sure.** Plate thickness on the T-72 and T-62 is solid. Front values with ERA spread by 20–30% between sources and T-90M figures are claims. T-80BVM, TOS launcher box, BMD-4M and every Chinese tank have no usable public figure by zone. Looked for and not found: ERA cover of T-80BVM and T-90M sides in percent; any test of Relikt sides against tandem RPG rounds.

---

## B. Weapons against vehicles

### B1. Carried by people

| Weapon | Penetration | Flight, range, limits | Tag | Source |
|---|---|---|---|---|
| RPG-7, PG-7VL | over 500 mm (maker), 600 (WEG), as low as 400 | leaves at 112–117 m/s, motor lights after about 11 m, tops out at 295–300 m/s; useful to 300 m; self-destructs at about 900 m. Arming distance: not found (AT4 10 m, tank HEAT 15–30 m, FM ch. 7) | R | WEG; [Wikipedia, RPG-7](https://en.wikipedia.org/wiki/RPG-7); TRADOC 3 |
| RPG-7, PG-7VR | 600 behind ERA, 700–750 without | 4.5 kg; useful to 200 m | R | same |
| RPG-7 time of flight | 50 m 0.34 s; 100 m 0.55; 200 m 0.89; 300 m 1.2; 500 m 1.9. A vehicle at 4 m/s moves 1.4, 2.2, 3.5, 4.9 m to 50/100/200/300 m | — | D / P | 115 m/s to 11 m, then even push to 295 m/s over 100 m (P) |
| RPG-7 against a 5 × 2.5 m panel moving at 4 m/s | hit 100% at 50 m, 96% at 100, 51% at 200, 22% at 300, 9% at 400, 4% at 500 | equals σ 6.1, 7.9, 9.3, 11.4, 13.9 mrad at 100…500 m (D, two independent axes) | R / D | Wikipedia, RPG-7 (US test, 1976) |
| The same against a standing tank at 300 m | first round under 30%, hull-down a quarter of that; second round over 50%. Gunners misjudge range by 15–20% | — | R | TRADOC 3 |
| RPG-7 in crosswind | the rocket turns into the wind; about 10 mil of correction per 4.5 m/s, so about 2.2 mrad per m/s: at 4 m/s 0.9 m at 100 m, 1.8 m at 200 m. 3 m/s halves the first-round chance at 180 m | — | R / D | TRADOC 3; WEG |
| PF-98, 120 mm | 800 mm behind ERA (230 mm plate at 68°); multi-purpose round 400 mm | 246 and 205 m/s; useful to 800 m; shortest 40 m. Hit chance: not found | R | [Wikipedia, PF-98](https://en.wikipedia.org/wiki/PF-98) |
| HJ-12 | up to 1,100 mm behind ERA | dives on the roof or flies direct; 75 m to 2,000 m with the heat seeker, 4,000 m by day; 22 kg; soft launch | R / R† | [Wikipedia, HJ-12](https://en.wikipedia.org/wiki/HJ-12); [Army Recognition](https://armyrecognition.com/military-products/army/anti-tank-systems-and-vehicles/anti-tank-guided-missiles/hj-12-red-arrow-12-anti-tank-multirole-fire-and-forget-missile-technical-data-sheet-video-pictures-11111153)† (75 m) |
| RPO-A | none; blast and heat. Light armour killed 0.7 of the time at 400 m | 125 m/s; 20 m shortest, 200 m direct, 600 m useful | R | WEG |
| Hand grenade; petrol bottle | grenade: cannot pierce 5 mm or more of armour (P from fills of 60–110 g, blast-and-fire.md 3); breaks lamps, aerials, sights; kills through an open hatch | bottles were dropped on tops and rear decks in Grozny; how often that worked: not found | P / R | Grau |

### B2. Flown

| Weapon | Value | Tag | Source |
|---|---|---|---|
| FPV with a PG-7 warhead | PG-7VL or PG-7VR as above, but it picks the zone: turret roof, engine deck, tracks, sights | R | [Bojor & Mandache, KBO 2025](https://reference-global.com/download/article/10.2478/kbo-2025-0005.pdf) |
| FPVs per armoured vehicle | 5–6 (one estimate there; others in ukraine-performance.md 3). 16 of 33 T-90Ms lost to early 2024 were finished by FPVs, often after being stopped first | R | same |
| Lancet-3 | about 3 kg warhead, 80–110 km/h; penetration not published (use 280 mm, P: about half a PG-7VL, since more than half of its filmed hits only damaged the target). Of 1,163 filmed strikes to Feb 2024, 31% destroyed and 53% damaged the target | R / P | [Wikipedia, Lancet](https://en.wikipedia.org/wiki/ZALA_Lancet) |

### B3. Vehicle guns

| Gun, round | Armour pierced (mm RHA) | Tag | Source |
|---|---|---|---|
| 125 mm APFSDS | 500 at 2 km (RUSI); 590–630 for 3BM42M at 2 km (WEG); newer rounds 300–330 at 60°, so 600–660 LOS. 1,650–1,700 m/s | R / D | RUSI; WEG; [Wikipedia, 125 mm](https://en.wikipedia.org/wiki/125_mm_smoothbore_ammunition) |
| 125 mm HEAT | 550–800 | R | same |
| 125 mm HE-FRAG (3OF26) | 850 m/s; figure against armour not found. Take 50 mm at the point of impact plus loss of sights and track | R / P | twice the 100 mm HE figure below, by shell weight |
| 115 mm (T-62M) | old APFSDS 237 at 1,000 m; HEAT 495 | R | WEG |
| 105 mm (ZTQ-15) | APFSDS 500 at 2 km | R | Wikipedia, Type 15 |
| 100 mm 2A70 | HE 25 mm, 250–355 m/s; gun-fired missile 650–800 | R | WEG; Wikipedia, BMD-4 |
| 30 mm 2A42 / 2A72, AP | 3UBR6 (970 m/s): 22 at 500 m, 20 at 700 m, plate at 60°, so 44 and 40 LOS. 3UBR8 (1,120 m/s): 25 at 1,500 m at 60°, 50 LOS. WEG gives 18 at 1,500 m at 60° for AP tracer, 36 LOS. APFSDS 55 at 1,000 m | R / D | [Wikipedia, 2A42](https://en.wikipedia.org/wiki/Shipunov_2A42); WEG |
| 30 mm HE | 960 m/s, 49 g fill; armour figure not found, about 10 mm | R / P | same |
| 35 mm (PGZ-09) | 1,175 m/s HE-type, 1,440 m/s sub-calibre; a Western HE-type round is rated 40 mm plate at 100 m. Sub-calibre: no maker's figure (take 80 LOS at 1,000 m, P: 30 mm APDS scaled by calibre and speed) | R† / P | [Nammo](https://www.nammo.com/products/ammunition/medium-caliber-ammunition/35-mm-series/35-mm-x-228-saphei-sd/)† |

### B4. What the crew cannot reach or see

| Quantity | Value | Tag | Source |
|---|---|---|---|
| Gun limits | T-72B −6 / +14°; BMP-3 −5 / +60°; BTR-80A −5 / +70° | R | WEG |
| What a T-72's gun cannot reach | closer than about 19 m on the level (M1 at −10°: 10.8 m); higher than 7 m at 20 m, 9.5 m at 30 m, 14.5 m at 50 m: third floor across a narrow street, fifth from 50 m | D / R | 2.0 m ÷ tan 6°; 2 + d × tan 14°; FM ch. 7 |
| Buttoned-up crew | sees nothing within 10 m; cannot use the main gun inside 20 m; poor to the sides and rear, nothing above | R | FM 3-23.25 §6-3; FM app. C |
| Roof seen from a window | from the 4th floor at 20 m the shot comes down at 22°; a 30 mm roof is then 80 mm LOS | D | atan((9.9 − 1.8) ÷ 20); 30 ÷ sin 22° |

**How sure.** Penetration is a test value against plain plate at one angle; real rounds vary by 10–20%. The RPG-7 hit table is one American test with a moving panel. Looked for and not found: PF-98 hit chance and wind drift; Lancet penetration; HE shell effect on tank sights and tracks; any rate for petrol bottles on modern engine decks.

---

## C. What a penetrating hit does

| Quantity | Value | Tag | Source |
|---|---|---|---|
| Grozny, first month | 225 armoured vehicles written off, 62 of them tanks; 846 of 2,221 (38%) out of action at some time; 621 repaired | R | Grau |
| Hits per destroyed vehicle, Grozny | 3–6 lethal hits on average, so 0.17–0.33 chance of loss per hit that counts | R / D | Grau; 1 ÷ 6 to 1 ÷ 3 |
| Where they were hit, Grozny | driver's hatch from above, turret rear, engine deck, sides and rear; shares in percent: not published (drawings only) | R / — | Grau |
| Survivors of many hits | a T-90 in Dagestan took seven RPG hits; T-72s in Grozny took several each | R | Wikipedia, T-90; RUSI |
| Ammunition explosion among tanks lost in Ukraine (766 photographed, to Feb 2023) | T-72B 62%, T-72B3 (2016) 57%, T-80BVM 58%, T-90A 63%, T-90M 25% (2 of 8), T-62M 16% (4 of 25), T-64 32%. Per penetration, T-72 family: 0.10–0.20 (D: 0.17–0.33 × 0.6) | R / D (one author; burned-out wrecks are easier to count) | [Wilkman](https://threadreaderapp.com/thread/1620512558326374400.html) |
| What starts it | the 22 rounds in the carousel, or the 20-odd loose rounds in hull and turret; one analyst blames the loose ones, RUSI any side or roof hit on either. In Chechnya crews later carried only the carousel load | R | RUSI; [ChrisO](https://threadreaderapp.com/thread/1524839769913577482.html); [Task & Purpose](https://taskandpurpose.com/news/russian-tanks-ukraine-turrets-blown-off/) |
| How long it takes | the propellant flash lasts a few seconds and can throw the turret. Time from hit to fire, and how long a wreck burns: not found | R† / — | [GlobalSecurity](https://www.globalsecurity.org/military/world//russia/t-72-limits.htm)† |
| Crew lost per tank, US First Army 1944–45 (898 tanks, crew of 5) | rocket 1.60 (32% of the crew), gunfire 1.15, mine 0.43; tank burned 1.28, did not burn 0.78; 39% burned | R / D | [HERO handbook](https://archive.org/stream/DTIC_ADA278728/DTIC_ADA278728_djvu.txt) |
| Israeli tanks hit by missiles: armour pierced | 60% in 1973, 47% in 1982, about 44% in 2006 (22 of some 50) | R† | [Jerusalem Post](https://jpost.com/Israel/Post-battle-probe-finds-Merkava-tank-misused-in-Lebanon)†, [Ynet](https://www.ynetnews.com/article/3296462)† and the same search; another analyst counts only 5–6 pierced in 2006 |
| M113 carriers hit by RPG, Vietnam | 1 rocket in 8–10 hits; 1 hit in 7 goes through; 0.8 casualties per penetration; 1 vehicle lost per 7 penetrations | R (second hand) | [K Troop, use of armour](https://www.ktroop.com/useofarmor.htm) |
| Russian 1st Guards Tank Army to 15 Mar 2022 | 268 killed or wounded (61 + 207) with 312 vehicles lost: 0.86 per vehicle; 23% of those casualties died; about a third of vehicles abandoned or captured | R / D | [Dupuy Institute, 2024](https://dupuyinstitute.org/2024/02/06/tank-losses-and-crew-casualties-in-the-russo-ukrainian-war/) |
| Track hit by an RPG or FPV | one hit can stop a tank (ukraine-performance.md 3); a mine almost always breaks the track†; rate for rockets: not found | R / R† / — | [US countermine study](https://apps.dtic.mil/sti/pdfs/AD0735350.pdf)† |
| Crew leaving a stopped tank | usual within moments of a mine or drone hit in filmed cases, for fear of the next one; no share published. About 21% of lost tanks were abandoned or captured (ukraine-performance.md 8) | R† / R | [Censor.net, T-90M crew](https://censor.net/en/videonews/3463784/crew_of_russian_t90m_proryv_tank_runs_away_through_forest_belt_after_arrival_of_ukrainian_drone_video)† |
| Anti-splinter liner | narrows the splinter cone to a third, a tenth as many pieces | R (maker) | Tankograd |

**How sure.** Good on two points: one penetration rarely finishes a tank, and when a T-72 or T-80 is lost it is more often than not by its own ammunition. The per-hit chances rest on Grau's "3–6" and are a range. Looked for and not found: shares by side, rear and roof; crew survival per FPV hit; time to burn; any measured rate of tracks broken by rockets.

---

## D. Small arms

### D1. Speed, energy, flight time and drop

Drop is below the line of the bore, flat fire, air at 15 °C. 5.45 is the Russian table; the others are computed with the standard G7 drag curve (D). The same method run for 5.45 (G7 0.168, 900 m/s) lands within 3% of the Russian speeds to 300 m, 5% at 500 m, and within 4% of its times.

| Round, muzzle | 50 m | 100 m | 200 m | 300 m | Tag |
|---|---|---|---|---|---|
| 5.45 ball, AK-74M, 900 m/s, 3.42 g | 846 m/s, 1,220 J, 0.06 s, 2 cm | 801, 1,089, 0.12, 6 | 709, 853, 0.25, 28 | 623, 657, 0.39, 69 | R MSAL; 50 m and drop D |
| 5.8 mm DBP10, QBZ-191, 915 m/s, 4.6 g, G7 0.193 | 874, 1,760, 0.06, 2 | 835, 1,600, 0.115, 6 | 757, 1,320, 0.24, 27 | 683, 1,070, 0.38, 64 | D; coefficient R [Wikipedia, 5.8×42](https://en.wikipedia.org/wiki/5.8%C3%9742mm) |
| 5.8 mm heavy ball, QBU-191, 895 m/s (the older QBU-88's figure), 5.0 g, G7 0.210 | 858, 1,840, 0.06, 2 | 822, 1,690, 0.12, 6 | 751, 1,410, 0.24, 28 | 683, 1,170, 0.38, 66 | D; same |
| 7.62×54R ball, PKM, 825 m/s, 9.6 g, G7 0.214† | 790, 3,000, 0.06, 2 | 755, 2,740, 0.13, 8 | 689, 2,280, 0.27, 33 | 625, 1,880, 0.42, 78 | D; coefficient R† [Snipers Hide](https://www.snipershide.com/shooting/threads/calculated-g7-bc-of-russian-lps-7-62x54r-ammo.7135719)† |
| the same, vehicle PKT, 855 m/s | 819, 3,220, 0.06, 2 | 784, 2,950, 0.12, 7 | 716, 2,460, 0.26, 30 | 651, 2,040, 0.40, 73 | D; speed WEG |
| 12.7×108 B-32, Kord, 840 m/s, 48.3 g | 813, 16,000, 0.06, 2 | 787, 15,000, 0.12, 7 | 737, 13,100, 0.25, 30 | 691, 11,500, 0.39, 72 | D / P (firing table not found; speed loss set at 0.065% a metre, the .50-class figure) |
| 12 gauge, 8.4 mm pellet, 400 m/s, 3.5 g each | 306, 164, 0.14, 9 | 235, 96, 0.33, 45 | — | — | D (ball, drag coefficient 0.55); muzzle speed R [maker's 1,325 ft/s](https://athlonoutdoors.com/article/00-buckshot-ammo-test/) |

| Effect | Value | Tag | Source |
|---|---|---|---|
| Short form for the engine | v(x) = v0 · e^(−kx), t = (e^(kx) − 1) ÷ (k · v0), drop ≈ ½ · 9.81 · t² | D | speeds and times within 3% of the rows above (k in F4); drop runs 5–12% high at 200–300 m. Air at −20 °C costs 5.8 mm 21 m/s at 300 m: ignore it |
| Crosswind 4 m/s | 2–3 cm at 100 m, 11 at 200, 23–26 at 300, 48–52 at 400 | R | MSAL |
| Rifle sighted for 300 m | +13 cm at 100 m, +16 at 200, 0 at 300, −43 at 400 | R | MSAL, AK-74 |

### D2. How far from the aim point

| Case | σ, mrad | Tag | Source |
|---|---|---|---|
| The weapon alone | M16A2 0.25; 5.8 mm DBP10 0.21 (R50 75 mm at 300 m). AK-74M, PKM, PKT, Kord: not found, take 0.5–0.6 | R / D / P | Weaver; Wikipedia, 5.8×42; 75 ÷ 1.18 ÷ 300 |
| Soldier on the qualification range, all errors | 1.9 at 50 m, 1.5 at 100, 1.2 at 200, 1.0 at 300; hits 90% at 50 m, 42% at 300 m | R | Weaver |
| Soldier in the worst field trial (quick fire, hurried) | 11.6 at 25 m, 7.8 at 50, 5.3 at 100, 3.6 at 200, 2.9 at 300: × 4 the calm figure at 50 m, × 3.5 at 100, × 3 at 200. What real combat does, the author says, nobody knows | R / D | Weaver |
| Order of stances | supported or prone, then kneeling, then standing; no σ by stance in an opened source | R† | a Japanese study and [NPS thesis](https://calhoun.nps.edu/entities/publication/3d99163a-e741-41d7-a9aa-0338fcc797dd)† |
| Trained police | hit with 18% of shots in gunfights, 30% when not shot at, mostly within 7 m; low light cuts hits by up to 30% | R† | [PolitiFact on the RAND study](https://www.politifact.com/factchecks/2018/may/25/shannon-watts/do-more-7-10-police-bullets-miss-their-mark-gun-co)† |
| Untrained civilian with a rifle | not found; twice a soldier's σ | P | gap between qualification and hurried fire is 3–4; a novice at rest sits between |
| Russian bursts | 15–25 rounds for a 90% chance on a single man out to 400–500 m | R | MSAL |
| Buckshot pattern | 18 in barrel, tight-wad load: 6 cm at 9 m, 14 cm at 15 m, 27 cm at 23 m. Rule of thumb for plain loads: 2.5 cm per metre. As σ: 3.2 and 7.5 mrad (widest pair of 9 pellets ≈ 3.7 σ) | R / D | Athlon; [Shooting Illustrated](https://www.shootingillustrated.com/content/tips-techniques-for-defensive-shotgun-patterning)† |

Chance of hitting a standing man (0.5 × 1.7 m) and a man at a window (0.5 × 0.6 m), aimed at the middle (D, two independent axes):

| σ, mrad | Man at 25 / 50 / 100 / 200 / 300 m | Window figure at the same |
|---|---|---|
| 1.5 | 100 / 100 / 90 / 59 / 40% | 100 / 100 / 86 / 41 / 21% |
| 2.5 | 100 / 95 / 68 / 35 / 19 | 100 / 94 / 53 / 17 / 8 |
| 4 | 99 / 79 / 45 / 17 / 9 | 98 / 68 / 26 / 7 / 3 |
| 8 | 79 / 45 / 17 / 5 / 2 | 68 / 26 / 7 / 2 / 1 |
| 12 | 59 / 27 / 9 / 2 / 1 | 41 / 12 / 3 / 1 / 0 |

### D3. In the dark, without a device

| Quantity | Value | Tag | Source |
|---|---|---|---|
| Single soldier seen, grass / bare ground | starlight 25 / 30 m; half moon 60 / 35; full moon 75 / 50 | R (Japanese school, 1930s) | [AD0438001](https://archive.org/stream/DTIC_AD0438001/DTIC_AD0438001_djvu.txt) |
| Still man recognised half the time | no moon 25–27 m; full moon about 80 m. Standing men 6–18 m farther than kneeling, those 8–23 m farther than prone | R | [AD0627217](https://archive.org/stream/DTIC_AD0627217/DTIC_AD0627217_djvu.txt) |
| Sights or pointing | at 50 and 75 m pointing hits more than using the sights until between half and full moon | R | [AD0627219](https://archive.org/stream/DTIC_AD0627219/DTIC_AD0627219_djvu.txt); hit shares only in graphs |
| Belt-fed gun at night | useful to 300 m (PKM), against 1,000 m by day | R | WEG |
| Over snow | not found; take half again as far | P | a dark figure on a bright ground |

### D4. Which round gets through what

| Round | Plate, test figure | Tag | Source |
|---|---|---|---|
| 7.62×54R B-32 (AP) | 10 mm armour at 200 m; so 12 at 100, 8.6 at 300 | R / D | WEG; × (speed ratio)^1.5 |
| 12.7 B-32 | 13 mm armour at 1,000 m (20 at 500 m, destruction.md 2a); another line gives only 20 mm of harder plate at 100 m | R | WEG; [Wikipedia, 12.7×108](https://en.wikipedia.org/wiki/12.7%C3%97108mm) |
| Ball on armour plate | divide the mild-steel figures of destruction.md 2a by about 2.5: 5.45 and 5.8 mm 6 mm at 100 m, 4 at 300; 7.62R ball 5 at 100, 3 at 300 | P | armour plate is 2–3 times as hard |

| Target | 5.45, 5.8 | 7.62 ball | 7.62 AP | 12.7 B-32 | Tag |
|---|---|---|---|---|---|
| BTR-82A upper side | no | no | at under 100 m | yes, to 1,000 m | D from A3 and above |
| BTR-82A lower side, rear | no | no | to about 300 m | yes | D (published: safe only from 750 m) |
| BTR-82A front | no | no | no | no at 100 m or more | R |
| BMP-3 side | no | no | no | inside about 500 m | D (19 mm) |
| BMD-4M side, no kit | no | no | to about 100 m | yes | P ("bullet-proof", 13.5 t) |
| Tigr-M body, CSK-181 body | no | no (CSK-181: only from 150 m) | yes, to about 300 m | yes | R / D |
| Glass of either | star and go blind after 3–5 hits close together | same | through on the second | through | P |
| ZBL-08, ZBD-04A side | no | no | no | no at 100 m; ZBD-04A not at all | R |

Tyres are pierced by every round here. Run-flats carry on for about 80 km at 80 km/h in civil types ([Wikipedia, run-flat tyre](https://en.wikipedia.org/wiki/Run-flat_tire), R); a BTR-80A can carry bullet-resistant tyres and many types pump them up on the move (R, WEG). Sights and periscopes: count any rifle round on the glass as breaking it (P, no measured rate). Blinding the crew: smoke and dust blind an armoured crew easily (R, FM app. C); in Central Asia rockets that did not pierce the tank still took away its sight (R†, Australian Army Journal). Small-arms fire on periscopes as a tactic, with a success rate: not found.

**How sure.** Speeds and times to 300 m are good to 3–4%, except 12.7 mm, which rests on a class value. Dispersion of a calm and a hurried soldier is measured; stance, civilian and machine-gun values are play choices fitted between those two. Night distances agree across two old armies. Ball through armour plate is the weakest table here.

---

## E. Firing out of a room

### E1. Back blast

| Weapon | What is published | Tag | Source |
|---|---|---|---|
| US tests, 1975 (LAW, Dragon, TOW) | from masonry, frame and bunker rooms: no serious hazard, hearing the worst of it; dust and smoke fill the room. Safest place for others: against the wall the weapon fires through | R | FM ch. 7 §7-5b |
| Room needed, manual one | ceiling 2.1 m, floor 4.6 × 3.7 m (36 m³), 1.9 m² of opening behind or beside, such as an open door; glass out, loose things out, nobody behind the tail | R / D | FM ch. 7 |
| Room needed, manual two | LAW 3.7 × 4.6 m with 2.4 m ceiling (41 m³); AT4 5.2 × 7.3 m (92 m³); 1.9 m² opening directly behind; no wall within 5 m behind or beside (the LAW room itself breaks that rule). An AT4 in less "can kill you", or deafen | R / D | FM 3-23.25 §6-9 |
| RPG-7 | guides disagree: "No" for firing inside a building (WEG); can be fired safely from inside, with 2 m clear behind (TRADOC 3); at least 3 m behind (a dealer's primer, which also tells of a man blown out of a window). In the open: danger 30 m back over 70°. Muzzle at least 20 cm clear of cover | R | WEG; TRADOC 3; [SA Defense Journal](https://sadefensejournal.com/the-rpg-7-system-primer/4) |
| RPO-A | rooms of 60 m³ or more, or a barrier behind; the later Bur 30 m³ | R | WEG; [Wikipedia, RPO-A](https://en.wikipedia.org/wiki/RPO-A_Shmel) |
| PF-98 | not found; treat as AT4 or worse (bigger charge, 120 mm) | P | |
| HJ-12 | made for firing from buildings and bunkers; room size not found | R / P | Wikipedia, HJ-12 |
| A Heihe room | 12 m² × 2.7 m = 32 m³ (destruction.md 4d): under every figure above except the Bur's, unless a door or window behind is open | D | |

### E2. Window geometry

| Window | Arc left to right, shooter 1 / 2 / 3 m back | Street width covered at 100 m | Tag |
|---|---|---|---|
| 1.2 m wide | 62 / 33 / 23° | 121 / 61 / 41 m | D |
| 1.5 m wide | 74 / 41 / 28° | 152 / 77 / 52 m | D |
| Downward, gun 0.4 m above the sill | 22 / 11 / 8° | from the 3rd floor (7 m up) the nearest street that can be hit is 17 / 35 / 52 m away | D |

Arc = 2 · atan(w ÷ 2d); the same cone is where you can be seen from. Standing back costs view and buys cover at the same rate: at 3 m a watcher must be inside 23–28° instead of 62–74°. It also costs light: inside a dark room behind a lit street, a man 3 m back is in shadow by day (P).

| Quantity | Value | Tag | Source |
|---|---|---|---|
| What the shooter shows | at the sill: head, shoulders, arms, about 0.5 × 0.6 m. 2–3 m back: the same figure, seen only from the cone | D / P | |
| Flash and noise of a rifle or machine gun from a dark room at night | distance seen or heard: not found in an opened source. Use: flash seen by anyone inside the cone, to the limit of sight along the street; at 2 m back or more nobody outside the cone sees it, only the lit window. Noise as for any shot outside, no direction beyond "that building" for those outside the cone | — / P | geometry above; a room hides the point of light, not the sound |
| RPG from a window | smoke and dust hang at the window for up to 8 s and mark it | R | TRADOC 3 |

**How sure.** The two US manuals and the 1975 tests are firm for American rockets. For the RPG-7 the sources contradict each other outright, so the rule below is a compromise. PF-98 is a guess. Geometry is exact for a thin wall: a 490 mm wall trims the 62° arc at 1 m to about 44° (D: 2 · atan(0.6 ÷ 1.49)).

---

## F. Numbers to take

### F1. Protection by zone

CE in mm as **bare / with its ERA against a single charge**, then the share of that zone the ERA covers. A tandem round meets the bare figure plus a quarter of the ERA's addition (P: "largely cancels"). K-1 adds 400, K-5 and Relikt 600 on sides (claims, A5), which makes a PG-7VL about an even chance on a K-1 side and a loser on a Relikt one. Each ERA hit spends that block: the same spot is bare afterwards. Side values are for a square hit; multiply plate by 1 ÷ cos(angle) up to × 2.5.

| Vehicle | Hull front | Turret front | Hull side | Turret side | Rear | Roof, engine deck | Front KE hull / turret | Tag |
|---|---|---|---|---|---|---|---|---|
| T-72B3 (2016) | 500 / 950, 80% | 650 / 1,150, 70% | 80 / 680, 65%; bars on the rest | 100 / 700, 60% | 45, bars | 30 / 25; turret roof front half +400 | 690 / 780 | R / D |
| T-80BVM | 600 / 1,050, 80% | 700 / 1,200, 70% | 80 / 680, 60% | 100 / 700, 60% | 45, bars | 30 / 25 | 700 / 780 | P on T-80U |
| T-90M | 600 / 1,200, 85% | 900 / 1,500, 85% | 80 / 680, 70% | 120 / 720, 80% | 45, bars; turret box 60 | 40 / 25, turret roof +400 on 60% | 800 / 1,100 | R claims, cut by a fifth |
| T-62M | 450 / 850, 50% | 450 / 850, 50% | 79 / 480, 40% | 153 / 550, 40% | 46; turret 97 | 35 / 25 | 350 / 380 | R / D |
| TOS-1A | 560, none | launcher 10 | 80, none | launcher 10 | 45 | 30 / 25 | 500 / — | R; launcher P |
| BMPT | 500 / 1,100, 90% | gun mount 10 | 80 / 680, 85% | gun mount 10 | 45, bars | 30 / 25 | 690 / — | R / D |
| ZTZ-99A | 600 / 1,150, 85% | 750 / 1,250, 85% | 80 / 480, 40% | 100 / 600, 60% | 45 | 35 / 25 | 750 / 850 | P on T-90A |
| ZTZ-96B | 500 / 900, 80% | 600 / 1,000, 80% | 80 / 480, 30% | 100 / 500, 50% | 45 | 30 / 25 | 600 / 700 | P on T-72B |
| ZTQ-15 | 350 / 750, 70% | 400 / 800, 70% | 40 / 440, 40% | 50 / 450, 50% | 25 | 20 / 15 | 400 / 450 | P by mass |

Lower third of every tank side, behind the wheels: 20 mm plate, no ERA, but count the wheel as 100 mm CE (P).

Light vehicles, in mm of armour steel against bullets and cannon. Shaped charges of 250 mm and more go through every zone.

| Vehicle | Front | Side upper / lower | Rear | Roof | Turret or mount | Tag |
|---|---|---|---|---|---|---|
| BMP-3 | 50 | 19 / 19 | 19 | 7 | 35 front, 19 side | R / D |
| BTR-82A | 26 | 12 / 8 | 8 | 6 | 8 | R / D |
| BMD-4M | 35 | 12 / 12 | 10 | 6 | 35 front, 12 side | P |
| Tigr-M | 8 | 8, glass 8 | 8 | 6 | gunner open | R / P |
| ZBD-04A | 50 | 36 / 30 | 12 | 10 | 13 | R / D (14.5 mm: 30 mm at 500 m, so about 36 at 200) |
| ZBL-08 | 35 | 28 / 25 | 25 | 10 | 25 | R / D |
| PGZ-09 | 32 | 12 / 12 | 12 | 8 | 10 | R / P |
| CSK-181 | 6 | 6, glass 6 | 6 | 5 | gunner open or remote | R† / P |

### F2. Penetration

Roll each hit × 0.85–1.15 (P). Shaped charges do not lose by range.

| Weapon | mm | Notes | Tag |
|---|---|---|---|
| PG-7VL, also on an FPV | 500 | single charge | R |
| PG-7VR, also on an FPV | 600 | tandem | R |
| PF-98 | 800; multi-purpose 400 | tandem; shortest 40 m | R |
| HJ-12 | 1,100 | tandem, hits the roof; shortest 75 m | R |
| Lancet-3 | 280 | comes at the side or roof | P |
| RPO-A | 0; light vehicle lost 70% of hits | tank: sights and crew stunned, 10% engine fire | R / P |
| Hand grenade | 5 | sights 10%; through a hatch, the whole crew | P |
| Petrol bottle | 0 | on the engine deck: engine fire 30% after 20–60 s; elsewhere sights 20% for a minute | P |
| 125 mm APFSDS / HEAT / HE | 600 / 650 / 50 | HE on any zone: sights 40%, track 25% if low | R / R / P |
| 115 mm / 105 mm APFSDS | 240 / 500 | | R |
| 100 mm HE / missile | 25 / 700 | | R |
| 30 mm AP / HE | 50 at 200 m, 44 at 500, 38 at 1,000; HE 10 | 35 mm sub-calibre: 90, 85, 80 | R / D / P |
| 12.7 B-32 | 24 at 100 m, 22 at 300, 20 at 500, 13 at 1,000 | | R / P (capped below the 28 the formula gives) |
| 7.62 AP / ball | 12, 10, 8.6 / 5, 4, 3 at 100, 200, 300 m | | R / P |
| 5.8 and 5.45 | 6, 5, 4 at the same | | P |

### F3. After a penetration

Chance per penetrating hit. Rows can happen together; roll each.

| Zone | Ammunition explodes | Fire | Stopped | Gun out | Turret drive out | Each crew member hit | Tag |
|---|---|---|---|---|---|---|---|
| Track and wheels (no penetration needed) | — | — | 50% | — | — | — | P |
| Lower side, jet past the wheel | 25% | 10% | 25% | 5% | 20% | 30% | D / P |
| Hull side, fighting compartment | 25% | 15% | 20% | 5% | 25% | 35% | D / P |
| Hull front | 10% | 15% | 40% | 5% | 10% | driver 70%, others 15% | P |
| Turret side or front | 20% | 10% | 5% | 25% | 35% | 35% | D / P |
| Turret roof | 25% | 10% | 5% | 15% | 30% | 40% | D / P |
| Engine, rear, engine deck | 3% | 35% | 70% | 0 | 10% | 5% | P |

- Check: a rocket aimed at the middle of a tank's side at 100 m lands 37% on wheels and lower hull, 32% on upper hull, 24% on the turret, 7% misses (D, σ 6 mrad). Weighted, one hit that gets through sets off the ammunition about 15% of the time, inside the 10–20% of section C.
- Multiply the ammunition column by 0.45 for T-90M, 0.3 for T-62M (R, the photographed shares) and ZTQ-15 (P, blow-out box); 1.0 for T-72B3, T-80BVM, ZTZ-96B, ZTZ-99A; 0.6 for BMPT (P).
- Light vehicles per shaped-charge penetration: lost outright 15% without gun ammunition inside (R, M113: 1 in 7), 25% BTR-82A, 40% BMP-3, BMD-4M, ZBD-04A with 100 mm shells under the turret (P). Casualties 0.8 per penetration for a half-empty carrier, 1.5 for a full one (R / P).
- Of crew hit, 25% die at once (D, 23%). All die if the ammunition explodes; give 5–10 s of jetting fire first in half the cases, when men by an open hatch get out (P).
- Fire becomes a total loss after 60–120 s unless the crew stays to fight it (P). The wreck burns 1–2 h (P).
- A crew whose vehicle is stopped under fire leaves 70% of the time, within 10–40 s, sooner after a second hit (P; a fifth to a third of losses were abandoned or captured).

### F4. Bullet flight

| Weapon | v0 m/s | k per m | Mass g | Energy at 100 / 300 m | Tag |
|---|---|---|---|---|---|
| AK-74M | 900 | 0.00123 | 3.42 | 1,090 / 660 J | R |
| QBZ-191 | 915 | 0.00097 | 4.6 | 1,600 / 1,070 | D |
| QBU-191 | 895 | 0.00090 | 5.0 | 1,690 / 1,170 | D |
| PKM | 825 | 0.00093 | 9.6 | 2,740 / 1,880 | D |
| PKT | 855 | 0.00091 | 9.6 | 2,950 / 2,040 | D |
| Kord 12.7 | 840 | 0.00065 | 48.3 | 15,000 / 11,500 | P |
| Saiga-12, each of 9 pellets | 400 | 0.0054 | 3.5 | 96 / — | D |
| 30 mm AP | 970 | 0.0004 | 400 | 174,000 / 150,000 | D |
| RPG-7 | time table in B1; wind 2.2 mrad per m/s, into the wind | | | | D |

### F5. Spread: σ in mrad, each axis

| Weapon | Resting on a sill, prone | Kneeling | Standing | Walking | Tag |
|---|---|---|---|---|---|
| QBZ-191, AK-74M, one shot | 1.5 | 2.5 | 4 | 12 | R (first) / P |
| the same, burst, from the second round | 4 | 6 | 10 | 20 | P |
| QBU-191 | 0.7 | 2 | 3.5 | 12 | P |
| PKM, bursts | 2.5 on bipod | 8 | 15 | 25 | P |
| PKT, Kord on a vehicle | 1.2 halted, 4 moving | | | | P |
| Saiga-12 pattern, added to the aim | 7.5 (tight wad 3.2) | same | same | same | D |
| RPG-7 | 6 to 100 m, 8 at 200, 9 at 300, 11 at 400 | same | same | not possible | R / D |
| PF-98 on tripod | 3 | | | | P |

Multiply (P unless marked): shot at or hurried × 3 (R, 3–4); untrained civilian × 2, but never more than × 5 in all; out of breath × 1.5; cold hands below −20 °C × 1.3. Dark without a device: target seen to 30 m under stars, 80 m under a full moon, half again over snow; use σ 12 whatever the stance, since the sights cannot be seen (R that pointing beats aiming; P the value).

### F6. Firing from a room

| Rule | Value | Tag |
|---|---|---|
| Rifles, machine guns | only through openings; arc = 2 · atan(w ÷ 2d) less the wall's thickness; standing 2–3 m back, seen only from inside that arc | D |
| RPG-7 | clear space behind the tail 3 m or more, and a door or window open behind or a room of 35 m³ or more: ringing ears only. 2–3 m, or closed and smaller: 25% of health, deaf for a minute, loose things thrown. Under 2 m, or anyone else standing within 2 m behind the tail: badly burned | R (2 m, 3 m, 36 m³) / P |
| PF-98 | never in a flat's room (needs 90 m³ and 5 m behind); else as RPG-7 under 2 m | R by AT4 / P |
| RPO-A | 60 m³, or a doorway or hole behind | R |
| HJ-12 | any room with 2 m behind; target at 75 m or more | R / P |
| Muzzle; after any rocket | RPG-7 muzzle 20 cm clear of the frame; window marked by smoke for 8 s, room full of dust for a minute (P) | R / P |

**How sure, overall.** Firm: plate of the T-72 and T-62, PG-7VL and PG-7VR against bare sides, the RPG-7 hit table, rifle speeds and flight times, calm and hurried dispersion, American enclosure rules. Soft: anything marked P above, all Chinese tank armour, ERA against tandem rounds on the side, every "after a penetration" percentage, the 12.7 mm drag, ball rounds against thin armour, and stance-by-stance spread.
