# Destruction: walls, doors, bullets, blast, breaking through, wood from the flat, fire

Research for 東北：俄羅斯入侵 (long-term survival), for the layer where walls and doors take damage: materials and damage states, taking doors and furniture apart for boards and fuel, breaking through inner walls, bullets that pass or stop, and explosions that hole walls and blow doors in. Compiled 2026-12-11. It sits next to [`home.md`](home.md) (making things at home), [`living.md`](living.md) (cold, fuel, the body) and [`ukraine-performance.md`](ukraine-performance.md) (how Russian forces fight).

Purpose: game balance. Everything here is about observed effects: thicknesses, rounds, times, pressures, distances, damage states. Nothing here describes how to make, place or improve an explosive charge or a weapon.

## How to read this file

Every number has one tag:

- **R**: the source gives it.
- **D**: derived here. The working is shown.
- **P**: no source found, or the source gives only the shape. A suggestion for play.

A **†** after a link means the page was not read in full: only a search snippet, an abstract, or a page that refused the fetch. Pages without † were opened and read, mostly through a fetch tool that returns a summary, so wording is paraphrase. "FM 3-06.11" is the US Army's *Combined Arms Operations in Urban Terrain* (2002), [chapter 7](https://www.theblackvault.com/documents/fm/fm30611/ch7.pdf), read in full from the PDF's text layer. Imperial units are converted: 1 in = 25.4 mm, 1 psi = 6.895 kPa, 1 lb = 0.454 kg.

Reused, not redone:

- **Walls and windows against cold** (`living.md` §3f): a bare 490 mm brick wall is U = 1.28 W/m²K; single-glazed steel window 6.6, old double sash 2.5–3.0.
- **Fuel** (`living.md` §5b, §5c and Fuel): air-dry wood 14.7 MJ/kg, particleboard 16.5; chair 5 kg, table 21 kg, two-door particleboard wardrobe 93 kg, interior door 14 kg (hollow) or 32 kg (solid pine); a 4.5 kW stove at 50% burns about 2.2 kg of wood an hour.
- **Boarding a window, tape and glass** (`home.md` §2, §3): board sizes and nails; tape does little; glass injuries fall off sharply beyond 1.5–3 m from the window.
- **Forcing a door** (`home.md` §7): GB 17565 break-in times, EN 1627 classes, a police ram in about 10 s.
- **Noise of the work** (`home.md` §10): a lump hammer breaking a partition is 69 dB(A) at 10 m, breaking windows 81.
- **Russian weapons in use** (`ukraine-performance.md` §2, §6, §7, §8): RPO-A and TOS-1A in use without counts; shell rates; glide bombs of 500–1,500 kg, about 283 a day in mid-2026; tanks firing from about 2 km.

---

## 1. The old brick-concrete block (老式砖混单元楼)

### 1a. Walls, slabs, storeys

| Quantity | Value | Tag | Source |
|---|---|---|---|
| Harbin blocks of the late 1980s and early 1990s | outer walls "绝大多数为49cm厚红砖砌筑" (mostly 490 mm red brick); mortar joints often not full, so walls are cold and gable walls grow mould; windows mostly wood or iron; unit (stairwell) doors mostly warped. Wall U before retrofit ≥1.25 W/m²K | R | [EIB register, Harbin 2013–15 energy retrofit, environmental report](https://www.eib.org/attachments/registers/86716760.pdf) (text checked directly) |
| Retrofit applied to them | 70 mm EPS outside (100 mm in the stricter variant); plastic-steel windows, north side triple glazed, others double; new insulated unit doors (about 2,800 in the project) | R | same |
| Wall names from the brick | brick 240 × 115 × 53 mm. 1 brick wide = 240 mm; 1½ = 240 + 10 + 115 ≈ 370; 2 = 490; 2½ ≈ 620; half-brick partition 115 (120 with joint) | R/D | brick size [GB 50009-2012 App. A (scan)](https://jjc.zjgsu.edu.cn/_upload/article/files/9c/b5/74d9dd20424695cb493a5596117b/9c6470dd-5ce8-44fa-9bbe-caf969599386.pdf); 10 mm joints [GB 50203-2002](https://jjc.qust.edu.cn/__local/3/D1/A5/C58A08EB24CF2BFA7301AE10F51_A2C2F0B0_907EC.pdf?e=.pdf) |
| Brick masonry weight | 18.0 kN/m³ (machine brick 19.0): one brick 2.7 kg | R / D | GB 50009 App. A; 1,835 kg/m³ × 0.00146 m³ |
| Wall mass per m² of face, bare | 490: 899 kg; 370: 679; 240: 440; 120 partition: 220 | D | 18.0 kN/m³ × thickness ÷ 9.81 |
| Plaster | 20 mm lime or cement plaster 0.34–0.36 kN/m² (about 35 kg/m² a face) | R | GB 50009 App. A |
| Light partitions | lath and plaster, both faces 0.9 kN/m²; steel studs with two 12 mm gypsum boards 0.27 kN/m² | R | GB 50009 App. A |
| Floor slabs before the 1990s | mostly prestressed hollow-core planks (预应力混凝土空心板) | R† | [review of existing hollow-core slabs, 2024 (abstract)](https://search.napstic.cn/literature/periodical/010scjzkxyj202405007)† |
| Hollow-core sizes (a 2020 standard) | depths 100/120/150/180/200 mm; widths 600/900/1,200 mm; span up to 40 × depth (120 mm: 4.8 m) | R† / D | [T/ZZB 1984-2020](https://www.ttbz.org.cn/Home/PdfFileStreamGet/c3QsNDIzNTU%28eq%29)† |
| Hollow-core self-weight | about 1.8–2.1 kN/m² (185–215 kg/m²) for 120 mm | D | solid 0.12 m × 25 kN/m³ less 30–40% voids (P); no maker's table found |
| Seismic codes | TJ 11-74 → TJ 11-78 (more ties in masonry after the 1975 Haicheng and 1976 Tangshan quakes) → GBJ 11-89 → GB 50011-2001; built-in tie columns with toothed brick edges (马牙槎) | R† / R | [NILIM table](https://www.nilim.go.jp/lab/bcg/siryou/tnn/tnn0535pdf/ks053510.pdf)†; GB 50203 §8.2.3 |
| Storey height | 2.70 m assumed by Beijing rules (2006); 2.80 m now required | R | [DB11/1740-2020](https://ghzrzyw.beijing.gov.cn/biaozhunguanli/bz/jzsj/202101/P020211108411254729692.pdf) |
| Heilongjiang city households by structure (2010 census) | brick-concrete 40.8%, steel or reinforced concrete 35.3%, brick-timber 22.5%; by storeys: 1 storey 26.4%, 4–6 storeys 28.3%, 7–9 storeys 37.4% | R/D | [2010 census table 9-1a](https://www.stats.gov.cn/sj/pcsj/rkpc/6rp/html/B0901b.htm) |
| Across the river (Soviet series 1-447 brick five-storey) | outer wall 510–640 mm by climate; 220 mm hollow slabs; 80 mm gypsum-concrete partitions | R | [ru.wikipedia, 1-447](https://ru.wikipedia.org/wiki/1-447) |
| Beijing, for contrast | old outer walls mostly 370 mm, some 490 | R† | [Engineering Mechanics 2006 suppl.](http://www.gongchenglixue.cn/cn/article/pdf/preview/673.pdf)† |

### 1b. Doors and windows

| Quantity | Value | Tag | Source |
|---|---|---|---|
| Security-door standards | GA 25-1992 → GB 17565-1998 → GB 17565-2007 → GB 17565-2022 (in force 2024) | R | [GB 17565-2007](https://codeofchina.com/standard/GB17565-2007.html); [GB 17565-2022](https://codeofchina.com/standard/GB17565-2022.html) |
| GB 17565-2007 steel, nominal | frame 2.0 mm (甲) down to 1.5 (丁); leaf skins outer/inner 甲 1.0/1.0, 乙 1.0/1.0–0.8, 丙 0.8/0.8, 丁 0.8/0.6 mm; locking points 12/10/8/6 | R (consumer site, inconsistent) | [Maigoo, door grades](https://www.maigoo.com/zhishi/19172.html); [People's Daily 2013](https://paper.people.com.cn/xaq/html/2013-10/01/content_1324704.htm) |
| Real doors | 2019 national check: 21 of 87 batches failed; cheap "甲" skins measured in the 0.4s of a mm | R | [Chinanews, 5 May 2019](https://www.chinanews.com.cn/cj/2019/05-05/8827957.shtml) |
| GB 17565-2022 | 5 grades; skin ≥0.8 mm (grade 1) to ≥3.0 mm (grade 5); test tools up to 3.6 kg | R | [Beijing market regulator, Apr 2025](https://scjgj.beijing.gov.cn/zwxx/gs/202504/P020250411337699105873.docx) |
| Security door mass | 80–90 kg for a 0.96 × 2.05 m leaf; the two steel skins alone 22–31 kg | D | GB 50009: steel doors 0.40–0.45 kN/m² |
| Which way flat doors open | outward allowed if it blocks no one (GB 50096-2011 §5.8.5 as quoted); old Northeast custom not found | R / — | [Sina, 5 Jul 2023](https://finance.sina.cn/2023-07-05/detail-imyzqyat3280857.d.html) |
| Unit entrance doors | Harbin estate retrofit: 19 insulated security doors and 406 intercom units for 324 households | R | [NDRC, Harbin case](https://www.ndrc.gov.cn/xwdt/ztzl/czljxqgz/202201/t20220120_1312456.html) |
| Interior wooden doors | 0.10–0.20 kN/m²: an 0.8 × 2.0 m leaf is 16–33 kg; leaves 35–60 mm thick; composite doors have a timber frame and a fibreboard, particleboard or paper-honeycomb core | R / D | GB 50009; [group standard](https://www.ttbz.org.cn/Home/PdfFileStreamGet/c3QsNTMzNjU%28eq%29)† |
| Glass and frames | glass 25.6 kN/m³ (3 mm pane 7.8 kg/m²); wooden glazed windows 20–31 kg/m², steel 41–46 kg/m² | R/D | GB 50009 |

### 1c. Floors

| Quantity | Value | Tag | Source |
|---|---|---|---|
| Cement screed 20 mm | about 41 kg/m² | D | GB 50009 (mortar 20 kN/m³) |
| Small ceramic tile with bed | 0.55 kN/m² (56 kg/m²) | R | GB 50009 |
| Pine boards; hardwood boards 25 mm; joists | 0.18; 0.20; 0.20 kN/m² (a board floor on joists ≈ 41 kg/m²) | R/D | GB 50009 |
| 18 mm solid strip floor | oak 12.6 kg/m², pine 9 kg/m² | D | density × thickness: [GB 50176-2016 Table B.1](https://zh.wikisource.org/wiki/GB_50176-2016_%E6%B0%91%E7%94%A8%E5%BB%BA%E7%AD%91%E7%83%AD%E5%B7%A5%E8%AE%BE%E8%AE%A1%E8%A7%84%E8%8C%83); EU minimum oak floorboard 700 kg/m³, oak parquet 720, pine 430–480 ([EU 2014/1292 annex](https://legislation.gov.uk/eur/2014/1292/annexes/data.xht)) |
| 8 mm laminate | about 7 kg/m² | R†/D | [BerryAlloc data sheet](https://Gulvlageret.dk/images/BerryAlloc/connect%208_lam_berryalloc_tds_en.pdf)† |

**How sure.** The Harbin 490 mm wall comes from a primary project document and matches the U ≥1.25 measured before retrofit and `living.md`'s 1.28. Masses come straight from the national load code. Heihe is colder than Harbin, so 490 is a floor; no Heihe source was found, nor one for 620 mm walls in Heilongjiang. Not found: what partitions 1980s–90s Northeast flats actually used (120 mm brick, or 60–90 mm gypsum or slag panels; the Soviet blocks across the river used 80 mm gypsum-concrete), the thickness of inner load-bearing and stairwell walls (240 mm is standard practice, not sourced for Heihe), hollow-core self-weight tables, which way old flat doors open, and what floor finishes the flats had.

---

## 2. Bullets against walls, doors and cover

### 2a. The cartridges compared

| Cartridge (load) | Bullet, muzzle velocity, energy | Penetration claim | Tag | Source |
|---|---|---|---|---|
| 5.56×45 M855 (the US tables' round) | 4.0 g, 922–948 m/s, 1,700–1,800 J | 3 mm steel at 600 m | R | [Wikipedia, 5.56×45](https://en.wikipedia.org/wiki/5.56%C3%9745mm_NATO) |
| 5.45×39 7N6M / 7N10 / 7N24 (AK-74M, AK-12) | 3.4–4.2 g, 840–890 m/s, 1,330–1,460 J; steel or tungsten-carbide core | 7N6M 6 mm St3 at 300 m; 7N10 16 mm at 100 m | R | [Wikipedia, 5.45×39](https://en.wikipedia.org/wiki/5.45%C3%9739mm) |
| 5.8×42 DBP87 / DBP10 / DBP88 (QBZ-95, QBZ-191) | 4.15–5.0 g, 870–930 m/s, 1,800–1,930 J; steel core | DBP88 3 mm steel at 1,000 m; PLA claims 10 mm at 300 m (loading not stated) | R | [Wikipedia, 5.8×42](https://en.wikipedia.org/wiki/5.8%C3%9742mm) |
| 7.62×39 PS (AKM, SKS) | 7.9 g, 718 m/s, 2,040 J | 6 mm St3 at 300 m | R | [Wikipedia, 7.62×39](https://en.wikipedia.org/wiki/7.62%C3%9739mm) |
| 7.62×54R 57-N-323S, 7N14 (PKM, SVD) | 9.6–9.8 g, 823–830 m/s, 3,290–3,380 J; "comparable" to 7.62×51 NATO | 6 mm St3 at 520 m | R | [Wikipedia, 7.62×54R](https://en.wikipedia.org/wiki/7.62%C3%9754mmR) |
| 12.7×108 B-32 (Kord, NSV) | 48.3 g, 820–860 m/s, 16,200–17,900 J | 20 mm armour at 500 m (DShKM) | R | [Wikipedia, 12.7×108](https://en.wikipedia.org/wiki/12.7%C3%97108mm) |
| 12.7×99 (.50, for the US tables) | 42 g, 928 m/s, 18,050 J (a commercial load; M33 ball not listed) | — | R | [Wikipedia, .50 BMG](https://en.wikipedia.org/wiki/.50_BMG) |

### 2b. US Army tables (FM 3-06.11 ch. 7)

Rounds are fired at one spot in short bursts in a U pattern. Loophole = firing hole about 8 in (200 mm); mousehole = at least 24 × 30 in (610 × 760 mm); breach hole = about 50 × 30 in (1,270 × 760 mm).

| Quantity | Value | Tag | Source |
|---|---|---|---|
| 5.56, 25–100 m: 9 in (229 mm) double brick | first penetration 70 rounds; loophole 120 | R | FM 3-06.11 Table 7-2 |
| same: 14 in (356 mm) triple brick | 90; loophole 160 | R | same |
| same: 8 in (203 mm) reinforced concrete | 35; loophole 250 (cannot cut the bars) | R | same |
| same: 12 in cinder block with one brick of facing | loophole 60; breach hole 250 | R | same |
| same: 12 in sand-filled cinder block | loophole 35 | R | same |
| same: 24 in (610 mm) double sandbag wall | penetration only, 220 rounds | R | same |
| same: 16 in log wall; ⅜ in (9.5 mm) mild-steel door | penetration only, 1–3 rounds; 1 round | R | same |
| 7.62 NATO ball, 25 m | reinforced concrete 8 in: 7 in hole 100 rounds; triple brick 14 in: 7 in hole 170; block with brick facing 12 in: 6 in hole 30, 24 in hole 200; filled cinder block 12 in: through 18; double brick 9 in: through 45; double sandbag 24 in: through 110; log 16 in, steel door ⅜ in: 1 | R | FM 3-06.11 Table 7-5 |
| .50 ball, 35 m | reinforced concrete 10 in: 12 in hole 50 rounds, 24 in hole 100; 18 in: 7 in hole 140. Triple brick 12 in: 8 in hole 15, 26 in hole 50. Block with brick facing 12 in: 10 in hole 25, 33 in hole 45. 1 in armour plate: 1; double sandbag 24 in: 5; log 16 in: 1 | R (row reading uncertain: the PDF's text layer misplaces labels; this keeps the PDF's own order) | FM 3-06.11 Table 7-6 |
| .50 against thick concrete (25° obliquity) | 2 ft: 300 rounds at 100 m, 1,200 at 200 m; 4 ft: 600 / 2,400 | R | FM 3-06.11 Table 7-4 |
| Single 7.62 ball against cover | pine board: 13 in at 25 m, 41 in at 200 m (largest); dry loose sand 4.5–7 in; cinder block 8–10 in; concrete 2 in | R | FM 3-06.11 Table 7-3 |
| Range effects | 5.56 penetrates best at 200 m and poorly under 25 m (it yaws and breaks up); 7.62 best at 600 m and less hurt by short range; .50 hurt least | R | FM 3-06.11 §7-2, §7-3 |
| What stops a 5.56 under 50 m | one layer of well-packed sandbags; 2 in of plain concrete; a 55-gallon drum of water or sand; a sand-filled cinder block; plate glass at 45°; a brick veneer; a car body (enters, may not exit) | R | FM 3-06.11 §7-2c |
| What does not | thin wood panelling, plasterboard, plaster; desks and chairs. Books 18–24 in (46–61 cm) do stop it | R | FM 3-06.11 §7-2b |
| 7.62 and .50 | 7.62 also passes glass at 45°, hollow cinder block, both sides of a car, wooden houses; cannot reliably pass one sandbag layer at 50 m. .50 passes every common barrier except a sand-filled drum. Inner walls, floors, ceilings, furniture, appliances and bedding are "easily penetrated" by both | R | FM 3-06.11 §7-3c, d |
| The web left in a breach | machine-gun fire leaves a net of unbroken block; 1–2 minutes with an entrenching tool, crowbar or axe clears it | R | FM 3-06.11 §7-3d |

### 2c. Soviet and Russian manual figures

| Quantity | Value | Tag | Source |
|---|---|---|---|
| Steel-core bullets, 5.45 (AK-74) / 7.62×39 (AKM) | brick masonry at 100 m: 10–12 / 12–15 cm deep. Packed snow at 400 m: 50–60 / 60–70 cm. Packed loam at 400 m: 20–25 / 25–30 cm. Wall of dry 20 cm pine beams at 650 m: 50% through, both. Helmet at 800 / 900 m: 80–90% | R | [ak-info.ru, AKM vs AK-74](https://www.ak-info.ru/joomla/index.php/uses/12-spravka/90-akmvsak74) (copies the firing manuals; no citation given) |
| Full-power rifle table (weapon not named; steel-core and B-32 bullets) | brick masonry at 100 m: 12–15 cm; packed snow at 500 m: 70–80 cm; loose sandy loam at 500 m: 25–30 cm; 20 cm pine beams at 500 m: 25 cm (steel core) | R (weak) | [ckp-vmf.ru](https://ckp-vmf.ru/predelnaa-dalnost-poleta-puli-ak-74/) (garbled table, no citation) |
| 7.62×54R light bullet (1908) at 50 m | brick wall 15–20 cm; sand or earth 70 cm; wood 70–85 cm; packed snow 350 cm; steel plate 0.6 cm | R | [Криминалисты.ру, bullet action](https://kriminalisty.ru/stati-bullets-action/) |

### 2d. Mapping onto the Heihe block

| Quantity | Value | Tag | Source |
|---|---|---|---|
| 240 mm wall | ≈ FM "9 in double brick" (229 mm) | D | 9 × 25.4 = 229 |
| 370 mm wall | ≈ FM "14 in triple brick" (356 mm) | D | 14 × 25.4 = 356 |
| 490 mm outer wall | not tested; 5.56: first penetration about 110 rounds, loophole about 200 | D | straight-line from 229 → 356 mm (70 → 90, 120 → 160) out to 490 mm |
| 120 mm partition (plastered, about 155 mm in all) | one brick thick, like a "brick veneer": stops a single 5.56 under 50 m; Soviet depth in brick 10–12 cm (5.45), 12–15 (7.62×39), 15–20 (7.62×54R at 50 m), so single light rifle hits stop, full-power rifle hits often pass | D | FM §7-2c; 2c above |
| Light rifles against masonry | 5.45 and 5.8 behave like 5.56: same class of energy (1,330–1,930 J against 1,700–1,800) and steel cores | D | 2a |
| 7.62×39 | between 5.56 and 7.62 NATO; brick depth 13.5 against 11 cm means about 0.8 × the 5.56 rounds | D | 11 ÷ 13.5 = 0.81 |
| 7.62×54R | use the 7.62 NATO table: energy within 2% (3,290–3,380 J against about 3,300) | D | 2a |
| 12.7×108 | use the .50 table: 16–18 kJ against 18 kJ | D | 2a |
| Steel security door, 0.8–1.0 mm skins | gives no protection: FM's 9.5 mm mild-steel door is pierced by one round of any calibre | D | FM Tables 7-2, 7-5 |
| Snow | a 1 m wall of packed snow stops every rifle round in the tables | D | deepest figure 70–80 cm |

**How sure.** The US tables are measured and official; they are the only source with rounds needed for a hole. The mapping onto Chinese walls and Russian cartridges is by thickness and muzzle energy and is the weakest step: brick strength and mortar quality vary (the Harbin report says joints were often not full, which makes walls weaker). The Soviet figures come from secondary copies of firing manuals, not the manuals themselves. The .50 table's rows are read from a damaged text layer. Not found: any test with 5.45, 5.8 or 12.7×108 against brick; anything on hollow-core slabs; anything on Chinese gypsum or slag partitions (treat them as plasterboard).

---

## 3. Breaching walls

### 3a. Weapons against walls

| Quantity | Value | Tag | Source |
|---|---|---|---|
| Light shaped-charge rockets (AT4, Carl Gustav) | none breaches a wall in one shot; 3–5 rounds to get through a brick wall; the hole is often too small even for a loophole; only people in line with the hit are hurt | R | FM 3-06.11 §7-5 |
| RPG-7 PG-7VL (93 mm HEAT) | pierces at least 1.7 m brick, 1.2 m reinforced concrete, 2.4 m logs and soil; 300 m effective | R (maker's claim) | [Rosoboronexport PG-7VL sheet](https://bulletpicker.com/pdf/Russian-Defense-Export-PG7VL.pdf) |
| RPG-7 wall-breaching round WB-7 (Bulgaria) | through a 375 mm brick wall; 2.95 kg grenade | R (maker) | [VMZ, WB-7V](https://vmz.bg/en/production/ammunition-for-rpg-7v-portable-anti-tank-rocket-propelled-grenade-launcher/izstrel-wb-7v-sies-stenoboina-granata-wb-7) |
| RPG-7 thermobaric TB-7V / TBG-7V | 4.0 kg grenade, against people in the open and in shelters, structures, light vehicles; no figure for walls | R | [VMZ, TB-7V](https://vmz.bg/en/production/ammunition-for-rpg-7v-portable-anti-tank-rocket-propelled-grenade-launcher/izstrel-tb-7v-s-termobaricna-granata-tb-7) |
| RShG-2 / RShG-1 (one-shot thermobaric) | RShG-2: 3.8 kg, to 115 m, blast claimed about 3 kg TNT, 500 mm brick; RShG-1: about 5 kg TNT | R / R† | [Modern Firearms, RShG-2](https://modernfirearms.net/en/grenade-launchers/russia-grenade-launchers/rshg-2-eng/); [Weapon Systems, RShG-1](https://weaponsystems.net/system/1360-RShG-1)† |
| RPO-A Shmel | 11 kg, one shot, carried in pairs; effect "comparable to that of a 152mm artillery round"; "pocket artillery" in Grozny | R | [Oliker, RAND MR-1289, 2001](https://www.rand.org/content/dam/rand/pubs/monograph_reports/MR1289/RAND_MR1289.pdf) |
| 40 mm HEDP (US) | penetrates every interior partition, splinters plaster walls leaving a rifle-sized hole; 6–8 in (150–200 mm) of brick per round from the MK 19; the single-shot launcher "cannot reasonably" breach an outer wall | R | FM 3-06.11 §7-4. Russian VOG-25 and VOG-17 are plain HE-fragmentation, with no shaped charge |
| Hand grenade fragments | pierce plasterboard partitions; cannot pierce one sandbag layer, a cinder block or a brick building; furniture, mattresses, doors and books stop them; floor bursts send spall to the floor below, wooden floors worst | R | FM 3-06.11 §7-8 |
| 25 mm HEI-T against walls | 5 in brick: loophole 30, breach 60 rounds; 8 in reinforced concrete: 15 and 25 (bars stay); 25 mm "more easily defeats brick walls, regardless of their thickness". The Russian 30 mm 2A42/2A72 (BMP-2, BTR-82A) is the nearest equivalent | R | FM 3-06.11 Table 7-13 |
| Tank main gun | one HEAT round normally makes a breach hole in all but the thickest masonry and demolishes brick veneer; leaves the bars in concrete; 105 mm HEP cuts bars and leaves a 20 in (510 mm) hole; 120 mm multipurpose round makes about 24 in (610 mm) holes in concrete; at 45° holes are a third smaller; the dust hides the target for 2–3 minutes | R | FM 3-06.11 §7-11 |
| 155 mm high explosive | penetrates up to 38 in (970 mm) of brick or plain concrete, 28 in of reinforced; 5 rounds make a 1.5 m breach in a 1 m wall, about 10 in a 1.5 m wall | R | FM 3-06.11 §7-12 |
| Indirect fire into a town | hits roofs and upper floors, not walls; needs double the usual rounds among tall buildings; up to 25% of HE rounds fail to go off on hard surfaces | R | FM 3-06.11 §7-12 |
| Mortars | 60 mm: will not pierce most roofs; direct hit ≈ 0.5–0.9 kg TNT. 81 mm: ≈ 0.9 kg; pierces light roofs with delay fuze. 120 mm: ≈ 4.5 kg; "can penetrate deep into a building" | R | FM 3-06.11 §7-9 |
| Demolition charges | about 4.5 kg (10 lb) of plastic explosive makes a walk-through hole in an average masonry wall; mouseholes "can be created with explosives" but mechanical means should come first | R | FM 3-06.11 §7-14; [ch. 8](https://www.theblackvault.com/documents/fm/fm30611/ch8.pdf) |
| Russian MoD, 2022 recommendations from Ukraine | passages through fences and house walls made by tank fire; every assault-platoon soldier carries demolition means for passages inside buildings; after clearing one stairwell, break through the second-floor flat wall into the next | R | [Russian MoD recommendations, Dec 2022 (published by the Estonian Defence Forces)](https://mil.ee/wp-content/uploads/2024/10/20221210_AK_VF_metoodilised_soovitused_salk_lahingus_linnas_metsas.pdf) |

### 3b. By hand

| Quantity | Value | Tag | Source |
|---|---|---|---|
| Dismantling brickwork (ЕНиР §Е20-1-2) | walls by hand 2.6 / 3.2 / 4.3 man-hours per m³ on lime / lime-cement / cement mortar; partitions 3.3 / 4.1 / 5.3; with a pneumatic hammer walls 1.6–2.8 | R | [ЕНиР Е20-1](https://dnaop.com/html/54402_2.html) |
| Cutting openings in brick walls (ДБН Д.2.4-3-2000) | by hand about 17.6 man-hours per m³, by pneumatic hammer about 10.6, reveals trimmed neat (table garbled) | R | [ДБН Д.2.4-3-2000](https://dnaop.com/html/56217_5.html) |
| Holes by hand | 250 × 250 mm socket about 1.0 man-hour; a hole over 25 mm through 1 / 1½ / 2 bricks 1.25 / 1.87 / 2.35 man-hours | D | [ДБН Д.2.4-3-2000](https://dnaop.com/html/29945_7.html) (given per 100) |
| Crawl hole 600 × 750 mm through a 120 mm partition | 0.054 m³: 11–17 min at dismantling rates; about 57 min at the neat-opening rate | D | 0.45 m² × 0.12 m × 3.3–5.3 or × 17.6 |
| Same through a 240 mm wall | 0.108 m³: 17–28 min at dismantling rates; about 1.9 h at the neat-opening rate | D | × 2.6–4.3 or × 17.6 |
| US barrier tests | ordinary wood and concrete-block walls penetrated in under 2 minutes; a man-passable hole through 4 in reinforced concrete in 4 min, 8 in about 12 min | R† | [DTIC ADA024053, summary of NBS tests](https://apps.dtic.mil/sti/pdfs/ADA024053.pdf)† |
| US Navy security handbook | existing walls against a "medium" threat: stud walls 1.6 min, masonry 5.5, reinforced concrete 7.5; "high" threat 1.5 / 18 / 35 min (tool sets not defined on the page) | R | [MIL-HDBK-1013/1A, Table 37](https://navalfacilities.tpub.com/1013_1a/1013_1a0179.htm) |
| Firefighters on reinforced wallboard | a 12 lb sledgehammer had not broken through after 14 swings; a pick-head axe went through on the 6th | R† | [Fire Engineering](https://www.fireengineering.com/fire-safety/construction-hazards-breaching-hi-impact-xp-wallboard-with-fiberglass-mesh/)† |
| Doctrine | sledgehammers, bolt cutters, saws and crowbars are the first choice, "sometimes too slow" | R | FM 3-06.11 ch. 8 |

### 3c. In real battles

| Quantity | Value | Tag | Source |
|---|---|---|---|
| Stalingrad | shock groups of 50–100 men in 3–5-man infantry-engineer squads; buildings changed hands dozens of times | R | [MWI Urban Warfare Project, Stalingrad](https://mwi.westpoint.edu/urban-warfare-project-case-study-1-battle-of-stalingrad/) |
| Grozny 1999–2000 | Chechens "broke holes in first-floor and basement walls of adjoining buildings"; Russians "lucky if they advanced 100 meters per day"; storm-group core of RPG, automatic rifle and sniper plus 2 riflemen, Shmel gunners attached; sloped add-on roofs blunted the Shmel | R | RAND MR-1289 |
| Grozny 1994–95 | a fifth of the artillery fired was smoke or white phosphorus; mortars caused the most casualties | R | [Grau and Thomas, *Soft Log and Concrete Canyons*](https://www.canada.ca/en/army/services/line-sight/articles/2023/01/russian-urban-combat-tactics-in-grozny.html) |
| Fallujah 2004 | one Marine tank company fired about 1,600 main-gun rounds and over 121,000 7.62 mm rounds in 8 days, mostly within 200 m; about 6 satchel charges and 10 rockets per assault team a day; insurgents made mouseholes within and between buildings; about 30,000 buildings cleared; over 60% of buildings damaged, 20% destroyed | R | [MWI, Fallujah](https://mwi.westpoint.edu/?p=20708) |
| Mosul and Raqqa | "mouse holes" are man-sized holes joining buildings; "murder holes" are small firing holes | R | [MWI, Islamic State's way of urban warfare](https://mwi.westpoint.edu/guide-islamic-states-way-urban-warfare/) |
| Ukrainian territorial defence, as Russians saw it | move between buildings through wall breaches and underground; rubble barriers up to 5 m; 4–5-man teams, up to 20 a building | R | [Grau and Bartles, Canadian Army Journal 21.2, 2025](https://www.canada.ca/en/army/services/canadian-army-journal/articles/2025/21-2-grau-russian-observations-of-ukrainian-territorial-forces.html) |
| Russian assault detachment (2022 recommendations) | 3 T-72s, 12 RPO gunners, 6 + 6 guns; objective one or two blocks; 3 men clear a one-room flat | R | Russian MoD recommendations, above |
| Avdiivka, early 2024 | up to 125 glide bombs a day in the final week | R† | [Telegraph via Yahoo](https://sg.news.yahoo.com/building-destroyers-russian-glide-bombs-153909916.html)† |

**How sure.** The weapon effects are from one official manual and makers' sheets; the makers' figures are claims, not tests. No account from Ukraine gives hits per wall or per flat, and no measured time for a combat mousehole with a sledgehammer was found. The labour norms bracket it: about 10–30 minutes at dismantling rates (working from a free edge), 1–2 hours for a neat opening. A first hole through an intact wall sits between the two.

---

## 4. Blast on buildings and people

### 4a. Buildings

Most building thresholds come from nuclear or very large charges, where the wave lasts long. Shell- and grenade-sized charges need more pressure for the same damage; a Russian civil-defence method multiplies explosive-charge pressure by about 1.66 ([TPU exercise 4](https://portal.tpu.ru/SHARED/s/SVETANAZ/academics/Tab5/%D0%BF%D1%80%204.pdf)).

| Quantity | Value | Tag | Source |
|---|---|---|---|
| Window glass | breakage starts at 0.4 kPa; typical 1.0–1.5 kPa; windows usually shatter, frames sometimes fail at 3.4–6.9 kPa | R | [Gi et al. 2018](https://arxiv.org/pdf/1802.07299); [FEMA 426 Table 4-3](https://www.fema.gov/pdf/plan/prevent/rms/426/fema426_ch4.pdf); [Glasstone and Dolan, ch. 5, Table 5.145](https://fourmilab.ch/etexts/www/effects/eonw_5.pdf) |
| Pane breakage probability (2 mm pane) | 5% at 1.7 kPa, 50% at 7.8, 90% at 25 | D | probit Y = −4.77 + 1.09 ln p (Pa) in Gi et al. 2018; a 6 mm pane needs about 4× the pressure |
| Brick-walled flats, light damage: windows and doors blown in, partitions cracked | about 6.9 kPa | R | Glasstone Table 5.139a, §5.143 |
| UK house damage classes by charge size (1 t / 10 t / 100 t TNT) | panes and ceilings 5/3/3 kPa; partitions wrenched 12/8/8; roof partly down, walls partly 28/17/16; beyond repair, half the brickwork down 80/36/35; demolished 180/80/76 | R | [Mercx, Weerheijm, Verhagen (TNO), IChemE SS124, Table 2](https://www.icheme.org/media/11988/xi-paper-17.pdf) |
| Russian civil defence, brick buildings ≥3 storeys | weak / medium / strong damage 7.8–12 / 12–20 / 20–29 kPa; for an explosive charge × 1.66: 13–20 / 20–33 / 33–49 kPa | R / D | TPU exercise 4, Table 3 |
| Unreinforced brick wall panel 200–300 mm | fails at 21–69 kPa facing the blast; twice that side-on | R | Glasstone Table 5.145 |
| Concrete-block walls | fail at 12–20 kPa | R | FEMA 426 Table 4-3 |
| Two-storey brick house (test) | 12 kPa heavy but repairable; 34 kPa beyond repair, walls out, roof off, first floor down | R | Glasstone §5.66–5.68 |
| Reinforced concrete | severe damage 41–62 kPa; most buildings destroyed 69–83 kPa | R | FEMA 426 Table 4-3 |
| Reflection off a wall facing the blast | 2.1× at 7 kPa, 2.3× at 35, 2.5× at 70 kPa, up to 8× | D | Rankine–Hugoniot: Pr/Ps = 2(7P0 + 4Ps)/(7P0 + Ps) |

### 4b. People

| Quantity | Value | Tag | Source |
|---|---|---|---|
| Eardrums (long wave) | threshold 34 kPa; 50% at 103–138 kPa (over 20 years old) | R | [Glasstone ch. 12, Table 12.38](https://fourmilab.ch/etexts/www/effects/eonw_12.pdf) |
| Lungs | threshold about 83 kPa; severe about 172 kPa | R | same |
| Death from the pressure wave itself | about 1% at 276 kPa, 50% at 427 kPa (long wave); 1.4–2.8 MPa for short pulses under about 1 ms | R | same, §12.37 |
| Being thrown | at 37 kPa a standing dummy flew 4 m and slid 3 m; a prone one did not move. Hitting a hard surface: deaths begin at 6.4 m/s | R | same, §12.49 |
| Window glass as missiles | at 13 kPa fragments fly at about 33 m/s; serious wounds from a 10 g piece begin at 30 m/s | R | same, Tables 12.43, 12.47 |
| Indoors against outdoors, Israeli bombings | hospital deaths 49% on buses against 7.8% in the open; primary blast injury 78% against 34% | R† | [Leibovici et al., J Trauma 1996](https://pubmed.ncbi.nlm.nih.gov/8970558/)† |

### 4c. Munitions and distances

Distances are derived with the Kinney–Graham free-air curve for TNT ([formula](https://www.dlubal.com/en/support-and-learning/support/formulas/000875)): R = Z · W^⅓, with Z = 28.6 at 3 kPa, 13.3 at 7, 8.7 at 12, 6.2 at 20, 4.7 at 33 and 3.0 at 83 kPa (m/kg^⅓). W is the fill as TNT, without the casing. Casing takes much of the energy (Fisher: f = 0.2 + 0.8/(1 + case/fill), about 0.3 for shells), and a burst on the ground counts about double, so for a cased shell on the ground multiply the distances by about 0.8 (D: (2 × 0.3)^⅓ = 0.84).

| Munition | Fill (TNT equivalent W) | Distance at 3 / 12 / 20 / 33 / 83 kPa | Tag | Source of the fill |
|---|---|---|---|---|
| RGD-5 grenade | 110 g TNT | 14 / 4.2 / 3.0 / 2.2 / 1.4 m | R / D | [Wikipedia, RGD-5](https://en.wikipedia.org/wiki/RGD-5) |
| F-1 grenade | 60 g | 11 / 3.4 / 2.4 / 1.8 / 1.2 m | R† / D | [Wikipedia, F-1](https://wikipedia.com/wiki/F1_grenade_(Russia))† |
| RGO / RGN | 90–97 g A-IX-1 (W ≈ 0.12) | 14 / 4.3 / 3.0 / 2.3 / 1.5 m | R† / D | [RGO](https://en.wikipedia.org/wiki/RGO_hand_grenade)† |
| VOG-25 (40 mm) / VOG-17 (30 mm) | 48 / 32 g A-IX-1 (W 0.062 / 0.042) | 11 / 3.5 / 2.5 / 1.9 / 1.2 m and 10 / 3.0 / 2.2 / 1.6 / 1.0 m; maker's kill radius from fragments at least 6 m | R / D | [Arcus VOG-25](https://arcus.bg/40mm-vog-25-he-high-explosive-grenade/); [Arcus VOG-17](https://arcus.bg/wp-content/uploads/2020/04/Arcus-VOG-17-Technical-Specs.pdf) |
| RPG-7 OG-7V (fragmentation) | 210 g A-IX-1 (W 0.27) | 19 / 5.7 / 4.0 / 3.0 / 1.9 m | R / D | [Wikipedia, RPG-7](https://en.wikipedia.org/wiki/RPG-7) |
| RPG-7 PG-7VL (HEAT) | 730 g OKFOL (W 0.95; much goes into the jet) | 28 / 8.6 / 6.1 / 4.6 / 2.9 m, an upper bound | R / D | same |
| 82 mm mortar O-832 | 0.4 kg | 21 / 6.4 / 4.6 / 3.5 / 2.2 m | R / D | [Potapov, Russian mortar ammunition](https://losthistory.net/vif2/guns/project_4.html) |
| 120 mm mortar OF-843A | 1.58 kg | 33 / 10 / 7.3 / 5.5 / 3.5 m | R / D | same |
| 125 mm tank HE-FRAG 3OF26 | 3.4 kg A-IX-2 (W 4.6) | 48 / 15 / 10 / 7.8 / 5.0 m | R / D | [Wikipedia, 125 mm ammunition](https://en.wikipedia.org/wiki/125_mm_smoothbore_ammunition) |
| 152 mm OF-540 | 5.9 kg | 52 / 16 / 11 / 8.5 / 5.4 m | R / D | [Potapov, separate-loading rounds](https://losthistory.net/vif2/guns/project_2.html) |
| RPO-A / Shmel-M | quoted as 5–6 kg TNT (W 5.5) | 51 / 15 / 11 / 8.3 / 5.3 m | R† / D | [Wikipedia, RPO-A](https://en.wikipedia.org/wiki/RPO-A_Shmel) |
| FAB-500 (glide bomb) | 200–300 kg (W 250) | 180 / 55 / 39 / 30 / 19 m | R† / D | [Kommersant](https://www.kommersant.ru/doc/6688040)† |
| FAB-1500 | 676 kg | 250 / 77 / 55 / 41 / 26 m | R† / D | same |
| TOS-1A rocket, TBG-7V, RShG-1/2 | TNT equivalents not found (RShG claims 3–5 kg, above) | — | — | — |

### 4d. Inside a room against outside the wall

| Quantity | Value | Tag | Source |
|---|---|---|---|
| Gas pressure left in a closed room | ΔP ≈ (γ − 1) · E / V with γ ≈ 1.4; a standard design curve over-predicted measured TNT tests by 27% | R | [Farrimond et al. 2024, Proc. R. Soc. A](https://eprints.whiterose.ac.uk/id/eprint/215029/1/farrimond-et-al-2024-experimental-studies-of-confined-detonations-of-plasticized-high-explosives-in-inert-and-reactive.pdf) |
| A 12 m² room (32 m³) | grenade (0.11 kg) 5.8 kPa; 82 mm bomb (0.4 kg) 21 kPa; 120 mm bomb (1.58 kg) 83 kPa; Shmel (5.5 kg) 288 kPa, before reflections and afterburning | D | 0.4 × W × 4.184 MJ/kg ÷ V |
| Light anti-armour round bursting in a room | dust and overpressure that "can temporarily incapacitate personnel inside the structure near the point of detonation" | R | FM 3-06.11 Table 7-10 |
| Firing rockets out of a room | no serious hazard in tests; small frame buildings can lose rear walls, windows and doors; large rooms slight damage | R | FM 3-06.11 §7-5b |
| Blast through broken windows | causes eardrum and lung injury inside | R | FEMA 426 §4.1 |

**How sure.** Building and body thresholds are well sourced but mostly for long waves, so for grenades and shells they are lower bounds, and the 1.66 factor is one way to correct. Glass breakage varies so much with pane size and thickness that a probability serves better than a line. Fills come from makers' sheets or consistent reference pages. The free-air curve is rough within a metre or two of a grenade, and beyond the 33 kPa distance fragments, not the wave, do most of the harm. Not found: measured failure pressures for interior doors, plasterboard and 120 mm brick partitions; TNT equivalents for TOS-1A and TBG-7V.

---

## 5. Doors, furniture and floors as boards and fuel

A "board" in `data/home.json` is about 0.75 m² of furniture panel. Stove hours are for the 4.5 kW stove at 50% (`living.md` Fuel): 2.2 kg/h of wood, or 1.96 kg/h of particleboard (9 kW ÷ 4.58 kWh/kg).

### 5a. What each item gives

| Item | Mass | Boards | Stove hours | Time to take apart | Tag | Source |
|---|---|---|---|---|---|---|
| Hollow-core interior door, 0.8 × 2.0 m | 14 kg (12–18) | 2 (two thin skins of 1.6 m² each, counted at half) | 7 | off its hinges under 20 min | D / R | `living.md` §5c; [Studiomatrx](https://www.studiomatrx.org/guides/solid-vs-hollow-core-doors-india)†; ЕНиР §Е20-1-149: take off, saw and rehang a leaf 0.33 man-hours ([ЕНиР Е20-1](https://dnaop.com/html/54402_14.html)) |
| Solid-core door | 24 kg (1,981 × 686 × 35 mm) | 2 | 11 | as above | R / D | [B&Q, Jeld-Wen solid-core door](https://www.diy.com/departments/jeld-wen-linea-solid-core-unglazed-flush-white-internal-door-h-1981mm-w-686mm-t-35mm/5016622334718_BQ.prd) |
| Solid pine door, 40 mm | 32 kg | 2 (1.6 m² ÷ 0.75) | 15 | as above | D | `living.md` §5c |
| Two-door particleboard wardrobe | 93 kg (a smaller 79 × 50 × 180 cm one 51 kg) | 8 (7.9 m² of 16 mm board ÷ 0.75 = 10.5, a quarter lost to breakage) | 47 | not found | D / R† | `living.md` §5c; [Wayfair listing](https://www.wayfair.ie/furniture/pdp/rosalind-wheeler-ommegang-2-door-wardrobe-i100112564.html)† |
| Dining table, pine | 21 kg | 1 (top 0.9 m²) | 10 | not found | D | `living.md` §5c |
| Chair | 5 kg | 0 | 2.3 | not found | D | `living.md` §5c |
| Wooden floor, 1 m² | pine 9 kg, oak 12.6–14 kg; boards on joists about 41 kg/m² with the joists | 1 (1.33 m², less waste) | 4–6 (pine to oak); 18 with joists | floorboards 0.17 man-hours/m²; strip parquet 0.30 (on battens) or 0.35 (on mastic); joists 4.1 per 100 m | D / R | 1c; [ЕНиР §Е20-1-62](https://dnaop.com/html/54402_7.html) |
| Wood won from an oak floor | 40–47 kg per man-hour | — | — | — | D | 14 kg ÷ 0.30–0.35 h |

### 5b. Sieges

| Quantity | Value | Tag | Source |
|---|---|---|---|
| Leningrad, 1 Oct 1941 | firewood stock about 120,000 m³, not two weeks of peacetime demand; wooden buildings pulled down from December gave about 150,000 m³; 325 t of coal left for city users | R | [Prigodich, DHFSS 2026](https://www.atlantis-press.com/article/126027292.pdf) |
| Leningrad, households | furniture, parquet, books and fences burned in burzhuika stoves | R† | [news.ru](https://news.ru/family/nauka/blokadnyj-byt-burzhujki-voda-kipyatok-i-odezhda-v-osazhdennom-leningrade)† |
| Sarajevo, 1993 | most boulevard trees cut down and parquet floors "ripped up" | R | [UPI, 23 Dec 1993](https://www.upi.com/Archives/1993/12/23/When-they-fled-across-the-Miljacka-river-from-the/5005756622800/) |
| Sarajevo prices, 1992–93 | 350 DM a cubic metre of wood; a car swapped for about 1.5 m³ | R† | [FAMA](https://famacollection.org/sarajevo-eng/ktmsa-4-19)†; [Peter Maass](https://petermaass.com/?p=3505)† |
| Aleppo, Oct–Nov 2016 | firewood $400 a tonne against $120 before the siege; furniture broken up, plastic and old clothes burned | R† | [Al-Monitor](https://al-monitor.com/originals/2016/10/aleppo-eastern-opposition-regime-siege-winter.html)†; [Syria Direct](https://syriadirect.org/?p=22347)† |
| Mariupol, March 2022 | trees cut and furniture sawn up for cooking on brick stoves in the yards | R† | [Al Jazeera, 18 Mar 2022](https://www.aljazeera.com/news/2022/3/18/russia-ukraine-war-mariupol-siege-survivor)†; `home.md` §4b |

**How sure.** Masses and energies are standard; board counts and stove hours are arithmetic. Every siege account names furniture, parquet, books and trees, but none says how long a door or wardrobe kept a stove going, how many doors a building lost, or how long it took to break up a wardrobe. The door-removal norm is for a carpenter rehanging a door and is an upper bound.

---

## 6. Fire in a brick-concrete block

| Quantity | Value | Tag | Source |
|---|---|---|---|
| Fire load, Chinese flats (38 high-rise blocks) | living room 181 ± 80, bedroom 499 ± 193, kitchen 441 ± 361 MJ/m²; all rooms 339 ± 247 | R | [Yin et al. 2023, *Fire* 6(4):147](https://www.mdpi.com/2571-6255/6/4/147) |
| Fire load, Eurocode dwellings; Finnish blocks | mean 780 MJ/m² (80th percentile 948); Finnish flats 391, about 60% of it furniture | R | [VTT working paper 139, 2010](https://publications.vtt.fi/pdf/workingpapers/2010/W139.pdf) |
| Time to flashover | modern furnished room 3:20–4:45 min; older-style room 29:30–34:15 min | R | [Kerber, *Fire Technology* 48, 2012](https://technicalpanels.fsri.org/docs/Analysis_of_Changing_Residential_Fire_Dynamics_and_Its_Implications_on_Firefighter_Operational_Timeframes.pdf) |
| Windows failing in a room fire | modern double glazing 4–5 min; old single glazing 10–14 min | R | same, Table 5 |
| Interior door burning through | about 5 min | R | same, Table 6 |
| How long a room burns | 15 m² at 780 MJ/m² with one 1.5 × 1.5 m window: about 42 min; two windows: 21 min; whole 60 m² flat with 4.5 m² of openings: about 56 min | D | burning rate about 6 kg wood/min per m^2.5 of A√H ([NBS 8147](https://nvlpubs.nist.gov/nistpubs/Legacy/RPT/nbsreport8147.pdf)†); 16.7 MJ/kg |
| Fire climbing the façade | flames reach well above the window head; window above gets about 75 kW/m²; windows break within about 15 min | R | [BRANZ SR32, Moss 1990](https://www.branz.co.nz/documents/522/SR32_Facade_fire_spread_in_multi-storey_buildings.pdf) |
| Smoke in the corridor and stair | Chinese drill: corridor smoke-logged in about 8 min, near-zero visibility on the stair with its door open | R† | [Zhejiang Legal Daily, 12 Dec 2025](https://zjfzb.zjol.com.cn/images/2025-12/12/zjfz2025121200004v01n.pdf)† |
| Open or closed flat door | open: hallway near 400 °C and 10,000 ppm CO, fatal in 1–3 min; closed: the next flat stays survivable | R† | [UL FSRI, Close Your Door](https://fsri.org/program-update/close-you-doze-series-after)† |
| Big buildings | may burn easily but usually stay standing; 24–48 h to burn out and cool enough to enter; uncontrolled fires can do more damage than any other factor | R | FM 3-06.11 §7-1, §7-15 |
| Mariupol 2022, no fire service | top-floor flats burned with no one to put them out, fire spreading down toward the basement shelter; residents fought it all night without water; a block's east side burned out; crews came and left under shelling | R | [HRW, *Our City Was Gone*](https://www.hrw.org/feature/russia-ukraine-war-mariupol/report) |
| China, winter fires (2019–23 average) | homes 36.9% of winter fires but 82% of winter fire deaths; nights 39.8% of fires, 56.1% of deaths; electrical 27.5%, careless use of fire 22.6% | R | [National Fire and Rescue Administration via The Paper, 22 Nov 2024](https://m.thepaper.cn/newsDetail_forward_29423707) |

**How sure.** Fire loads, flashover and failure times and the Chinese statistics are measured. Burn durations are estimates good to about ±50%. Not found: a fire-load survey of older Chinese brick flats, fire through hollow-core slab gaps, the GB 50016 fire-resistance table for brick walls (not readable in the copy found), the rule for solid wall between windows of successive floors, measured minutes for a 5-storey stairwell to fill, and counts of burned floors in Mariupol blocks.

---

## 7. Damage states of apartment blocks

| Quantity | Value | Tag | Source |
|---|---|---|---|
| UNOSAT classes used in Ukraine | possible (debris near, indirect signs); moderate (visible damage to walls and roof); severe (walls badly damaged, roof destroyed); destroyed (a few wall remnants, no roof) | R | [REACH terms of reference, July 2022](https://repository.impact-initiatives.org/document/reach/40e04651/REACH_UKR_ToR_Residential-Damage-Analysis_July-2022_external.pdf) |
| EMS-98 grades for masonry | 1 hairline cracks; 2 cracks in many walls, plaster falls; 3 large cracks in most walls, partitions and gables fail; 4 serious wall failure, roofs and floors partly down; 5 total or near-total collapse | R | [EMS-98](https://sid.ipe.muni.cz/ems-98_eng.pdf) |
| Mariupol centre, 20 May 2022 | 443 of 477 high-rise blocks (93%) damaged or destroyed; 447 buildings on the occupiers' demolition list by March 2023 | R | [HRW, damage assessment](https://www.hrw.org/feature/russia-ukraine-war-mariupol/damage-assessment) |
| Mariupol, city council | 90% of housing damaged, over half destroyed | R† | [Ukrinform](https://ukrinform.net/rubric-ato/3627389-invaders-massively-demolishing-apartment-blocks-in-mariupol.html)† |
| Izium, residential mix | 37% moderate, 25% severe, 23% destroyed | R† | [REACH, Izium 2024](https://repository.impact-initiatives.org/document/impact/b6255810/UKR2310_DIA_Damage-Impact-Analysis-Izium_February-2024.pdf)† |
| Borodianka, 1–2 Mar 2022 | 8 blocks hit from the air; in block 359 "the whole middle section of the building had collapsed" onto the basement shelter, at least 23 dead there | R | [Amnesty, May 2022](https://www.amnesty.org/en/latest/news/2022/05/ukraine-russian-forces-must-face-justice-for-war-crimes-in-kyiv-oblast-new-investigation/) |
| Izium five-storey block, March 2022 | hit in the middle, all five storeys of the central part fell onto the basement; hole at least 15 m wide; at least 44 dead; fits a 500 kg bomb with a delay fuze; about a month of digging | R | [HRW, Izium](https://www.hrw.org/news/2023/03/22/ukraine-izium-apartment-victims-need-justice) |
| Dnipro, 14 Jan 2023 (Kh-22 on a 9-storey block) | one section brought down: 72 flats, about 230 more damaged, 46 dead | R / R† | [Kyiv Independent](https://kyivindependent.com/national/what-we-know-about-the-missile-that-likely-destroyed-dnipro-apartment-block) |
| Uman, 28 Apr 2023 (Kh-101) | one stairwell section collapsed: 27 of its 46 flats destroyed, 23 dead | R† | [Wikipedia](https://www.wikipedia.org/wiki/2023_Uman_missile_strike)† |
| Kyiv, one district, one night of 2025 | 54 blocks and 723 flats damaged | R | [Kyiv Independent via Yahoo](https://www.yahoo.com/news/russias-24-april-attack-kyiv-170544505.html) |
| Rescue | trapped survivors often cannot be reached without heavy machinery | R | FM 3-06.11 §7-15 |

**How sure.** The class schemes and the single-strike cases are primary. They give a ladder: windows out from a nearby blast; holes and cracks from direct hits; burned flats; roof gone and walls broken; one stairwell section collapsed (heavy bomb or missile); destroyed. Not found: how many shells or tank rounds a 5- or 9-storey block takes before a section falls.

---

## Suggested game numbers

### Materials of the block

| Number | Value | Tag |
|---|---|---|
| Outer wall | 490 mm solid brick, plastered inside: 930 kg/m² | R (Harbin) / D |
| Outer wall with later insulation | + 70 mm EPS outside, in 30% of Heihe blocks | R (Harbin retrofit) / P (share) |
| Inner load-bearing and stairwell walls | 240 mm brick, plastered both sides: 510 kg/m² | P (standard practice) / D |
| Partition between rooms | 120 mm brick, plastered: 290 kg/m² (60% of flats); 60–90 mm gypsum or slag panel (40%) | P / D |
| Floors and roof | 120 mm hollow-core planks, 2.7–2.8 m storeys | R / D |
| Flat door | steel security door 85 kg, 0.8 mm skins (old 丙/丁), 1.0 mm in a replaced door | R / D |
| Interior doors | hollow core 14 kg (70%) or solid 32 kg (30%) | D / P |
| Unit door | steel, intercom lock, in blocks retrofitted after 2010 | R (Harbin) / P |
| Windows | old double sash with wood or steel frames and 3 mm glass, or plastic-steel double glazing in half of flats | R / P |

### Bullets through walls and cover

Classes: **L** light rifle (5.45, 5.56, 5.8), **M** 7.62×39, **F** full-power rifle and machine gun (7.62×54R), **H** heavy machine gun (12.7×108). "Through" is the chance one hit passes with harm behind; rounds are hits on one spot.

| Material | Through on one hit (L / M / F / H) | Rounds for a loophole, 200 mm (L / F / H) | Rounds for a crawl hole (F / H) | Tag |
|---|---|---|---|---|
| Plaster, gypsum panel, wooden door, steel security door, glass, furniture | 1 / 1 / 1 / 1 | — (a burst makes a hole) | kicked or chopped through in 30 s | R (FM) |
| 120 mm brick partition | 0.1 / 0.25 / 0.5 / 1 | 60 / 55 / 5 | 80 / 15 | D (half of the 240 figures; crawl hole from FM block wall × 4.5/12) / P (through) |
| 240 mm brick wall | 0 / 0 / 0 / 0.3 | 120 / 110 / 11 | 300 / 40 | R (L) / D (F: 170 × 9/14; H: 15 × 9/12, 50 × 9/12) / P (F crawl) |
| 370 mm brick wall | 0 / 0 / 0 / 0 | 160 / 170 / 18 | 450 / 60 | R (L, F) / D (H × 14/12) / P (F crawl) |
| 490 mm outer wall | 0 / 0 / 0 / 0 | 200 / 230 / 24 | 600 / 80 | D (straight-line) / P (F crawl) |
| 120 mm hollow-core slab | 0.05 / 0.1 / 0.3 / 1 | 75 / 30 / 12; the steel strands stop a crawl hole | — | D (FM reinforced concrete × 60 mm of solid concrete ÷ 203 or 254 mm; the 60 mm is P) |
| Single sandbag layer (one sack, about 30 cm) | 0 / 0.1 / 0.3 / 1 | — | — | R (FM: L stopped, F "cannot reliably") |
| Double sandbag wall, 60 cm | 0 / 0 / 0 / 0.5 | through after 220 / 110 / 5 | — | R |
| Packed snow | stopped by 60 / 70 / 80 / 150 cm | — | — | R (L, M, F) / P (H) |
| Packed earth | stopped by 25 / 30 / 30 / 70 cm | — | — | R / P (H) |
| Books or a full bookcase, 50 cm | 0 / 0.2 / 0.5 / 1 | — | — | R (L) / P |
| Full bath (water) or sand-filled drum | 0 / 0 / 0 / water 1, sand 0 | — | — | R |
| Car | L enters, exits half the time; M, F, H pass both sides | — | — | R |

Multipliers on L rounds: 5.56 and 5.8 × 1.0, 5.45 × 1.1 (P: 20% less energy, steel core); M = L × 0.8 (D). Machine guns firing bursts from a tripod use the rounds as given; a rifleman firing aimed shots needs × 1.5 (P: FM says a medium machine gun is hard to hold on one spot). After a machine-gun breach, 1–2 minutes with a crowbar, entrenching tool or axe clears the web (R).

### Explosive hits on walls

Hole sizes: loophole 0.2 m; crawl hole 0.6 × 0.75 m; breach 0.75 × 1.25 m (R, FM definitions). "Hits" means hits on the same spot.

| Weapon | 120 partition | 240 wall | 370 wall | 490 outer wall | Tag |
|---|---|---|---|---|---|
| Hand grenade | gypsum panel holed; brick only cracked | nothing | nothing | nothing | R (FM fragments) / P |
| VOG-25, VOG-17 | loophole 1 hit in 3 | crater | crater | crater | P (no shaped charge) |
| RPG-7 PG-7VL | pierced; 80 mm hole; harm in a narrow cone 3 m behind | same | same | same | R (pierces 1.7 m brick) / P (hole) |
| — crawl hole from repeated PG-7VL | 2 hits | 3 | 4 | 5 | R (FM: 3–5 rounds through brick) / P |
| RPG-7 OG-7V | crawl hole | loophole | crater | crater | P |
| TBG-7V, RShG-1/2 | breach | crawl hole | crawl hole half the time | crater; 2 hits for a crawl hole | R (WB-7 through 375 mm) / P |
| RPO-A Shmel | breach | breach | crawl hole | crawl hole half the time | R (≈152 mm) / P |
| 30 mm cannon HE (BMP-2, BTR-82A) | loophole 20, breach 40 rounds | 35 / 70 | 50 / 100 | 65 / 130 | D (FM 25 mm on 5 in brick, scaled by thickness) / P (× 0.6 for 30 mm) |
| 82 mm mortar, direct hit | breach | crawl hole half the time | crater | crater; roof: into the top flat 1 time in 3 | R (≈0.9 kg TNT, light roofs) / P |
| 120 mm mortar, direct hit | breach | breach | crawl hole | crawl hole half the time; roof: always into the top flat | R (≈4.5 kg TNT, deep into the building) / P |
| 125 mm tank HE-FRAG | breach | breach | breach | crawl hole; breach on a second hit | R (tank round breaches all but the thickest masonry) / P |
| 152 mm HE, direct hit | breach 1.5 m | breach 1.5 m | breach 1.2 m | breach 1.2 m half the time, else crawl hole | D (FM: 5 rounds for 1.5 m through 1 m, about 0.35 m³ a round) |
| Demolition charge carried by assault troops | small (about 1 kg): crawl hole | crawl hole | — | — | R (FM ch. 8, effect only) / P |
| — large (about 4.5 kg) | breach | breach | breach | breach | R (FM: man-sized hole in an average masonry wall) |
| FAB-500 on the block | stairwell section collapses 1 time in 2 if it hits that section | | | | P (R: Borodianka, Izium) |
| FAB-1500, cruise missile | section collapses 9 times in 10 | | | | P (R: Dnipro, Uman) |

Tank and RPG hits fill the street with dust that hides the spot for 2–3 minutes (R).

### Blast radii

Incident overpressure thresholds for munitions under 10 kg are the long-wave figures × 1.66 (D, TPU). Radii are for a bare charge in free air; × 0.8 for a cased shell bursting on the ground (D).

| Effect (threshold) | Grenade | VOG | OG-7V | 82 mm | 120 mm | 125/152 mm, Shmel | FAB-500 | FAB-1500 | Tag |
|---|---|---|---|---|---|---|---|---|---|
| A few panes break (3 kPa) | 14 m | 11 m | 19 m | 21 m | 33 m | 50 m | 180 m | 250 m | D (5% at 1.7 kPa, R) |
| Windows out, doors blown in, partitions cracked (12 kPa) | 4 m | 3.5 m | 6 m | 6.5 m | 10 m | 15 m | 55 m | 75 m | D (6.9 kPa × 1.66) |
| Gypsum partitions and ceilings down (20 kPa) | 3 m | 2.5 m | 4 m | 4.5 m | 7 m | 11 m | 40 m | 55 m | D (12 kPa × 1.66) |
| 120 mm brick partition fails, eardrums at risk (33 kPa) | 2.2 m | 1.9 m | 3 m | 3.5 m | 5.5 m | 8 m | 30 m | 41 m | D (20 kPa × 1.66; eardrum 34 kPa R) |
| Lung injury (83 kPa) | 1.4 m | 1.2 m | 1.9 m | 2.2 m | 3.5 m | 5 m | 19 m | 26 m | R (threshold) / D |

Fragments do most of the harm beyond these radii; use the wound rules already in the game. The large bombs use the thresholds without the 1.66 factor (their wave is long), which raises their radii by about half: FAB-500 windows out at 84 m, a few panes at 310 m; FAB-1500 at 117 and 440 m (D).

### Explosion inside a room

| Number | Value | Tag |
|---|---|---|
| Pressure in a closed room | ΔP (kPa) = 0.4 × W (kg TNT) × 4,184 ÷ V (m³); ÷ 2 if a window or door is open | R (formula) / P (venting) |
| Typical results in a 12 m² room | grenade 6 kPa plus reflections, so treat as 12 kPa for people in the room; 82 mm 21 kPa; 120 mm 83 kPa; Shmel 290 kPa | D / P (reflection) |
| Windows and the door of that room | always blown out for any charge of 0.4 kg or more | D (21 kPa > 12 kPa) |
| Blast harm to people in the room | × 2 against the same charge in the open | R (Israeli bombings: primary blast 78% against 34%) / P |
| Shell bursting outside the wall | the wall shields everyone behind a 240 mm or thicker wall unless it is holed; people at a window take glass as in `home.md` | R (FM: fragments do not pierce brick) / P |

### Breaking through by hand

One person; a second person on the same hole cuts the time by a third (P). Noise as in `home.md` §10 (lump hammer on a partition 69 dB at 10 m).

| Number | Value | Tag |
|---|---|---|
| Crawl hole through a gypsum or lath partition | 2 min with an axe or hammer; 5 min with a knife and boots | R (US tests: under 2 min) / P |
| Crawl hole through a 120 mm brick partition | 20 min with sledgehammer and chisel; 10 min with a pick-axe after the first brick is out | D (11–17 min dismantling, 57 min neat) / P |
| Crawl hole through a 240 mm wall | 45 min | D (17–28 min dismantling, 1.9 h neat) / P |
| Crawl hole through a 370 mm wall | 70 min | D (× 370/240) / P |
| Crawl hole through the 490 mm outer wall | 100 min | D (× 490/240) / P |
| Loophole, 200 mm, through a 240 mm wall | 30 min | D (250 mm socket 1 man-hour, neat) / P |
| Hole through a hollow-core slab | not by hand: the planks' steel stops it (a power grinder is needed) | P |
| Without a hammer (crowbar or axe only) | × 1.5 | P |

### Doors, furniture and floors

| Number | Value | Tag |
|---|---|---|
| Interior door off its hinges | 5 min with a screwdriver or a crowbar | R (under 20 min) / P |
| Door chopped into stove wood | 15 min with an axe; 30 min with a saw | P |
| Boards from a hollow-core door / a solid door | 2 / 2 | D |
| Boards from a wardrobe | 8; 25 min with a hammer or crowbar, 40 min with only a screwdriver (flat-pack fittings) | D / P |
| Boards from a table | 1, plus 2.5 kg of legs as fuel | D |
| Wooden floor | 1 board and 9–14 kg of fuel per m²; 10 min/m² for boards, 20 min/m² for parquet | D / R |
| Stove hours on the 4.5 kW stove | hollow door 7; solid door 11–15; wardrobe 47; table 10; chair 2; 1 m² of floor 4–6 (18 with its joists) | D |
| Security door | not fuel; its two steel skins (22–31 kg) make a stove body or a shield that stops nothing heavier than fragments | D (FM: mild steel 9.5 mm pierced by one round) / P |

### Fire

| Number | Value | Tag |
|---|---|---|
| Ignition by a shell, rocket or tracer on a flat | thermobaric hit 0.5; HE shell bursting inside 0.2; tracer or incendiary into a room 0.05 | P |
| Room to flashover | 6 min (most 2031 furniture is modern); 30 min in a flat with old cotton and wood furniture | R (3–5 and 30–34 min) / P (mix) |
| Interior door holds | 5 min | R |
| Windows of the burning room fail | old single glazing 12 min; double glazing 5 min | R |
| Room burns, then out | 30 min; whole flat 60 min | D |
| Flat above catches | after the windows of the burning flat fail: 1 chance in 2 within the hour if its own windows are intact; 4 in 5 if they are broken or open | R (BRANZ: about 75 kW/m² at the window above) / P |
| Through a brick wall to the neighbour | never; through an open flat door into the stair: yes | P |
| Stairwell | smoke-logged in 8 min with the flat door open; deadly near the open door within 1–3 min; a closed door holds the smoke | R† |
| Fire service | none under occupation; a block burns out over 24–48 h if fire reaches several flats | R (Mariupol; FM) |
| After the fire | flat state "burnt": no windows, no doors, no furniture, walls stand; not livable until windows are boarded | P |

### Damage states of a block

| State | What it looks like | What causes it | Tag |
|---|---|---|---|
| 0 Intact | — | — | — |
| 1 Glass out | windows broken on one face; doors of nearby flats blown in | any blast within the 12 kPa radius above; one glide bomb within about 75 m | D |
| 2 Holed | shell and rocket holes in the façade, cracked walls, plaster down (EMS-98 grade 2–3) | direct hits: each tank, 152 mm or Shmel hit on a flat puts that flat at state 2 | R (UNOSAT moderate) / P |
| 3 Burnt | soot above windows, flats gutted floor by floor | fire after hits, no fire service | R (Mariupol) |
| 4 Severe | roof gone, walls broken, top floor open (EMS-98 grade 4) | 10 or more heavy hits on the block, or a large bomb close by | R (UNOSAT severe) / P (count) |
| 5 Section down | one stairwell section collapsed onto its basement; the rest stands | a 500 kg or larger bomb or a cruise missile on that section | R (Borodianka, Izium, Dnipro, Uman) |
| 6 Destroyed | wall remnants only | several heavy bombs, or demolition after the fighting | R (UNOSAT; Mariupol demolition list) |
| In a collapsed section | 7 in 10 of the people inside, basement included, die; the rest are trapped and cannot be dug out without machinery (a month at Izium) | state 5 | P (R: Izium 44 dead, Borodianka 23 in one shelter; FM: rescue needs heavy equipment) |
| A city after a siege, for scenery | of the blocks in a fought-over district: 10% intact, 35% glass out or holed, 25% severe or burnt, 30% section down or destroyed | weeks of shelling and bombing | P (R shape: Mariupol centre 93% damaged; Izium 37/25/23%) |
