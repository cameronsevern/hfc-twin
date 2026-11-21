# Task 32 — The rest of the deferred physics, read against the sources

**Build-order step:** after 31, at the user's call ("then do the rest too"), before the training data is regenerated.
**Depends on:** Tasks 16, 19, 22, 27, 30, 31
**Produces:** a decision on each physics item earlier tasks deferred and 30 and 31 didn't cover: built, already true, or waiting on a
source, with the reason. Nothing here changes the sim.
**Load:** `CLAUDE.md`; `docs/physics.md` §4.5, §16, §20; `docs/reference/plant-and-powering.md` §11; `docs/reference/rxmer-impairments.md`
§3; `docs/realism-review.md` S3.

## Goal

Before regenerating, settle every deferred mechanism, so that rows aren't written once and then again for the next fix. Invariant 5
says a mechanism is physical parameters with a source, so each item gets built only if a source gives enough to parameterize it.
A guess tagged `generic` is allowed for a number, not for a whole mechanism.

## The items

| Item | Deferred by | Decision | Why |
|---|---|---|---|
| Upstream OFDMA curves | 17, 19 | **Built**, task 30 | |
| An equalizer's noise enhancement in a notch | 27 | **Built**, task 31 | |
| Standby, and shorts across the hardline | 22 | **Already built**, task 19 | §20.4 and §20.6 |
| Fiber faults read per step | 22 | **Already true where it's used** | See below |
| Modem front end: noise figure rising with input | 16, 22 | **Waits on a source** | See below |
| Hum from an overloaded supply | 16, 22 | **Waits on a source and a field** | See below |
| Structural return loss along a cable | 21, 22 | **Waits on a source** | See below |
| RFoG left connected | 30 | **Waits on a source** | Task 30's out of scope |
| Latency into ranging and the scheduler | 22 | **Out of scope** | MAC timing, not RF physics |

**Fiber faults per step.** `Scenario::link` is one link state for a whole series. Every `link:` site that isn't `None` was read on
2026-11-20:

- Operate rebuilds every node's link at each step with `region_links` before it simulates that one step (`crates/ops/src/world.rs`).
- The twin's tools and state read one sample at the twin's own time (`crates/twin/src/tools.rs`, `state.rs`).
- Damage events split their run at a fiber fault's onset by hand: the first step under the designed link, the rest under the faulted
  one (`crates/datagen/src/events.rs`). A fiber fault there has no repair inside the run.
- `features::sweep::observe_in`, under `datagen as_built` and `ab_sensitivity`, reads two samples 300 s apart under one link, so a fiber
  ramp is held across those 300 s (approx).

So no caller runs a series where the link should change partway through. A future one that does should call `node_link_drawn` per
sample.

**Front end.** The one source is a lab modem whose RxMER didn't move from 0 to +10 dBmV [HRANAC2019 §3]. The sim's fixed 10 dB noise
figure can't reproduce it either way: at 0 dBmV it gives 47.4 dB of `CNR_cm`, which would pull that modem's 46.65 dB down to about 44,
so the lab modem's own noise figure at 0 dBmV must be well under 10 dB, and §4.5 already says a fixed `NF_cm` can't match the lab. A
front-end model needs two things the source doesn't give: the modem's noise figure at low input, and where its attenuation starts.
The lab only bounds the second from below. Its RxMER didn't rise from 0 to +10 dBmV, which an onset anywhere at or under 0 dBmV
explains, but so does a low noise figure with no onset at all. The spec's range tops out at +15 dBmV per 6 MHz [PHY §7.5.11]. Without a
modem datasheet or a second lab point, it waits.

**Hum.** The notes give the limit, 3 % p-p [SCTE 183 §1.10, §4.5; SCTE 40 Table 4], the cause, power-passing parts with a defective or
overloaded supply [SCTE 183 §4.4], and the receiver's response, an AGC and main tap that track moderate hum at no visible cost before
FEC fails abruptly [SCTE 183 §4.5]. None gives the coupling from a supply's load current to hum depth, or where the cliff is, and no
DOCSIS observation reports hum. Building it would mean inventing the mechanism and a new observation version (task 16's deferral)
for a field nothing reads.

**Structural return loss.** SCTE 15 §15.5 gives hardline a limit, 30 dB to 1002 MHz and 24 dB above, not a profile along a reel (task
21). Using the limit as every cable's reflectivity would make healthy cable as bad as the spec allows. The sim already has distributed
reflection along a span, from water's impedance variation (§8). That's the mechanism to reuse once a source gives a healthy cable's
variation.

## The real gap

The sensitivity report ranks tap and active return loss, cable loss and modem implementation MER as the estimates that change the
most answers (`docs/realism-review.md` S3). Those are part values. Sourcing them from datasheets would move the data more than any
item above.

## Deliverables

This file. `docs/realism-review.md`'s smaller points pointing at it.

## Acceptance

Nothing to test: no code changes.
