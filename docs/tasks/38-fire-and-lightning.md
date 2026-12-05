# Task 38 — Fire and lightning in Operate

**Build-order step:** after 37, at the user's call ("Yes keep going", to "Build fire and lightning next?"). Task 19 left fire, lightning and
surge out because they had no notes; task 32's gap list carried them.
**Depends on:** Tasks 19, 26, 28, 29
**Produces:** a lightning hazard that strikes during storms, and on demand, and fails the actives near it; a fire on demand that burns
the aerial plant inside a circle, with the power company cutting power there; both on the Operate toolbar; a note on surge and fire in
`docs/reference/plant-and-powering.md` §12.5.
**Load:** `CLAUDE.md`; `docs/tasks/26-operations-sim.md` ("What happens to the plant"); `docs/physics.md` §6, §20;
`docs/reference/plant-and-powering.md` §12.

## Goal

A storm in Operate brings wind and rain, and the wind brings down aerial cable and cuts power. It brings no lightning, which is the cause
operators name first for storm damage to actives and supplies. Fire, from a burning house to a wildfire, is the disaster that takes out
aerial plant over an area at once. Both belong in the disaster palette, and lightning belongs in the storm.

## What the sources give

Read on 2026-11-21: Bowers' two-part review of the 1992 CableLabs Outage Reduction Taskforce report on plant protection (Broadband
Library). It says itself that much of the report is dated.

- Surges come from lightning and from the utility switching loads, and last a very short time. The lab modelled one as a lightning surge
  coupled onto the coax and reaching the AC port of a power inserter. Fuses blow on surges ("nuisance fuse blowing"), and the surge
  devices inside an amp can die long before the amp does, with no way to tell.
- The test it recommends for actives is five 6,000 V, 3,000 A impulses (ANSI/IEEE C62.41-1980 Category B2). A direct strike damages
  plant whatever the protection.
- Its reliability target is cascaded equipment failures, blown fuses and cut cables included, at no more than 7 % a year.
- **Nothing read gives** a rate of surge damage per device or per storm, a damage radius, which device fails most, or anything on fire.
  Searches for FCC DIRS wildfire reports found outage counts by provider, not plant burned. Vaisala's annual reports give flash density
  by state (Florida about 110 events per km² a year in 2023), as search summaries; a "lightning event" isn't a ground flash, and those
  reports weren't read.

So every rate here is `Generic`, with no URL, and says so.

## The model

Nothing scripted (invariant 5): both make faults of kinds that already exist, with parameters, and the sim computes what they do. **No
fault kind is added, so the fault schema, the sim and the training data don't change.** The pins in `crates/sim/tests/pinned.rs` hold
that.

### Lightning

- **When.** Only in a storm, at `lightning_strikes_per_sq_mile_storm_hour` (per square mile of the region's box, per hour, at 10 mm/h of
  rain), linear in rain: convective rain and lightning come together (approx). A storm with no rain has none. Drawn a minute at a time
  from the seed and the time alone, as every hazard is.
- **Not multiplied by the demo's intensity.** It's weather, like the power company's rate, and multiplied it swamped the story, as a
  storm's power cuts did (task 26).
- **Where.** Uniform over the box around the region's plant, padded 500 ft, so some strikes miss the plant.
- **What it does.** Each active within reach of the strike point, nearest first, fails with chance
  `lightning_damage_chance · exp(−d / lightning_damage_ft)`, each drawn on its own:
  - an amp: `AmpDrift` `Failed` (its module or fuse, as Bowers' failures);
  - an analog node: `AnalogNodeFailure`, mode `Power`;
  - a plant supply: `PowerSupplySag` by its own output voltage, every hour, so it puts out nothing and everything it feeds drops out
    (§6.3). That's a supply whose output has died, which is what a strike does to one.
  - Passives, cable and modems aren't struck (approx). A modem or a home's equipment killed by a surge is a premises fault with no kind
    yet; it would need one, which would reach the fault schema and the training data, so it's left out and named under gaps.
  Distance, not the path the surge takes along the strand or the coax, sets the chance (approx): no source gives a path's attenuation.
- **On demand:** Lightning on the toolbar, placed: a strike where the map is clicked.
- **Told when it matters.** A storm's strike that fails nothing isn't logged: a six-hour storm over the demo's town strikes about
  25 times, and its misses buried the story. A placed strike is always logged.

### Fire

- **On demand only:** Fire on the toolbar, placed, 400 ft around the click. No base rate: how often a region burns depends on where it
  is, and nothing sourced gives it for cable plant.
- **What burns.** Aerial plant inside the circle; buried plant and pedestals survive (approx).
  - Each aerial coax span that passes within the circle is cut (`SpanCut`) at its point nearest the centre, open or shorted by a draw.
  - Each active on aerial plant inside it fails: amps `Failed`, nodes `Power`, supplies by their output voltage. Each tap on aerial plant
    inside it is a `DamagedDevice`, every port lost. An element is on aerial plant if a span it touches is aerial.
  - Each aerial fiber cable whose route enters the circle is cut (`FiberCut`) at the route point nearest the centre.
- **The power company** de-energizes the circle (`UtilityOutage`, the same radius) for `fire_outage_hours`, drawn as power cuts are.
- **One event, many troubles,** pushed in id order so a pair's two worlds number them alike.

### The crews

A burned span is an aerial repair, a struck active an active repair, as today. A dead supply is found by a truck sent to that supply,
so a supply job now reaches the supply itself as well as its run, and takes `repair_active_min`.

## Rates (`fixtures/ops/rates.json`)

| Key | Value | Unit |
|---|---|---|
| `lightning_strikes_per_sq_mile_storm_hour` | 0.5 | strikes per square mile per storm hour at 10 mm/h of rain |
| `lightning_damage_chance` | 0.5 | chance an active at the strike point fails |
| `lightning_damage_ft` | 250 | feet over which that chance falls by 1/e |
| `fire_outage_hours` | 24 | hours, mean, the power company keeps a burned area off |

All `Generic`, judgement, no URL. A key added to the map isn't a schema change; the rates file stays version 1.

## Tests

- A strike at an amp fails it, and a strike a mile from any plant fails nothing.
- Lightning comes only in a storm with rain, and the same seed gives the same strikes.
- A fire over aerial plant cuts its spans, fails its actives and cuts power over the circle; over buried plant it cuts only power.
- A fire over an aerial fiber cable cuts it.
- The pinned digests are unchanged.

## Out of scope

Surge damage to modems and home equipment (no fault kind), a fire that spreads, house fires at a base rate, wildfire smoke and heat on
the plant, ground potential rise through the utility neutral.

## Acceptance

- Both tools on the toolbar, driven in the browser: a strike near the plant fails what's near it, a fire cuts power and plant.
- fmt, clippy and the full suite are green; the pins don't move.

## Result (2026-11-21)

- fmt, clippy and the full suite are green, and the pins in `crates/sim/tests/pinned.rs` didn't move.
- **Driven in the browser,** on a generated urban grid on the stormy Monday. The in-app browser has no WebGL, so both were placed with
  "Drop it at the map's centre" rather than a click on the map. Lightning there failed 3 actives or supplies. A fire there burned 43
  pieces of aerial plant and 3 fiber cables, and the power company cut power around it for 22.1 hours. A click on the map itself has
  not been seen.
- **The demo day changes,** as it had to: its storm now brings lightning, and tasks 33-37 changed the physics under it (the two weren't
  separated). Tasks 26 and 28 record the new readings beside the old ones.
  Across eight days the twin is ahead on 5, not 7.
