# The science of plant care

What the evidence says about the care umbel schedules, and what it means for the care
model: check-ins ([#11](https://github.com/kafkade/umbel/issues/11)), the learned rhythm
([#12](https://github.com/kafkade/umbel/issues/12)), seasons
([#13](https://github.com/kafkade/umbel/issues/13)), the care library
([#15](https://github.com/kafkade/umbel/issues/15)) and reminders
([#16](https://github.com/kafkade/umbel/issues/16)). Companion to
[care-data-sources.md](care-data-sources.md) ([#7](https://github.com/kafkade/umbel/issues/7)).

Status: research, 2026-12-29. Sources accessed 2026-12-29; every DOI below resolved to the
cited paper, and the numbers quoted from extension pages were checked against the pages.
Summaries are in our own words.

## How strong is the evidence

Most house-plant care advice is **expert consensus** from university extension services,
not controlled trials in homes. Each finding is marked:

- **Strong:** established physiology, or controlled studies.
- **Moderate:** a single study, or consistent expert guidance with a known mechanism.
- **Consensus:** extension guidance without a cited study.
- **Weak:** little or conflicting evidence.
- **Myth:** the evidence goes against it.
- **Heuristic:** a number umbel chooses because no evidence gives one. Not a finding.

## What this means for umbel

1. **Schedule checks, not watering.** A reminder means "check this plant", and the
   check-in decides whether to water. Every extension source checked advises against
   watering by calendar.
2. **Learn from what the person observed, not from when they tapped Done.** "Still damp"
   and "dry enough", with their dates, are the signal, and a noisy one. Lateness, snoozes
   and skips describe the person's week, not the plant's thirst.
3. **Symptoms bring the next check forward; they don't call for water.** Droopy with damp
   soil is a warning: wet roots short of air wilt the same as dry ones.
4. **Seasons are a weak prior.** Use the hemisphere and date only to nudge the first
   guess; observations and grow lights override them. Most house plants slow down in
   winter; few have a true rest.
5. **Drop misting as a general task.** It doesn't raise humidity for more than minutes.
   Keep it only as watering for air plants.
6. **Repotting is a root check, not a yearly chore.**
7. **Starting intervals are heuristics.** This review found no study giving
   species-specific watering intervals for homes; umbel's defaults must say they are a
   starting guess.

Points 1 to 3 sharpen the wording of #11 and #12, which speak of moving "the next date":
here, the date of the next *check*. That is for the maintainer to confirm when spec 001
is written.

## Watering

### Check the medium, not the calendar

Water use depends on light, temperature, air humidity, pot size and material, the mix and
the plant's size, so a fixed calendar is wrong most of the time. The University of
Maryland Extension advises against watering on a schedule: feel the mix about **5 cm
(two inches) deep**, and lift the pot to learn its wet and dry weight. Succulents and
cacti need to dry much further; some plants, such as peace lilies, should stay evenly
moist. **Consensus.**
([Maryland Extension, 2023](https://extension.umd.edu/resource/watering-indoor-plants);
[Oklahoma State Extension, 2017](https://extension.okstate.edu/fact-sheets/houseplant-care))

**For umbel:** the check-in asks about the medium: *dry enough for this plant*, *still
damp*, or *not sure*. The library stores how dry each plant should get (top few
centimetres, half the pot, completely), not a number of days. Pot weight is an optional
hint.

### When to check again

This review found no study giving tested intervals for checking house plants. These
starting points are **heuristics**, days until the next *check*, never until the next watering:

| Plant group | First check after watering | After "still damp" |
| --- | --- | --- |
| Likes to stay moist (prayer plants, ferns), or a small pot | 1–3 days | 1–2 days |
| Most foliage plants (pothos, philodendron) | 3–5 days | 2–3 days |
| Drought-tolerant (ZZ, snake plant, succulents) | 5–7 days | 3–7 days |
| Unknown plant or unknown last watering | Check now | — |

They're shaped by NC State Extension's plant profiles: evenly moist for *Maranta*, dry
between waterings for pothos, fully dry for ZZ, which it suggests watering about twice a
month in summer and monthly in winter. Oklahoma State gives 2–3 days for some small pots
and 7–14 for some large ones as examples, not rules.
([NC State: *Maranta*](https://plants.ces.ncsu.edu/plants/maranta-leuconeura/),
[pothos](https://plants.ces.ncsu.edu/plants/epipremnum-aureum/),
[ZZ](https://plants.ces.ncsu.edu/plants/zamioculcas-zamiifolia/),
[snake plant](https://plants.ces.ncsu.edu/plants/dracaena-trifasciata/);
[Oklahoma State, 2017](https://extension.okstate.edu/fact-sheets/houseplant-care))

### What the learned rhythm can learn from

Within one drying cycle (no watering in between), a "still damp" check suggests the plant
didn't need water yet, and a later "dry enough" suggests it did by then, so the moment
falls roughly between the two. These are a person's judgements by touch, so they're
noisy bounds, not measurements. A watering logged without a check shows only that it
happened. This is an inference from the moisture-based guidance above, not a tested
algorithm. **Heuristic.**

**For umbel (#12):** store each observation (time, state, how sure) separately from the
watering. Learn the interval from damp-to-dry pairs within a cycle, slowly, and keep it
within the library entry's limits; give "not sure" little weight; never change a pinned
schedule. Never lengthen a plant's rhythm because a reminder was ignored. A long gap
followed by "bone dry" says the interval was too long, not that the plant likes it.

### Start over after a change

Moving a plant, changing its light, or repotting it changes how fast it dries: terracotta
dries faster than plastic, and a fresh or larger mix holds water differently.
**Consensus.**
([Penn State Extension, 2026](https://extension.psu.edu/repotting-houseplants);
[Oklahoma State, 2017](https://extension.okstate.edu/fact-sheets/houseplant-care))

**For umbel:** after a move, repot or new grow light, keep the history but trust the old
rhythm less and check sooner until new observations settle it. Don't assume the new
interval is longer or shorter. **Heuristic** for the reset itself.

### Overwatering

Roots need air. A mix that stays saturated holds little oxygen; starved roots die back
and can rot, and damaged roots take up water poorly, so an overwatered plant wilts like a
dry one. The harm comes from *staying* wet, not from one thorough watering of a pot that
drains. **Strong** for the mechanism; diagnosing it from the leaves alone is **weak**.
([Minnesota Extension, reviewed 2026](https://extension.umn.edu/garden-and-home/yard-and-garden/gardening-in-minnesota/watering-houseplants))

**For umbel:** when a check-in says *droopy* and *damp*, don't suggest water. Suggest
emptying the saucer or outer pot, checking drainage and, if it persists, looking at the
roots.

### How to water

- **Water thoroughly and let it drain;** empty the saucer. A plastic nursery pot inside a
  decorative one is fine if no water stands in it. **Consensus.**
- **Bottom watering works,** but lift the pot out once it has soaked up water, and water
  from the top now and then to wash out salts. Minnesota suggests flushing the mix with
  low-mineral water every 4–6 months. **Consensus.**
- **A layer of gravel or shards at the bottom doesn't improve drainage.** Washington
  State University's extension horticulturist calls it a myth that persists against the
  research: water doesn't drain from a fine mix into a coarser layer below until the mix
  is saturated, so the wet zone moves up. Minnesota adds that stones take root space.
  **Myth.**
- **Tap water** is fine for most plants; drinking-water chlorine is below harmful levels.
  Minnesota notes that fluoride can affect some plants, such as orchids and peace lilies,
  and NC State notes it for *Dracaena fragrans* and prayer plants, but brown tips have
  many causes. Standing water lets chlorine escape, not fluoride or chloramine.
  Softened water (sodium) is best avoided. **Consensus**; tap-water sensitivity in
  *Calathea* specifically is **weak**.

([Maryland Extension, 2023](https://extension.umd.edu/resource/watering-indoor-plants);
[Minnesota Extension, reviewed 2026](https://extension.umn.edu/garden-and-home/yard-and-garden/gardening-in-minnesota/watering-houseplants);
[Chalker-Scott, Washington State University](https://s3.wp.wsu.edu/uploads/sites/403/2015/03/container-drainage.pdf);
[NC State: *Dracaena fragrans*](https://plants.ces.ncsu.edu/plants/dracaena-fragrans/))

### Moisture meters and sensors

A 2026 laboratory test of two low-cost capacitive soil sensors found their readings
shifted with the medium's texture and salt content, and that calibrating them in air and
water wasn't enough to read absolute moisture: each medium needs its own calibration. It
was a lab test, not potted house plants. **Moderate.**
([Thelaidjia et al., *Water*, 2026](https://doi.org/10.3390/w18121431))

**For umbel:** treat meter and sensor readings (#54) as trends for one plant, not as
universal thresholds.

## Signs a check-in can and can't read

Wilting, yellow leaves and brown tips each have several causes: wilting comes from both
dry soil and rotting roots; yellowing from too much water, a move, cold or old age; brown
tips from salts, dryness, low humidity or fluoride. **Consensus.**
([Minnesota Extension](https://extension.umn.edu/garden-and-home/yard-and-garden/gardening-in-minnesota/watering-houseplants);
[Oklahoma State](https://extension.okstate.edu/fact-sheets/houseplant-care))

**For umbel (#11):** a symptom brings the next check forward; it doesn't call for water
on its own. Combine it with the soil state and recent changes ("droopy and bone dry":
water; "droopy and damp": investigate). Don't encourage letting a plant wilt as a signal,
even a peace lily.

## Light

Light sets how fast a plant grows and drinks. Iowa State Extension groups indoor plants by
**daily light integral** (DLI, the day's total useful light):

| Group | DLI (mol/m²/day) | Examples | Same light from a lamp on 14 h a day (µmol/m²/s, calculated) |
| --- | --- | --- | --- |
| Low | 3–6 | Foliage plants | about 60–120 |
| Medium | 6–10 | Foliage and flowering plants | about 120–200 |
| High | 12–16 | Flowering plants, succulents | about 240–320 |

The lamp column is our arithmetic (DLI = intensity × hours × 0.0036). Iowa State advises
12–14 hours of light a day under lamps, within 10–16. **Consensus** for the groups;
species-specific targets need more research, and tolerating low light isn't the same as
growing well in it.
([Iowa State Extension, updated 2026](https://yardandgarden.extension.iastate.edu/how-to/growing-indoor-plants-under-supplemental-lights/important-considerations-providing-supplemental-light-indoor-plants);
[Virginia Tech, DLI](https://pubs.ext.vt.edu/SPES/spes-720/spes-720.html))

Light falls off quickly away from a window: a Cornell example measures about 1,000
foot-candles beside a sunny south window in a New York winter and about 100 three metres
back. Curtains, buildings, latitude and weather matter as much as the direction the
window faces. **Consensus.**
([Cornell Cooperative Extension, 2026](https://allegany.cce.cornell.edu/gardening/winter-houseplant-care);
[UF/IFAS](https://gardeningsolutions.ifas.ufl.edu/plants/houseplants/light-for-houseplants/))

**For umbel:** the library stores a light group per plant; a place can record window
direction, distance and a grow light. In the southern hemisphere, north-facing windows
are the sunny ones. A plant in more light dries faster: check sooner.

## Seasons and rest

In winter most house plants grow more slowly because days are shorter and darker, but
heating dries the air, so water use doesn't always fall. Vermont Extension calls this a
resting period in which growth slows considerably; some plants, such as alocasias and
caladiums, may even lose their leaves and come back in spring. A real rest is
species-specific; most tropical foliage plants just slow down. Some plants respond to the
season in other ways: holiday cacti (*Schlumbergera*) set buds from cool nights (13–16 °C)
with the natural autumn day length; in a room kept warmer, Wisconsin Extension suggests
limiting them to about 10 hours of light a day for some four weeks instead. Strong grow lights and a steady room temperature
can remove most of the winter effect. **Consensus.**
([University of Vermont Extension, 2025](https://www.uvm.edu/extension/news/houseplant-care-during-winter-months);
[Minnesota Extension](https://extension.umn.edu/garden-and-home/yard-and-garden/gardening-in-minnesota/watering-houseplants);
[Wisconsin Extension](https://hort.extension.wisc.edu/articles/holiday-cactus/))

**For umbel (#13):** the season nudges the first guess and fertilising; it doesn't
replace observations. Mark *rest* only for plants whose library entry has one. Let a grow
light turn the seasonal effect off for that plant. Don't stack a seasonal factor on top
of a rhythm already learned across seasons.

## Humidity and misting

Misting raises humidity only until the droplets evaporate, often within minutes; Penn
State found no study showing a lasting effect. Pebble trays are disputed (Iowa State
suggests them; Penn State finds their effect negligible). A humidifier works. Some plants
(prayer plants, some ferns) suffer in dry air; ZZ and succulents don't. Keep indoor
humidity below 60%, ideally 30–50%, to avoid mould, the US EPA advises: a building-health
limit, not a plant optimum. **Consensus**, with Penn State noting the missing study.
([Penn State Extension, 2024](https://extension.psu.edu/humidity-and-houseplants);
[Iowa State Extension](https://yardandgarden.extension.iastate.edu/faq/how-can-i-raise-relative-humidity-indoors-my-houseplants);
[US EPA](https://www.epa.gov/mold/mold-course-chapter-2))

Air plants (*Tillandsia*) are the exception: misting, rinsing or soaking is how they're
watered, then they must dry.
([Penn State Extension](https://extension.psu.edu/tillandsias-as-houseplants))

**For umbel:** no general "mist" task. A humidity note for sensitive plants; a watering
method for air plants.

## Fertilising

Feed only while the plant is growing. Minnesota Extension suggests an all-purpose
fertiliser at half the label strength every second or third watering; NC State suggests
a quarter strength for peace lilies. Fertiliser is salts: too much burns roots and leaf
tips. Slow-release fertiliser replaces liquid feeding, it doesn't add to it.
**Consensus.**
([Minnesota Extension, reviewed 2026](https://extension.umn.edu/garden-and-home/yard-and-garden/gardening-in-minnesota/watering-houseplants);
[NC State: *Spathiphyllum*](https://plants.ces.ncsu.edu/plants/spathiphyllum/);
[Oklahoma State](https://extension.okstate.edu/fact-sheets/houseplant-care))

**For umbel:** fertilising pauses while a plant rests or isn't growing, rather than by a
fixed winter month. Ask whether the person uses slow-release feed, and skip liquid
reminders if so. Defer to the product label for dose.

## Repotting

Check the roots when the mix dries unusually fast, roots come out of the drainage holes,
or growth stalls; repot when roots circle densely and little mix is left. Go up only
2.5–5 cm in diameter: a much larger pot stays wet longer. Oklahoma State suggests looking
at the roots every 6–12 months. Bark-grown *Phalaenopsis* usually need new bark every two
years or so, as it breaks down. **Consensus.**
([Penn State Extension, 2026](https://extension.psu.edu/repotting-houseplants);
[Oklahoma State](https://extension.okstate.edu/fact-sheets/houseplant-care);
[NC State: *Phalaenopsis*](https://plants.ces.ncsu.edu/plants/phalaenopsis/))

**For umbel:** a "check the roots" task every 6–12 months, not "repot". After a repot,
start the rhythm over (above).

## Pests

Inspect new plants and the undersides of leaves; isolate an infested plant. Constantly
wet mix favours fungus gnats; warm dry air favours spider mites. Sticky cards catch adult
gnats but not the larvae; a labelled *Bacillus thuringiensis israelensis* product treats
the larvae. Mealybugs and scale can be removed by hand; insecticidal soap or horticultural
oil, used as labelled and repeated, for larger outbreaks. **Consensus**, from peer-reviewed
extension guidance.
([Colorado State Extension, 2025](https://extension.colostate.edu/resource/managing-houseplant-pests/);
[Minnesota Extension](https://extension.umn.edu/garden-and-home/yard-and-garden/yard-and-garden-insects/insects-on-indoor-plants))

**For umbel:** a quick look for pests folded into the check-in, not a separate task.
Gnats are a hint that the plant stays too wet.

## Toxicity

From the veterinary reviews:

- **Aroids** (*Monstera*, *Epipremnum*, *Philodendron*, *Dieffenbachia*, *Spathiphyllum*):
  needle-like calcium oxalate crystals irritate the mouth, causing drooling, vomiting and
  trouble swallowing; rarely, swelling affects breathing. An irritant, not a systemic
  poison. **Strong.**
- **True lilies** (*Lilium*) and **daylilies** (*Hemerocallis*): in cats, even a little
  (pollen, vase water) can cause acute kidney failure and death. Any exposure needs a vet
  at once. Peace lilies and calla lilies aren't true lilies. **Strong.**
- **Sago palm** (*Cycas revoluta*): liver failure and death in cats and dogs, the seeds
  especially. **Strong.**
- **Aloe** (ASPCA: vomiting, lethargy and diarrhoea in cats and dogs), **Euphorbia**
  (irritating milky sap; effects vary by species) and **snake plant** (*Dracaena
  trifasciata*; ASPCA lists saponins causing nausea, vomiting and diarrhoea): each needs
  its own entry, not a shared label. **Moderate.**
- **ZZ** (*Zamioculcas zamiifolia*): NC State's profile rates it medium poison severity,
  with calcium oxalate in the leaves causing diarrhoea and vomiting if eaten in quantity,
  and flags it as a problem for cats. A hazard note from one extension source, not a
  validated severity. **Moderate.**

([Siroka and Svobodova, *Toxins*, 2023](https://doi.org/10.3390/toxins15050346);
[Bertero et al., *Frontiers in Veterinary Science*, 2020](https://doi.org/10.3389/fvets.2020.00487);
[FDA, lilies and cats](https://www.fda.gov/animal-veterinary/animal-health-literacy/lovely-lilies-and-curious-cats-dangerous-combination);
[Poison Control](https://www.poison.org/articles/dieffenbachia-and-philodendron-202);
[ASPCA](https://www.aspca.org/pet-care/animal-poison-control/toxic-and-non-toxic-plants);
[NC State: ZZ](https://plants.ces.ncsu.edu/plants/zamioculcas-zamiifolia/))

The Merck Veterinary Manual is still to be cross-checked; its pages didn't load for this
review.

**For umbel:** a hazard note per plant and per animal or person, in the sources' terms:
the part, the effects they describe, and where they say it's serious (for cats and lilies,
the FDA's advice to contact a vet at once), with sources and a review date. umbel doesn't
assign its own urgency, and "irritant" never implies it's safe to wait: every note sends a
suspected exposure to a vet or poison service, and says it isn't medical advice.
**Unknown never shows as safe.**

## Reminders and wellbeing

- **Reminders:** a 2016 meta-analysis found that text-message reminders improved
  medication adherence in chronic disease. It's indirect evidence: taking medicine isn't
  plant care, and it doesn't validate any cadence. umbel's one-a-day limit is a product
  choice, not a horticultural finding. **Weak** for plants.
  ([Thakkar et al., *JAMA Internal Medicine*, 2016](https://doi.org/10.1001/jamainternmed.2015.7667))
- **"Overwatering is the number-one killer":** no representative study ranks causes of
  house-plant death. Extension services call improper watering common; one plant app's
  2026 figures (36% of in-app photo diagnoses) are self-selected. Say "watering problems
  are common", not "number one". **Unverified.**
- **Wellbeing:** reviews find associations between indoor plants and some self-reported
  wellbeing, and call for better studies. Say plants "may make a space more pleasant", no
  health claims. **Weak to moderate.**
  ([Han, *Frontiers in Psychology*, 2024](https://doi.org/10.3389/fpsyg.2024.1483441))

## Gaps

- No controlled study in homes validates any check interval, learning rule, reset rule or
  reminder cadence. The first real test is the maintainer's own use in the alpha.
- Species-specific indoor light targets need primary sources beyond the broad groups.
- Species-level toxicity for common plants beyond those above, and the Merck Veterinary
  Manual cross-check.
- Evidence on pebble trays, retail analogue moisture meters, and *Calathea* tap-water
  sensitivity is thin.

## Appendix: myths

| Claim | Evidence |
| --- | --- |
| House plants clean the air in a home | **Myth.** Sealed-chamber results (NASA, 1989) don't scale to ventilated rooms: a review of 12 chamber studies found it would take 10 to 1,000 plants per square metre of floor to match the air exchange a typical building already has ([Cummings and Waring, 2019](https://doi.org/10.1038/s41370-019-0175-9)) |
| Ice cubes harm orchids | **Not supported** in one setting: three ice cubes a week didn't shorten display life of four *Phalaenopsis* cultivars in bark, compared with the same volume of room-temperature water ([South et al., *HortScience*, 2017](https://doi.org/10.21273/hortsci12212-17)). Not a general rule |
| Coffee grounds and eggshells feed plants | **Weak.** Spent grounds added directly to soil greatly reduced growth in a 2016 trial ([Hardgrove and Livesley, 2016](https://doi.org/10.1016/j.ufug.2016.02.015)); not a dependable acidifier, and eggshells release calcium slowly ([Penn State Extension](https://extension.psu.edu/coffee-grounds-and-eggshells-garden-myths-vs-facts)) |
| Gravel at the bottom improves drainage | **Myth** ([Chalker-Scott, WSU](https://s3.wp.wsu.edu/uploads/sites/403/2015/03/container-drainage.pdf); see [How to water](#how-to-water)) |
| Misting raises humidity | **Myth** beyond a few minutes (see [Humidity and misting](#humidity-and-misting)) |
| Cinnamon cures root rot; talking helps plants | **Unverified;** no reliable evidence found |
| Plants must be rotated | **Optional:** turning helps a plant that leans toward one window grow evenly ([Cornell](https://allegany.cce.cornell.edu/gardening/winter-houseplant-care)) |

## Appendix: the garden (1.4)

Kept brief; the garden is milestone 1.4.

- **Watering by weather:** agricultural irrigation estimates water use from weather
  (reference evapotranspiration, FAO-56 Penman–Monteith) times a crop coefficient that
  changes with growth stage. It's an estimate for fields, not pots or mixed beds.
  **Strong** for the method, **weak** for a home garden without calibration.
  ([FAO-56](https://www.fao.org/4/x0490e/x0490e06.htm);
  [crop coefficients](https://www.fao.org/4/x0490e/x0490e0b.htm);
  2025 revision: [doi:10.4060/cd6621en](https://doi.org/10.4060/cd6621en))
- **Rain:** Minnesota Extension's rule of thumb for vegetables is about 2.5 cm (an inch)
  of water a week, counting rain, while checking the soil 5 cm down. Containers dry
  faster and a shower may not wet them through. A forecast of rain shouldn't cancel
  needed watering. **Consensus.**
  ([Minnesota Extension](https://extension.umn.edu/garden-and-home/yard-and-garden/gardening-in-minnesota/watering-the-vegetable-garden);
  [RHS](https://www.rhs.org.uk/container-gardening/how-to-water-containers))
- **Frost dates are probabilities:** climate normals give the date of the last spring
  frost with a 10%, 50% or 90% chance of a later one. Frost can form above freezing air
  temperatures on clear nights. Show a range and its probability. **Strong.**
  ([Minnesota Extension](https://blog-nwcrops.extension.umn.edu/2019/04/an-understanding-of-climatological.html);
  [US National Weather Service](https://www.weather.gov/dmx/dssfrost))
- **Hardiness zones aren't sowing dates:** the 2023 USDA map is the average coldest winter
  night (1991–2020), for perennial survival; the RHS ratings H1a–H7 differ.
  ([USDA](https://planthardiness.ars.usda.gov/); [RHS](https://www.rhs.org.uk/advice/rhs-hardiness-rating))
- **Heat:** thresholds depend on the crop and how long the heat lasts; tomatoes drop
  flowers above about 29 °C days and 21 °C nights.
  ([Minnesota Extension](https://extension.umn.edu/garden-and-home/yard-and-garden/gardening-in-minnesota/yard-and-garden-problems/how-excessive-heat-affects-the-vegetable-garden))
- **Weather sources** (for [#49](https://github.com/kafkade/umbel/issues/49)):
  Open-Meteo's data is CC BY 4.0, but its free API is for non-commercial use only and its
  logs may keep coordinates for 90 days ([terms](https://open-meteo.com/en/terms)); MET
  Norway's data is CC BY 4.0 and its terms suggest a proxy to hide users' addresses
  ([terms](https://docs.api.met.no/doc/TermsOfService.html)); Apple's WeatherKit doesn't
  associate a request's location with the person ([Apple](https://developer.apple.com/weatherkit/));
  US National Weather Service data is generally public domain
  ([NWS](https://www.weather.gov/disclaimer)). Any direct request reveals the device's
  IP address and the place asked about.
