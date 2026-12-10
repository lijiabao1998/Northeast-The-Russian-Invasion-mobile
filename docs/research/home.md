# Home and making things: windows, stoves, water, light, the door, hiding, noise

Research for 東北：俄羅斯入侵 (long-term survival), for the layer where the player gathers materials and tools and makes and fits things at home. Compiled 2026-12-10. It sits next to [`living.md`](living.md) (cold, fuel, water, the body) and [`occupation.md`](occupation.md) (what the occupation does).

## How to read this file

Every number has one tag:

- **R**: the source gives it.
- **D**: derived here. The working is shown.
- **P**: no source found, or the source gives only the shape. A suggestion for play.

A **†** after a link means the page was not read in full. It was seen only as a search snippet, an abstract, or a page that refused the fetch. Pages without † were opened and read through a fetch tool, which returns a summary, so the wording here is paraphrase.

Reused from `living.md`, not redone:

- **Room heat need (§5d).** An 18 m² room at 15 °C in an old block at −25 °C needs 1.44 kW. That is wall 484 W, window 302 W (2.7 m² at 2.8 W/m²K) and air 651 W at 1.0 air change an hour. The same room with a single-glazed steel window needs 1.85 kW.
- **Flat and window conductance (§3d).** A whole flat is about 129 W/K. A whole 1.5 × 1.5 m window gone adds 700–790 W/K. One 0.5 × 0.5 m pane gone adds about 50 W/K, which is about 40% more loss.
- **Flat time constant (Suggested game numbers, Flats).** β is 60 h, with multipliers. The game's `broken_window_mul` is the extra loss: +5.67 for a whole window gone.
- **Stove and wood (§5a, §5b, Fuel).** Stove efficiency is 50% (P). Air-dry wood gives 14.7 MJ/kg, so a 4.5 kW stove burns about 2.2 kg of wood an hour. Furniture masses are in §5c.
- **Single glazing (§3f).** A single-glazed metal window is 6.6 W/m²K; an old double-sash window is 2.5–3.0 W/m²K.
- **Snow to boiling water (`occupation.md` §4).** About 0.75 MJ per litre from 0 °C.

---

## 1. Windows against cold

### 1a. Film, sheeting, curtains

| Quantity | Value | Tag | Source |
|---|---|---|---|
| Single-glazed sash window, measured | U = 4.5 W/m²K. Draught-proofing cut its air leakage by 86% and left U unchanged | R | [Baker, *Thermal performance of traditional windows*, Historic Scotland Technical Paper 1, 2008](https://app-hes-pubs-prod-neu-01.azurewebsites.net/api/file/786682a0-6416-4524-be69-a59400beb5ee) (tests at the National Physical Laboratory) |
| Cut in heat loss through the glass | heavy curtains 14%; roller blind 22%; Victorian blind 28%; timber shutters 51%; insulated shutters 60%; secondary glazing 63%; secondary glazing plus curtains 66% | R | same. Its table of estimated U-values (curtains 5.4 → 3.2) does not match the 14%; use the percentages |
| Heavy curtains on a timber sash window | 41% less loss | R | [English Heritage, timber sash window research, 2009](https://historicengland.org.uk/research/results/reports/7272/ResearchintotheThermalPerformanceofTraditionalWindows_Timbersashwindows)† |
| Ordinary drapes | up to 10% less loss from a warm room; tight cellular shades 40% or more | R | [US DOE Energy Saver, window attachments](https://www.energy.gov/energysaver/energy-efficient-window-attachments)† |
| Shrink film in a test house | centre-pane U from about 4.1 to 3.0 W/m²K, 26–28% less; paid for by the film's maker; the glazing type was not confirmed | R | [Fitton, *Testing of Stormguard secondary glazing film*, University of Salford Energy House, 2014](https://salford-repository.worktribe.com/output/1326689/testing-of-stormguard-secondary-glazing-film)† |
| Film trial in 8 houses | U assumed to fall from 6.9 to 4.2 W/m²K (39% less), not measured; inner surface 0.7 °C warmer by thermal camera; film peeled off dirty or old-paint frames | R | [Sustainability Victoria, *Window Film Secondary Glazing Retrofit Trial*, 2017](https://cdn.shopify.com/s/files/1/0252/0216/3765/files/Window-Film-Secondary-Glazing-Retrofit-Trial-February-2017.pdf) |
| Film kit | adds "about R-1" (US units, 0.18 m²K/W) | R (claim, no study cited) | [Green Building Advisor, 2011](https://greenbuildingadvisor.com/article/plastic-film-kits-insulated-shades-and-interior-storm-windows) |
| Still air layer, horizontal heat flow | 10 mm 0.15, 15 mm 0.17, 25 mm or more 0.18 m²K/W; surface resistance inside 0.13, outside 0.04 | R | [ISO 6946:2007, Tables 1–2 (sample pages)](https://cdn.standards.iteh.ai/samples/40968/eef030b005bd4146b90cddaf78c64f06/ISO-6946-2007.pdf) |
| Film over glazing, ideal | single glazing 6.6 → 3.1 W/m²K (−53%); old double sash 2.8 → 1.9 (−32%) | D | 1/(1/6.6 + 0.17) = 3.1; 1/(1/2.8 + 0.17) = 1.9. The measured cuts (26–39%) are smaller: frame, edges and gaps |
| One film sheet alone across an empty opening | U ≈ 5.9 W/m²K | D | 1/(0.13 + 0.04); the film itself adds nothing |
| Time to fit one window kit | about 15 minutes, beginner level; a whole house "1 day" | R | [Family Handyman, 2022](https://familyhandyman.com/project/how-to-install-a-window-insulation-kit); [ENERGY STAR](https://www.energystar.gov/saveathome/seal_insulate/plastic-over-windows) |
| Film overlap on the frame | at least 25 mm on every side | R | [Frost King kit instructions](https://images.homedepot-static.com/catalog/pdfImages/cf/cfc535e0-9a12-42ce-860f-580ff4dff2c4.pdf); Sustainability Victoria, above |
| Ukraine emergency shelter kit | clear window plastic 3 × 10 m, 0.15 mm, UV-stabilised; 2 OSB sheets 2.5 × 1.25 m, 10 mm; 10 battens 25 × 100 × 2,000 mm; nails 60 × 2.5 mm (0.1 kg) and 100 × 4.5 mm (0.2 kg); foam 850 ml. The kit says it is not a winterisation solution | R | [Shelter Cluster Ukraine, Standard Emergency Shelter Kit Rev01, 22 Dec 2023](https://s3.eu-west-1.amazonaws.com/sheltercluster.org/public/docs/ESK%20composition.%20Rev01_22_12_2023.pdf) |
| Torn film | occupied Mariupol, December 2022: one flat fell to 3 °C after wind tore the plastic film on its windows | R, single | `occupation.md` 3.11 ([Meduza, 6 Dec 2022](https://meduza.io/en/feature/2022/12/06/we-ve-been-left-to-die)) |

### 1b. Ukrainian advice with the heat off

| Quantity | Value | Tag | Source |
|---|---|---|---|
| Interior Ministry, outages over 2 days | seal windows and doors; insulate the entrance door; put the family in one room and close the others | R | [MVS on kmu.gov.ua, 7 Nov 2022](https://www.kmu.gov.ua/news/rekomendaciyi-mvs-yak-diyati-yakshcho-dovgo-nemaye-svitla-ta-tepla-v-period-opalyuvalnogo-sezonu) |
| State Agency for Energy Efficiency | old windows lose up to 10% of a home's heat; gaps round windows and doors are 15–25% of winter loss, to be sealed with tape, foam or rubber; curtains shut at night and on dull days | R | [«Поради з енергоефективності…», kmu.gov.ua, 21 Oct 2022](https://www.kmu.gov.ua/news/porady-z-enerhoefektyvnosti-iak-zberehty-teplo-vzymku-ta-zaoshchadyty-na-opalenni) ("Energy-efficiency tips: keeping heat in winter"). No mention of film |

### 1c. What it does to the living.md room

| Quantity | Value | Tag | Source |
|---|---|---|---|
| Film and taped gaps, old double sash | 1.44 → 1.08 kW: heat loss × 0.75, β × 1.33 | D | window U 2.8 × 0.75 = 2.1 (P inside the measured 26–39%): 2.7 × 2.1 × 40 = 227 W. Half the room's air change comes through window gaps (P) and sealing stops 86% of it (Baker 2008): 1.0 → 0.57 /h, air 371 W. 484 + 227 + 371 = 1,082 W |
| Same, single-glazed steel window | 1.85 → 1.32 kW: loss × 0.71, β × 1.4 | D | U 6.6 × 0.65 = 4.3 (P): window 464 W; air 371 W |
| Heavy quilt over the window, no film | 1.44 → 1.36 kW: loss × 0.95 | D | window loss −25% (P between the measured 14% and 41%): −75 W |
| Film, taped gaps and a quilt | 1.44 → 1.03 kW: loss × 0.71, β × 1.4 | D | window 2.1 × 0.75 = 1.6 W/m²K: 170 W; air 371 W |

**How sure.** The curtain and draught-proofing figures are measured (Historic Scotland). The film figures are a sponsored test seen only as a snippet and an assumed U, so the 25% cut is P. No measured figure was found for a blanket or quilt hung over a window, no maker's percentage for 3M or Frost King kits, no Chinese source with numbers for 封窗 plastic sheeting, and no official Ukrainian advice that names shrink film. The air-change split is the weakest step. Sealing gaps does more than the film itself.

---

## 2. Broken windows and boarding up

| Quantity | Value | Tag | Source |
|---|---|---|---|
| US Fire Administration board-up | ½ in (12.7 mm) CDX plywood, one sheet per window; nails every 12 in (305 mm) round the frame, or screws at least 3 in long at 4 in centres; no particleboard | R | [USFA (FEMA), *Board Up Procedures*, Apr 2018](https://www.usfa.fema.gov/downloads/pdf/publications/board-up-procedures.pdf) |
| Hurricane shutters | at least ⅝ in (16 mm) plywood; OSB must be 30% thicker; plywood shutters a "last resort" for weight and labour | R | [University of Florida IFAS, ABE376, 2005](https://journals.flvc.org/edis/article/download/116687/114866/168693) |
| Overlap and spacing | board 4 in (100 mm) wider than the opening on each side; fixings 2 in from the edge, then every 12 in | R | [FLASH, *Emergency Board Up*](https://flash.org/hurricanestrong/wp-content/uploads/12/2025/05/5-9-25-Emergency-Board-Up-Final.pdf) |
| Time per window | about 30 minutes, firms' estimate | R† | Angi and Glass Doctor pages, search snippets only (both refused the fetch). No official source gives a time |
| Panel masses | spruce plywood 460 kg/m³: 12 mm 5.5 kg/m², 15 mm 6.9; OSB/3 600 kg/m³, thermal conductivity 0.13 W/m·K | R | [Metsä Wood spruce plywood datasheet](https://www.metsagroup.com/contentassets/832493da2a7142c5906ef197409c5579/metsa-wood-spruce-product-datasheet-en.pdf); [EGGER OSB 3 datasheet, 2022](https://forest.one/media/sparsh/product_attachment/EGGER_-_OSB_TDS.pdf) |
| Common Chinese sheet size | 1,220 × 2,440 mm | R† | [汉典, 胶合板](https://www.zdic.net/hant/胶合板)† ("plywood"). GB/T 9846-2015 itself was not read |
| A 1.5 × 1.5 m board | 12 mm plywood 12.4 kg, 12 mm OSB 16.2 kg; with 100 mm overlap (1.7 × 1.7 m) 15.9 and 20.8 kg | D | 2.25 m² or 2.89 m² × 5.5 or 7.2 kg/m² |
| Cutting it from one sheet | one 1,220 × 2,440 sheet covers one such window, with one joint | D | 1.22 × 1.7 m piece plus a 0.48 m strip pieced from the offcut; 2.89 m² < 2.98 m² |
| Nails | about 30, about 70 g of 60 × 2.5 mm nails | D | perimeter 6.8 m ÷ 0.305 m = 22, plus 6–8 on a batten over the joint; 2.3 g a nail (π · 1.25² mm² · 60 mm · 7.85 g/cm³). The shelter kit's 0.1 kg is about 42 nails |
| 12 mm OSB across an empty opening | U ≈ 3.8 W/m²K | D | 1/(0.13 + 0.012/0.13 + 0.04) = 1/0.262 |
| Boarded window, whole | about 13 W/K (board 8.6, edge gaps about 4), against 700–790 W/K open and 6.3 W/K for the intact double sash. Flat loss × 1.05 | D | 2.25 × 3.8 = 8.6; gaps 3 mm round 6 m ≈ 0.02 m² (P), scaled from one pane (50 W/K per 0.25 m², living.md §3d); (129 − 6.3 + 13) ÷ 129 = 1.05 |
| Film only across an empty opening | about 15 W/K: thermally like the board until the wind tears it | D | 2.25 × 5.9 = 13 W/K plus taped edges |
| Reported | Sievierodonetsk's second occupation winter with blown-out windows still unreplaced | R† | `occupation.md` 3.11 (KHPG) |

**How sure.** The board specifications are official hurricane guidance and the panel data come from makers' datasheets. Two things are not sourced. No time study for a lone person boarding a window was found: 30 minutes is firms' marketing, and they work in pairs with power drivers. No source covers fixing to Chinese windows either, which sit in brick or concrete reveals in steel, wood or uPVC frames. There the board goes on with masonry nails (水泥钉), or is held by battens wedged across the reveal, like USFA's braces. That method is P.

---

## 3. Tape on the glass against blast

| Quantity | Value | Tag | Source |
|---|---|---|---|
| Britain, July 1940 | thin paper strips not recommended; heavy paper fixed with proper adhesive gives some protection against distant bombs | R | [Hansard, 3 Jul 1940](https://api.parliament.uk/historic-hansard/commons/1940/jul/03/air-raid-precautions-protection-of-glass) |
| Britain, September 1940 | textile strips pasted close together, or net or fabric glued over the whole pane, effective; brown paper strips less so | R | [Hansard, 19 Sep 1940](https://api.parliament.uk/historic-hansard/commons/1940/sep/19/window-protection) |
| Taped windows in storms | no protection against wind-blown debris | R | [NOAA JetStream, tropical cyclone safety](https://www.noaa.gov/jetstream/tc-safety)† |
| Ukraine's State Emergency Service (ДСНС) | impact-resistant film 115–300 µm over the whole inner pane; tape will not hold all the fragments; plywood gives no guarantee; get behind two walls, stay below window level, cover your head | R | [Telegraf, «Плівка, скотч чи фанера…», updated 24 Oct 2026](https://news.telegraf.com.ua/ukr/obshhestvo/5953416-plivka-skotch-chi-fanera-shcho-naykrashche-dlya-vikon-na-vipadok-obstriliv) ("Film, tape or plywood: what is best for windows under shelling") |
| US federal buildings | film at least 7 mil (178 µm), or 4 mil (102 µm) if made for it; bare annealed glass unacceptable | R | [GSA P100, 2005](https://gsacriteria.tpub.com/p100/p1000250.htm) |
| UK security guidance | anti-shatter film and bomb-blast net curtains count as mitigation, not protection; film 100–375 µm | R† | [NPSA EBP 08/13](https://www.npsa.gov.uk/system/files/documents/npsa-ebp-08-13-use-of-asf-and-bbnc.pdf)† |
| Where glass hurts people | Oklahoma City 1995, buildings away from the target: more than a quarter of glass-injury victims within 1.5 m of a glazed wall, nearly half within 3 m | R† | [Norville et al., *Glass-related injuries in Oklahoma City bombing*, J. Perf. Constr. Facil. 13(2), 1999](https://ascelibrary.com/doi/10.1061/(ASCE)0887-3828(1999)13:2(50))† |

**How sure.** The pattern is consistent across 1940 Britain, US storm guidance and Ukraine in 2026: strips of tape do little. Covering the whole pane (film, fabric, close-set strips) holds the fragments. Distance from the window matters most. Not found: Israel's Home Front Command on tape, or any measured injury reduction by tape. The multipliers below are P.

---

## 4. Improvised stoves

### 4a. Output, burn rate, flue

| Quantity | Value | Tag | Source |
|---|---|---|---|
| Small sheet-steel stove, Termofor «Золушка» | 4 kW, heats 50 m³, 80 mm flue, 27 kg, logs to 40 cm | R | [Onliner catalogue](https://catalog.onliner.by/stove/termofor/term_zolushka) |
| Cast-iron burzhuika TST025L | 4.5 kW, 39 kg, 115 mm flue | R† | living.md §5a |
| Small stove, ТМФ «Огонь-Батарея 5» | 120 mm flue, 35 L firebox, up to 100 m³ | R† | [21vek listing](https://www.21vek.by/heating_stoves/5_0443.html)† |
| 50 L gas cylinder as a stove body | about 300 mm across, 850 mm tall, wall about 4 mm | R† (weak) | [how-to page](https://gameasphalt.ru/en/kak-svarit-pech-iz-gazovogo-ballona-reaktivnaya-pech-iz-gazovogo/)† |
| Cylinder stove in a garage | holds +15 °C at −25 °C outside | R† (one owner's claim) | [drive2.ru](https://www.drive2.ru/b/517323795355140809/)† |
| Kharkiv heat utility's pipe stoves | made from scrapped 426 mm heating-main pipe, 65 cm long, logs to 50 cm, 70 kg; 320 made since September 2022; each heats about 100 m² | R; area R† | [Objectiv, 28 Nov 2022](https://www.objectiv.tv/uk/objectively/2022/11/28/burzhujki-iz-trub-teplotrass-v-harkove-soobshhili-o-rezultatah-proizvodstva); [Suspilne](https://suspilne.media/317472-u-harkovi-vigotovlaut-burzujki-zi-spisanih-trub-reportaz/)† |
| Wood burned against output | at 80% efficiency and 4 kWh/kg: 4 kW 1.25 kg/h, 8 kW 2.5 kg/h. Wood: fresh-cut about 2 kWh/kg, one year dried 3–3.5, two years about 4 | R | [Telegraf, «Камін вас розорить?…», 2026](https://news.telegraf.com.ua/obshhestvo/5952543-kamin-vas-rozorit-skilki-drov-vin-zidae-za-vechir-i-yakiy-zapas-potriben-na-zimu) ("Will a fireplace ruin you?") |
| US test burn-rate classes | under 0.80, 0.80–1.25, 1.25–1.90 kg/h, then maximum | R | [EPA Method 28](https://www.epa.gov/sites/production/files/2013-12/documents/m-28.pdf) |
| Crude stove at 50% | 4.5 kW into the room burns 2.2 kg/h; 3 kW burns 1.5 kg/h | D | living.md Fuel; 9 or 6 kW in ÷ 4.08 kWh/kg |
| Flue out of a window | ДСНС: running the pipe out of a window does not make a flat stove safe; smoke and CO blow back; the hot stove starts fires; about 20 fires since 1 January 2026 linked to burzhuikas and gas cylinders | R | [Vikna, «Як безпечно зігрітися у квартирі: поради ДСНС», 21 Jan 2026](https://vikna.tv/dlia-tebe/bezpeka/yak-bezpechno-zigritysya-u-kvartyri-porady-dsns/) ("How to keep warm safely in a flat: ДСНС tips") |

### 4b. Ukraine, 2022–23

| Quantity | Value | Tag | Source |
|---|---|---|---|
| Mariupol, March 2022 | makeshift brick stoves in courtyards; people ran for cover when jets came; park trees cut for fuel; snow melted for water | R | [NYT via Boston.com, 22 Mar 2022](https://www.boston.com/news/russia-ukraine/2022/03/22/as-mariupol-is-bombed-and-besieged-those-trapped-fight-to-survive/) |
| Occupied Mariupol, October and December 2022 | people in tents cooking over bonfires; others cooking outdoors; one family restored an old stove | R† / R | [Ukrainska Pravda, 26 Oct 2022](https://pravda.com.ua/eng/news/2022/10/26/7373577)†; `occupation.md` 2.5 |
| Izium | scavenged wood for cooking fires (Sep 2022); makeshift stoves still in front of blocks in 2023 | R / R† | `occupation.md` 2.5 (AP); [Global Voices, 14 Sep 2023](https://globalvoices.org/2023/09/14/ukrainians-in-the-most-war-torn-town-face-grave-realities-but-avoid-despairing/)† |
| Lyman, December 2022 | residents put wood stoves inside their flats and cut fruit trees; mines made gathering wood dangerous, so the Red Cross brought fuel bricks | R | [Al Jazeera, 23 Dec 2022](https://www.aljazeera.com/gallery/2022/12/23/after-heavy-combat-in-eastern-ukraine-residents-brace-for-cold) |
| Stoves welded in bulk | Khmelnytskyi: 102 in 5 days from used gas cylinders and pipe; Mykolaiv region: about 500 handed to front-line villagers, used in basements | R | [ArmyInform, 21 Oct 2022](https://armyinform.com.ua/2022/10/21/zigrij-soldata-abo-102-burzhujky-na-front-za-5-dniv/); [RFE/RL, 26 Oct 2022](https://www.rferl.org/a/russia-invasion-ukraine-infrastructure-strikes-wood-stoves/32101487.html) |

### 4c. Carbon monoxide

| Quantity | Value | Tag | Source |
|---|---|---|---|
| Ukraine, November 2022 | 368 poisoned | R | [Espreso, 13 Dec 2022](https://espreso.tv/u-pershiy-tizhden-grudnya-97-ukraintsiv-otruilisya-chadnim-gazom-presofitser-dsns) (Health Ministry figures) |
| Ukraine, first week of December 2022 | 97 poisoned, 25 of them children, 14 dead; generators the main danger, then cracked stoves and blocked flues | R | same |
| Ukraine, two winter months | over 800 poisoned, put down to misuse of alternative heating and lighting | R | [Slovo i Dilo, 27 Jan 2023](https://www.slovoidilo.ua/2023/01/27/novyna/suspilstvo/vzhe-800-ukrayincziv-otruyilysya-chadnym-hazom-cziyeyi-zymy-dsns) (ДСНС) |
| CO level against time | 35 ppm 6–8 h: headache. 200 ppm 2–3 h: headache, poor judgement. 400 ppm 1–2 h: headache, nausea, life-threatening after 3 h. 800 ppm 45 min: dizziness, convulsions, collapse within 2 h. 1,600 ppm 20 min: death within 2 h. 3,200 ppm 5–10 min: death within 30 min | R | [Grain Handling Safety Coalition handout, OSHA grant](https://www.osha.gov/sites/default/files/2018-12/fy15_sh-27664-sh5_Confined_Space_Handout_Effects_of_CO.pdf) |
| Blood level | 100 ppm gives 14% carboxyhaemoglobin at equilibrium; 30% or more is severe | R | [UKHSA, CO toxicological overview, 2022](https://www.gov.uk/government/publications/carbon-monoxide-properties-incident-management-and-toxicology/carbon-monoxide-toxicological-overview) |

### 4d. Smoke and heat that give you away

| Quantity | Value | Tag | Source |
|---|---|---|---|
| Front line, winter 2023–24 | Russian thermal FPV drones stop Ukrainian troops warming up or lighting burzhuikas; even a trench candle shows | R | [Focus.ua, 9 Jan 2024](https://focus.ua/voennye-novosti/618801-lyudi-svetyatsya-kak-rozhdestvenskie-elki-kak-fpv-drony-s-teplovizorami-rf-portyat-zhizn-silam-oborony) |
| At night heat unmasks what is hidden by day | bunker entrances, for example | R | [Kyiv Post, 14 Dec 2023](https://www.kyivpost.com/post/25459) |
| Civilians seen at home | the slightest movement of a curtain was enough to justify shelling a block; in Bucha a man was shot on his enclosed balcony while lighting a cigarette | R | [AP/FRONTLINE, 26 Oct 2022](https://www.pbs.org/wgbh/frontline/article/russian-general-troops-killed-civilians-ukraine); [HRW, 21 Apr 2022](https://www.hrw.org/news/2022/04/21/ukraine-russian-forces-trail-death-bucha) |
| Chimney smoke giving civilians away, or soldiers watching chimneys in occupied towns | not found | — | — |

**How sure.** Commercial small stoves are well documented at 4–4.5 kW. No measured output or burn rate was found for a home-made barrel, bucket or cylinder stove, and nothing on a metal sheet replacing a pane for the flue. The Ukrainian reports show the shape: stoves in courtyards first, then in flats and basements, plus mass welding of cylinder stoves in workshops. The CO counts are national totals with no per-household rate. Smoke as a give-away is P. The only reporting is military, about thermal drones at the front.

---

## 5. Water at home

### 5a. Storing it

| Quantity | Value | Tag | Source |
|---|---|---|---|
| Standard 1.5 m tub | about 150 L to fill | R† | [Sina](https://www.sina.cn/gc/article/nivnkur6679015.html)† |
| Deep freestanding acrylic tubs (made to JC/T 779) | 1.5 m: 222 L at 423 mm water depth; 1.7 m: 228 L | R | Kohler spec sheets [K-22160T](https://techcomm.kohler.com/techcomm/pdf/EVOK%2022160T%20spec.pdf), [K-22161T](https://techcomm.kohler.com/techcomm/pdf/1381480-T4_B2_22161T_Spec.pdf). The top of the range |
| Home tubs | 1.2–1.7 m long, 400–460 mm deep inside; enamelled-steel 1.5 m tubs 150–165 L | R† | blogger review and OVO listings, snippets only |
| Containers sold in China | barrelled water 7.5, 11.3 and 18.9 L; 5 L bottles in cases of 4; plastic buckets most often 10 and 20 L | R; buckets R† | [Maigoo, 桶装水](https://www.maigoo.com/goomai/282125.html) ("barrelled water"); [SMZDM listing](https://www.smzdm.com/p/179917609/); JD.com listings† |
| Ukraine, per person a day | 3 L drinking plus 10–12 L for washing and cooking; keep at least 72 hours | R | [ДСНС training centre leaflet, 2024](https://velykoseverynivska-silrada.gov.ua/wp-content/uploads/2024/07/yak-pidgotuvaty-zapas-vody-ta-znezarazyty.pdf); [Kyiv city via UNN, 11 Feb 2026](https://unn.ua/en/news/kyiv-residents-urged-to-replenish-drinking-and-technical-water-supplies-amid-risk-of-new-enemy-shelling) |
| Ukraine, where to keep it | washing and flushing water in containers, the bathtub, bottles; the toilet cistern holds about 6 L; drain the hot-water boiler; in winter melt street snow for washing and flushing | R | same leaflet; [second leaflet, Jan 2026](https://velykoseverynivska-silrada.gov.ua/wp-content/uploads/2026/01/porady-u-razi-porushennya-vodopostachannya.pdf) |
| Containers and chemicals | glass or food plastic (HDPE 2, PP 5); boiling does not remove chemicals | R | [Ukraine Public Health Center leaflet](https://phc.org.ua/sites/default/files/users/user156/Inf/water/a4_scen_water%201.pdf) |
| Bath water | for flushing and washing, not drinking; the water-heater tank is a safe source | R | [winter outage tip sheet (Detroit)](https://devtraining.detroitmi.gov/sites/training.detroitmi/files/2018-05/Winter%20Power%20Outage%20Tips.pdf); [CDC, finding clean water](https://www.cdc.gov/water-emergency/about/how-to-find-clean-water-in-an-emergency.html) |
| Heating system water | Mariupol residents drained building heating systems and tapped radiators | R | `occupation.md` 2.5 |
| Freezing in a cold flat | a 5 L bottle at −10 °C freezes in about a day; a 150 L bath in about 5 days; half that at −20 °C | D (rough) | latent heat 334 kJ/kg; surface heat transfer 8 W/m²K (P); bottle 0.2 m², bath 1.5 m² (P). Bottle 1.67 MJ ÷ 16 W = 29 h; bath 50 MJ ÷ 120 W = 4.8 days |

### 5b. Snow

| Quantity | Value | Tag | Source |
|---|---|---|---|
| Snow density | new snow in calm air 50–70 kg/m³; damp new 100–200; settled 200–300; wind-packed 350–400 | R | Paterson, *The Physics of Glaciers*, via [Science Learning Hub, 2009](https://www.sciencelearn.org.nz/resources/1391-snow-and-ice-density) |
| Northeast China and Inner Mongolia | snow-season mean 138 kg/m³; all China December–February 145 | R | [Wang et al., *The Cryosphere* 17, 2023](https://tc.copernicus.org/articles/17/33/2023/) |
| Snow per litre of water | 7.2 L at 138 kg/m³; 3.3–5 L settled; 14–20 L new | D | 1,000 ÷ density |
| Practical advice | melt ice rather than snow when there is a choice; start with a little and add more; do not eat snow | R | [US Army FM 21-76, ch. 15](https://www.sjsu.edu/people/michelle.hager/docs/fm_21-76_us_army_survival_manual_2006.pdf) |
| Energy per litre, snow at −24 °C | to melt 384 kJ; to +10 °C 426 kJ; to boiling 803 kJ | D | ice 2.1 kJ/kg·K × 24 = 50; fusion 334; water 4.19 kJ/kg·K. Matches `occupation.md`'s 0.75 MJ from 0 °C |
| Wood per litre on the room stove (50%) | 58 g to melt and warm; 109 g to boil | D | 0.43 or 0.80 MJ ÷ (14.7 × 0.5). Heat taken by the pot is heat the room does not get, so on a stove that is burning anyway it costs room warmth, not extra wood: 10 L a day is 1.2 kWh, about 3.5% of the room's 34 kWh |
| Open fire | 5–20% of the heat into the pot (World Bank, three-stone fire); about 450 g of wood to boil 1 L from snow at 12% | R†; D | [World Bank cookstove report](https://documents1.worldbank.org/curated/zh/355711468165565579/pdf/88058-REVISED-LW7-fin-logo-OKR.pdf)†; 0.80 ÷ (14.7 × 0.12) |

### 5c. Making it safe

| Quantity | Value | Tag | Source |
|---|---|---|---|
| Boiling | rolling boil for 1 minute; 3 minutes above 2,000 m | R | [CDC, Boil Water Advisory](https://www.cdc.gov/natural-disasters/psa-toolkit/boil-water-advisory.html) |
| WHO | reaching a rolling boil is enough for bacteria, viruses and protozoa | R | [WHO technical brief, *Boil water*, 2015](https://www.who.int/publications/i/item/WHO-FWC-WSH-15.02) |
| Stricter advice | ДСНС leaflets: boil at least 10 minutes; FM 21-76: 1 minute plus 1 a 300 m, or 10 minutes | R | leaflets above; FM 21-76 p. 61 |
| Folded cloth filter | sari cloth folded 4–8 times has pores of about 20 µm; it removed over 99% of plankton-attached cholera bacteria; cholera fell 48% | R | [Colwell et al., PNAS 100(3), 2003](https://pmc.ncbi.nlm.nih.gov/articles/PMC298724) |
| Charcoal and cloth | cloth is for sediment only; activated carbon or charcoal does not kill microbes; improvised sand, charcoal or cloth filters only clear the water; charcoal against smell takes 45 minutes | R | [CDC Yellow Book, water disinfection](https://cdc.gov/yellow-book/hcp/preparing-international-travelers/water-disinfection-for-travelers.html); FM 21-76 p. 62 |
| Bleach | 2 drops of 5–9% bleach a litre, double for cold or cloudy water; wait at least 30 minutes | R | CDC Yellow Book |
| Conflicting Ukrainian advice | one ДСНС training leaflet calls activated-charcoal tablets "disinfection" (4–5 a litre for 6–12 h); CDC says carbon kills nothing | R | 2024 leaflet above |

**How sure.** Boiling, filtering and snow densities are solid. The Northeast China snow density is a measured regional mean. No Chinese standard giving tub lengths or volumes was found, nor what share of old Heihe flats have a tub at all. The freezing times use an assumed surface coefficient and are rough. Not found: a national ДСНС page telling people to fill bathtubs, and a measured heat-into-pot figure for a stove top.

---

## 6. Light without power

| Quantity | Value | Tag | Source |
|---|---|---|---|
| Paraffin candle, measured | 0.105 g/min (6.3 g/h), 77 ± 9 W, flame 42 mm; paraffin 43.3 kJ/g net | R | [Hamins, Bundy and Dillon, *Characterization of Candle Flames*, NIST, 2005](https://tsapps.nist.gov/publication/get_pdf.cfm?pub_id=101159) |
| A 50 g household candle | about 8 h | D | 50 ÷ 6.3; the 50 g is P (shops list 55 g candles as "up to 6 h"†) |
| How far a candle can be seen | about 2.6 km in ideal darkness, by calculation; less along the ground | R | [Krisciunas and Carona, arXiv:1507.06270, 2015](https://arxiv.org/abs/1507.06270v1) |
| Home-made oil lamp, Ukraine | Izium: a lamp of cotton wick and sunflower oil | R | `occupation.md` 2.5 (AP, Sep 2022) |
| Replica oil lamps with olive, castor or linseed oil | a wick burned 15 minutes to 4 hours before it needed attention, mean 1.5–2 h; flax lasted longer than cotton; no consumption rate measured | R | [Vaiman, *Experiment with Kindling Oil Lamps*, EXARC Journal, 2020](https://exarc.net/ark:/88735/10527) |
| Oil burned by a candle-sized flame | about 8 ml/h; a small wick flame about half | D | 77 W = 277 kJ/h ÷ 37 kJ/g (vegetable oil, P) = 7.5 g/h ÷ 0.92 g/ml |
| Power bank, 10,000 mAh | 37 Wh nominal; converters 85–90%; a named model rated 32 Wh out | R | [Anker blog](https://www.anker.com/blogs/power-banks/why-10000mah-power-bank-not-actually-10000mah) (maker); [Nitecore NB10000 thread](https://budgetlightforum.com/node/72821) (maker's own test) |
| Phone battery | iPhone 15: 12.98 Wh | R | [MacRumors, 15 Sep 2023](https://www.macrumors.com/2023/09/15/iphone-15-battery-capacities-revealed/) |
| Phone charges from a 10,000 mAh bank | about 2 | D | 32 Wh × 0.85 (phone-side loss, P) ÷ 13 Wh = 2.1 |
| Light masking, Ukraine 2022 | lights off at dusk; mask windows before switching on; ordinary curtains are not enough, use opaque film; lit windows are landmarks for night raids | R | [Fakty ICTV, «Світломаскування…», 24 Mar 2022](https://fakty.com.ua/ua/ukraine/suspilstvo/20220324-svitlomaskuvannya-shho-cze-take-i-chomu-jogo-potribno-dotrymuvatysya/) ("Light masking: what it is and why to follow it") |
| A lit window drawing fire or a patrol; how far a lit window is seen | not found | — | — |

**How sure.** The candle is measured and the power bank is makers' data. The oil lamp's burn rate is derived from the candle's heat, because no measurement was found. Light masking is official advice about air raids. No report ties a lit window to a search or a shot. The visibility distances below are P, with the candle calculation as an upper bound.

---

## 7. The door

| Quantity | Value | Tag | Source |
|---|---|---|---|
| EN 1627 resistance classes (time working on the door) | RC2 3 min (screwdrivers, wedges, pliers); RC3 5 min (adds crowbar, hammer, drill); RC4 10 min (adds saws, axes, chisels); RC5 15 min; RC6 20 min | R | [Thermosash summary of DIN EN 1627–1630, 2022](https://www.thermosash.co.nz/media/srfflvz1/202207_summary-resistance-classes-din-en-1627-1630_vk.pdf) |
| Chinese security doors, GB 17565-2007 grades 甲/乙/丙/丁 | break-in at least 30 / 15 / 10 / 6 min with hand tools (a 1.2 kg hammer, a hand drill, pry bars to 600 mm) | R | [Maigoo, 防盗门等级](https://www.maigoo.com/goomai/19172.html) ("security door grades"); [codeofchina, GB 17565-2007](https://codeofchina.com/standard/GB17565-2007.html) |
| GB 17565-2022 (from 2024) | levels 1–5: level 1 at least 6 min, level 5 at least 30 min | R | [Beijing market regulator, Apr 2025](https://scjgj.beijing.gov.cn/zwxx/gs/202504/P020250411337699105873.docx) |
| Real doors | 2019 sampling: a door sold as grade 甲 opened in under 8 min, one product in 6 | R | [CCTV via Huanqiu, 5 May 2019](https://m.huanqiu.com/article/9CaKrnKkgFv) |
| Police ram | 6–7 strikes over about 10–12 s; the lock side held, two strikes on the hinge side opened it | R | [*United States v. Combs*, 9th Cir. 2005](https://caselaw.findlaw.com/us-9th-circuit/1308244.html) |
| Bucha | residents sent to the basement and told to leave doors unlocked; locked doors forced and flats wrecked; a home safe cut open with a grinder | R | [HRW, 21 Apr 2022](https://www.hrw.org/news/2022/04/21/ukraine-russian-forces-trail-death-bucha) |
| Yahidne, Hostomel, Izium | soldiers came in through windows and broke flat doors; an entrance door broken, empty flats broken into and looted, searched doors chalk-marked; troops "forced their way into" homes | R | [JAMnews, 25 Apr 2022](https://jam-news.net/?p=109004); [Texty, 14 Mar 2022](https://texty.org.ua/fragments/105970/oblashtuvalysya-u-chuzhyh-kvartyrah-i-dyvuvalysya-naskilky-my-dobre-zhyvemo-v-hluhomu-peredmisti-rozpovid-zhytelky-gostomelya-pro-okupantiv/); [Military.com, 22 Dec 2022](https://www.military.com/daily-news/2022/12/22/liberated-town-after-town-evidence-emerges-of-russian-war-crimes-ukraine.html) |
| Time to fit a door bar | "minutes", one review under 15 min | R† | retail listings, snippets only |
| A barred, wedged or furniture-blocked door under attack | not found; a US patent's background says such bars "likely fail" under kicking | R† (claim) | US patent 5165741† |

**How sure.** The class times are for a skilled tester working quietly against the lock. Soldiers use boots, rifle butts, crowbars and rams, and they do not care about noise. The ram case shows a wooden door going in seconds. Not found: how Ukrainian doors were forced (kicked, shot or prised), any resident who barricaded a door, and any test of a bar, wedge or wardrobe. Every delay below is P. A bar, a wedge or furniture works only on a door that opens inward. The sources show that a locked door was itself treated as a reason to wreck the flat, and the game already has this (`forced_door_mul`).

---

## 8. Hiding things and people

| Quantity | Value | Tag | Source |
|---|---|---|---|
| What searches looked for | weapons, phones and radios, phone contents, flags and insignia, uniforms, photos of relatives in uniform | R | `occupation.md` 1.2; [Mediazona, 23 Sep 2022](https://en.zona.media/article/2022/09/23/occupation) (a Balakliia man held 46 days over a photo of his brother in uniform) |
| Search tools | Oleshky: about 10 armed men searched a house and yard with metal detectors for weapons; elsewhere a police uniform and a hunting rifle were found | R | [HRW, 22 Jul 2022](https://www.hrw.org/news/2022/07/22/ukraine-torture-disappearances-occupied-south) |
| What was taken | Kherson: laptops, phones and a power bank | R | [HRW, 13 Apr 2023](https://www.hrw.org/news/2023/04/13/ukraine-russian-torture-center-kherson) |
| Where things were hidden | spare phones and SIM cards hidden (Hostomel); a flag in a jar buried in the basement of a house searched "frequently" (Melitopol); a flag in a jar buried in the ground | R | `occupation.md` 1.1; [Texty](https://texty.org.ua/fragments/105970/oblashtuvalysya-u-chuzhyh-kvartyrah-i-dyvuvalysya-naskilky-my-dobre-zhyvemo-v-hluhomu-peredmisti-rozpovid-zhytelky-gostomelya-pro-okupantiv/); [SaveUkraine, 2024](https://saveukraine.org/news/the-story-of-the-kornievsky-family/); [Euromaidan Press, 8 Nov 2022](https://euromaidanpress.com/2022/11/08/local-resident-in-territories-occupied-by-russia-hid-ukrainian-flags-underground/) |
| More hiding places | flags buried in a vegetable garden; phones buried in a garden; a flag walled into a brick wall | R† | [UP Life, 7 Nov 2022](https://life.pravda.com.ua/society/2022/11/7/251182/)†; [AFP via Inquirer](https://newsinfo.inquirer.net/1691162/buried-phones-bribes-and-paranoia-life-under-russian-occupation)†; [ukr.net](https://www.ukr.net/ru/news/details/society/112428335.html)† |
| Official advice | keep an old working phone to hand over; hide the real one somewhere dry | R† | Derzhspetszviazok via [Root Nation](https://root-nation.com/ua/soft-ua/howto-ua/ua-yak-koristuvatisya-telefonom-v-okupatsii/)† |
| People hidden in a cellar | Pravdyne (Kherson region), autumn 2022: three soldiers in a cellar for over a month, its entrance on the street hidden behind flowers; one search broke the gate, about 17 Kadyrovites searched another time; one man was moved out inside a folded sofa under rags and ducks through 6 checkpoints | R | [Hromadske, 23 Jan 2024](https://hromadske.ua/en/posts/instead-of-leaving-in-a-refrigerator-i-left-in-a-sofa-ukrainian-soldier-about-rescue-from-russian-occupation) |
| People hidden at home | Kherson: a former soldier hid in his attic through the 8-month occupation; an American teacher hid 8 months, did not leave the courtyard for 2, had an FSB party at his door, then moved flats; Izium: up to 60 in one cellar, soldiers "regularly searched the cellars" | R | [AP, 8 Jun 2023](https://www.clickorlando.com/news/world/2023/06/08/deluge-from-ruptured-ukrainian-dam-is-latest-tragedy-for-kherson-residents-since-russian-invasion/); [NYT via Irish Times, 17 Nov 2022](https://www.irishtimes.com/world/europe/2022/11/17/hiding-from-the-russians-in-kherson-american-teacher-pretended-to-be-irish); `people.md` B4.5 |
| Frozen ground | about 1.75 m frost depth near Heihe by March; 2–3 m on bare ground by the formula | R/D | living.md §4. Burying things in the yard in January means digging frozen soil; snow is the easy option until April |

**How sure.** Hiding places and searches are well reported as single cases. Not found: false walls, any count of how often hidden things were found (the game's `cache_found_p` is already P), and any time for making a hiding place under a floorboard. In a Chinese concrete-slab flat, "under the floor" means between the battens (龙骨) of a raised wooden floor, a gap of a few centimetres, or behind a kitchen kickboard. That reading is P.

---

## 9. A simple alarm

Nothing was found in reporting from Ukraine or any occupation, in English or Ukrainian, nor in civil-defence manuals, about civilians setting tin cans on a string or a bell on the door. Only camping blogs describe cans with pebbles on a line ([OffGrid](https://www.offgridweb.com/?p=17490)†, [Art of Manliness](https://www.artofmanliness.com/articles/how-to-make-a-low-tech-perimeter-alarm)†). All numbers are P (see below).

---

## 10. Noise: who hears the work

| Quantity | Value | Tag | Source |
|---|---|---|---|
| Work noise, LAeq at 10 m | lump hammer breaking a stud partition 69 dB(A); lump hammer breaking windows 81; cordless nail gun 73; angle grinder on steel 80; hand-held circular saw 84 | R | [Defra/Hepworth, *Update of Noise Database for Prediction of Noise on Construction and Open Sites*, 2005](https://opencontent.upct.es/ffa4fcc901e84ba59c3718ba9951d6e1/384b93d666e14ef3bf4e4fe5ef12610b/8a74898996c81e920196f1fa183101dc.pdf) |
| Hand hammer on nails, hand saw, axe | not found ("120 dB" for a hammer only on a retailer's blog†) | — | — |
| Fall with distance | 6 dB per doubling (spreading 20 lg d + 11 dB); air absorption at 10 °C, 70% humidity: 1.9 dB/km at 500 Hz, 3.7 at 1 kHz, 9.7 at 2 kHz | R | [ISO 9613-2:1996 (sample pages)](https://cdn.standards.iteh.ai/samples/20649/f3dc22f932b648bdbfb5fea04fe41f66/ISO-9613-2-1996.pdf) |
| Through the façade | houses not specially insulated: about 21 dB outside to inside (single glazing 21.3, double 22.2); simplest façades under 24 dB; closed double glazing 30–35 dB; a window slightly open 15 dB | R | [WHO, *Night Noise Guidelines for Europe*, 2009](https://www.unav.edu/documents/16089811/16216616/E92845.pdf) |
| Quiet nights | outdoors up to 30 dB no observed effect; 40 dB lowest level with observed harm; indoors, 32 dB(A) peaks start body movement in sleep, 42 dB conscious waking | R | same |
| Chinese limits | residential (class 1) day 55, night 45 dB(A); mixed (class 2) 60 and 50; night 22:00–06:00 | R | [GB 3096-2008 声环境质量标准](https://iehs.chinacdc.cn/fgbz/bzgf/U020181029510805023850.pdf) ("Environmental quality standard for noise") |
| When a sound stands out | about +10 dB over background likely significant, +5 dB adverse; impulsive sound penalised +3 / +6 / +9 dB for just, clearly, highly perceptible | R | [BS 4142:2014 (council-hosted copy)](https://www.northyorks.gov.uk/sites/default/files/fileroot/planning_migrated/minerals_and_waste_plan/Q6.%20Appendix%201%20BS%204142%202014%20Edition%20-%20accessible.pdf) |
| Rule of thumb | 3 dB just perceptible, 5 dB clearly noticeable, 10 dB twice as loud | R† | [Engineering Toolbox](https://engineeringtoolbox.com/sound-pressure-d_939.html)† |

**How sure.** The distance law, the façade loss and the thresholds are standard. No measured level was found for hand tools, so the hammer, saw and axe levels below are P, placed against the Defra lump-hammer figures (69–81 dB at 10 m). No Heihe night measurement was found. A dead city under curfew with no traffic should sit below the 45 dB limit, near WHO's 30 dB, but that is P. Snow cover and buildings cut sound further. The radii below assume open line of sight.

---

## 11. Tools and materials

| Quantity | Value | Tag | Source |
|---|---|---|---|
| UK households | 85% of adults own a hammer, 88% a screwdriver | R† | [YouGov 2014 via Statista](https://www.statista.com/statistics/428252/diy-tools-ownership-great-britain-uk/)† |
| Chinese hardware shops | mostly small family businesses selling plumbing, electrical goods, tools and some housewares; usually no lumber | R | [Wikipedia, Hardware store](https://en.wikipedia.org/wiki/Hardware_store) |
| Everyday hardware in China | locks, door and window fittings, plumbing; 水泥钉 masonry nails, 自攻螺丝 self-tapping screws, 膨胀螺栓 expansion bolts, 绝缘胶带 insulating tape | R | [Maigoo, 日用五金制品](https://m.maigoo.com/goomai/220806.html) ("everyday hardware") |
| Stoves in northern China | rural households widely heat and cook on earth or iron stoves with a 烟筒 stovepipe | R | [patent CN203147780U, background](https://patents.google.com/patent/CN203147780U/zh) |
| Chinese household tool ownership; Heihe hardware stock (炉筒子, 铁炉子, 保温膜, 塑料布) | not found | — | — |

**How sure.** Only the UK ownership figure is a survey, and it was seen as a snippet. Everything about what a Heihe flat or shop holds is P. The reasoning: Chinese households do less DIY than British ones, so tools are fewer, while Northeast families with village ties keep stoves, pipe and axes. In the spring and autumn, a border-city hardware shop stocks stovepipe, plastic sheeting and tape for winter.

---

## Suggested game numbers

### Windows

Heat-loss multipliers apply to the flat's loss; β divides by them. They stack by multiplying. "Extra" is in the form of `broken_window_mul`, the added loss as a share of the intact flat's.

| Number | Value | Tag |
|---|---|---|
| Film or plastic sheet with taped gaps, all windows | loss × 0.75 (old double sash); × 0.7 (single glazing) | D (1c), with P inputs |
| Heavy quilt or blanket hung over the windows | loss × 0.95; also a full blackout (below) | D/P |
| Film and quilt | loss × 0.7 | D |
| Time: sheet and tape on one window | 20 min (a kit 15) | R (kit) / P |
| Time: tape the gaps of one window only | 10 min | P |
| Time: hang a quilt | 5 min | P |
| Materials per window | 3 m² of film or sheeting; 7 m of tape; one quilt | D (1.7 × 1.7 m with overlap) / P |
| Film torn by wind | 5% a day; 30% on a blizzard day; then the window is back to its own value | P, shaped by the Mariupol case |
| One pane broken | extra +0.4 | D (living.md §3d) |
| One pane covered (board, cardboard, film) | extra +0.01; 10 min | D / P |
| Whole window gone, boarded | extra +0.05 (not +5.67) | D |
| Whole window gone, film only | extra +0.1 until torn (same tear chance × 2) | D / P |
| Time to board a whole window alone | 45 min with nails; 60 min with screws by hand; needs a 12 mm sheet about 1.7 × 1.7 m (16–21 kg, one 1,220 × 2,440 sheet) and about 30 nails (70 g) | P (firms 30 min R†); D for materials |

### Glass and blast

When a blast breaks a window, the chance of a glass wound for someone in the room:

| Number | Value | Tag |
|---|---|---|
| Within 1.5 m of the window / 1.5–3 m / beyond 3 m | × 1.0 / × 0.5 / × 0.1 | P, shaped by Norville 1999 (R†) |
| Bare glass | × 1.0 | P |
| Tape criss-cross | × 0.9 | P (R: strips do little) |
| Whole pane covered in overlapping tape or glued cloth | × 0.5; 20 min and one roll a m² | P (R: Hansard 1940) |
| Proper safety film, if found | × 0.2 | P (R: ДСНС, GSA, NPSA) |
| Board over the window | × 0.3 | P (R: "no guarantee") |
| Two walls between you and the street | × 0.05 | P (R: ДСНС advice) |

### Stoves

| Number | Value | Tag |
|---|---|---|
| Bought or salvaged iron stove | 4.5 kW, 39 kg, 115 mm flue | R |
| Home-made stove from a steel bucket, 200 L drum or gas cylinder | 3 kW; 2.5 h to make with hammer, chisel and tin snips (cutting a fire door and a flue hole); a drum or cylinder takes the larger end | P (no measurement found) |
| Wood burned | 2.2 kg/h at 4.5 kW; 1.5 kg/h at 3 kW | D |
| Flue | 2–3 m of 100–120 mm pipe; out through a window by replacing one pane with a sheet of metal cut for the pipe: 60 min with tin snips | R (pipe sizes) / P |
| Cooking fire in the yard | 1 kg wood an hour; 12% of its heat reaches the pot | P inside R† (5–20%) |
| CO in the room, each hour the stove burns | no flue: 400 ppm within the hour; flue through a window, poor draught (calm, or damper shut on embers): 1 chance in 20 of reaching 200 ppm; sealed room (film and tape) doubles that chance | P |
| CO effects | use the table in 4c: headache at 35 ppm over 6–8 h; poor judgement at 200 ppm over 2–3 h; collapse at 800 ppm within 2 h | R |
| Smoke seen by day | plume visible to a patrol within 300 m in calm cold air; at night a warm pipe shows to a thermal drone | P (only the military thermal reports are R) |

### Water

| Number | Value | Tag |
|---|---|---|
| A full bath | 150 L; about 15 min to fill while the pressure lasts; for washing and flushing, or for drinking after boiling | R† (volume) / P (time) |
| Flats with a tub | 50% of old Heihe flats | P |
| Toilet cistern | 6 L | R |
| Electric water heater tank | 50 L, where there is one (60% of flats) | P (the size and share are not sourced) |
| Radiators and pipes in a flat | 40 L of dirty water; boil before drinking | P (draining them is R, Mariupol) |
| Containers | buckets 10 and 20 L; bottles 5 L; dispenser barrels 18.9 L | R / R† |
| Freezing below 0 °C | 5 L bottle: 1 day at −10 °C; full bath: 5 days at −10 °C; time × 10 ÷ (0 − room °C) | D (rough) |
| Snow | 7 L of loose snow, or one 10 L bucket pressed down (about 2.5 kg at 250 kg/m³), per litre of water | D / P (pressed density) |
| Heat into a pot on the stove | 1 kW: melt 1 L of snow in 7 min, bring it to the boil in 13 min | D with P (1 kW) |
| Wood per litre | stove: none extra, the room loses 0.12 kWh to melt or 0.22 kWh to boil; yard fire: 450 g to boil | D |
| Safe water | rolling boil for 1 minute | R |
| Cloth and charcoal filter | removes grit, soot and smell (45 min standing with charcoal), not germs or chemicals; 15 min to make; 0.5 L a minute | R (what it does) / P (time, flow) |
| Drinking from unboiled melted street snow or radiator water | diarrhoeal illness 1 chance in 5 a day | P |

### Light

| Number | Value | Tag |
|---|---|---|
| Candle, 50 g | 8 h; 77 W of heat | D / R |
| Oil lamp from a jar, cooking oil and a cotton or cloth wick | 6 ml of oil an hour (1 L is about 170 hours of light); the wick needs pulling up every 1.5–2 h; 10 min to make | D (consumption) / R (wick) / P (make time) |
| Power bank, 10,000 mAh | 2 phone charges; × 0.7 below 0 °C unless kept inside clothes | D / P |
| Lit window seen from the street | candle with no curtain: 300 m; behind ordinary curtains: 60 m; behind a quilt or blackout film: not seen | P (R: ordinary curtains are not enough) |

### Door

Delays are for soldiers forcing entry with boots, rifle butts and a crowbar or sledge. A bar, wedge or furniture helps only if the door opens inward (a per-building flag).

| Number | Value | Tag |
|---|---|---|
| Hollow inner door, locked | 10 s | P (R shape: a ram opens a door in about 10 s) |
| Old steel security door (丙/丁), locked | 90 s | P, below the 6–10 min GB test with a quiet tester |
| Newer grade 甲 or level 4–5 door, locked | 4 min | P |
| Timber bar across brackets | + 60 s wooden door, + 120 s steel door; 20 min to fit with screws into a wooden frame; a steel frame in concrete needs a drill (no power) | P (R†: "minutes" to fit) |
| Timber brace from the door to a wall or stair | + 60 s; 10 min to cut | P |
| Wedge | + 20 s; 1 min | P |
| Wardrobe or table pushed against it | + 30 s; 2 min | P |
| Noise of the break-in | heard through the stairwell; anyone inside has that time to hide or get to the window | P |
| Consequence | a forced door already raises the cost of the search (`forced_door_mul` 1.5); a barred door also tells them someone is inside | R (Bucha) / P |

### Hiding

Multipliers on the game's `cache_found_p` (0.3 sweep, 0.5 targeted, 0.6 reprisal), capped at 0.95:

| Number | Value | Tag |
|---|---|---|
| In plain view | always found | P |
| Usual places (mattress, wardrobe, freezer, cistern, stove) | × 2 | P |
| Cupboard false bottom (the existing cache) | × 1 | P |
| Between the battens of a raised wooden floor, or behind a kitchen kickboard | × 0.5; 90 min with saw, chisel and hammer; holds a phone, papers, cash | P |
| Walled into brickwork, re-plastered | × 0.3; 3 h; plaster shows fresh for 3 days (× 2 meanwhile) | P (walling-in is R†) |
| In a jar in the snow in the yard | × 0.3; 15 min; metal found by a detector × 2 (targeted and reprisal searches carry one) | P (R: metal detectors in Oleshky) |
| Buried in the yard in January | 2 h with a pick for a 30 cm hole, noisy (axe level); then × 0.2 | P (R: frozen ground) |
| A person in a cellar with a hidden entrance | found 1 time in 5 per search | P (R: Pravdyne survived several searches; Izium cellars searched regularly) |
| A person in the attic or a back room | found 1 time in 2 per search | P |
| A decoy phone handed over | the search stops at the decoy 1 time in 2 | P (R†: official advice) |

### Alarm

| Number | Value | Tag |
|---|---|---|
| Tins on a string across the stair or the door | 5 min, 3 tins and 3 m of string; wakes a sleeper in the flat; a patrol that trips it is warned too, and sees it as a sign of someone living there | P (nothing found) |
| Bell on the door | 2 min; heard everywhere in the flat; no use if they come in by the window | P |
| Warning gained | the time the door holds (above) plus 5 s | P |

### Noise

Heard radius = 10 m × 10^((L − F − T) ÷ 20), in open line of sight. Buildings in between cut 15 dB (P). Cap the result at 300 m in streets.

| Number | Value | Tag |
|---|---|---|
| L, level at 10 m outdoors while working | hammering nails 75; chopping or breaking furniture with an axe 78; hand sawing 65; prising boards 70 dB(A) | P, placed against Defra 69–81 (R) |
| F, what lies between | outdoors 0; closed windows and walls 21; boarded or filmed window 15; broken window 5 dB | R (21, 15: WHO) / P (5) |
| Background | night under curfew 30; day 40 dB(A) | P (WHO 30 dB quiet night as the shape) |
| T, threshold | background + 5 dB for steady sound (sawing); background for blows (hammer, axe) | D/P from BS 4142 (+5 adverse, +6 impulsive) |
| Results, night | hammering indoors, closed windows: 160 m; same with a broken window: 300 m (cap); sawing indoors: 30 m; chopping in the yard: 300 m (cap) | D |
| Results, day | hammering indoors: 50 m; sawing indoors: 10 m; chopping in the yard: 300 m (cap) | D |
| Neighbours in the same stairwell | always hear hammering and chopping; sawing at night only | P |

### Tools and materials

| Number | Value | Tag |
|---|---|---|
| Chance a Heihe flat has: screwdriver, pliers, transparent tape | 0.85, 0.7, 0.9 | P (UK 88% screwdrivers R†) |
| Hammer | 0.6 | P (UK 85% R†, fewer in Chinese flats) |
| Hand saw, axe, crowbar | 0.25, 0.15, 0.1; × 2 where the family has village ties | P |
| Nails and screws at home | a jar of 50 mixed | P |
| Hardware shop (五金店) holds | nails including masonry nails, screws, tape, wire, locks, tools, plastic sheeting, stovepipe and elbows, iron stoves (one or two), no plywood (a building-materials shop has it) | R (categories) / P (sheeting, pipe, stoves, plywood) |
