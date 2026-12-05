# Task 35 — A modem front end that attenuates above its AGC onset

**Build-order step:** after 34, at the user's call ("Yes, build them": build the three unsourced items with laws of our own, marked
approximate), before the training data is regenerated. It takes the front-end item out of task 32's "waits on a source".
**Depends on:** Tasks 16, 30, 32
**Produces:** `ModemSpec::agc_onset_dbmv`, component library version 4; a modem's noise figure read from its total input; `docs/physics.md`
§4.5.2 with its oracles; pins moved on purpose.
**Load:** `CLAUDE.md`; `docs/physics.md` §4.1, §4.5; `docs/tasks/32-deferred-physics-review.md` (Front end, the search of 2026-11-21).

## Goal

§4.5 gives a modem one noise figure at every input level. The one lab source shows a modem whose RxMER didn't move between 0 and
+10 dBmV [HRANAC2019 §3]; with a fixed noise figure the sim's RxMER rises with level instead, and §4.5 says so. A real front end has an
AGC that cuts gain as the input rises, which raises the noise referred to its input [HRANAC2019 §3.1]. No source gives the law, so this
task writes one, marked (approx), at the user's call.

## The model

- **What the AGC reads.** A full-band capture front end sees the whole composite, not one channel, so its attenuation is set once per
  modem per sample from the **mean level per 6 MHz across every loaded channel**, `L̄`: the total power over the loaded band divided
  by its number of 6 MHz slots [inferred]. One attenuation for the whole band, so tilt and ripple still shape RxMER.
- **The law.** Above the onset the front end attenuates dB for dB, and an attenuator ahead of a stage adds its loss to the noise
  figure (Friis, the textbook cascade) [inferred: that the AGC acts as a loss ahead of the first stage is ours]:

      A = max(0, L̄ − L_onset)
      NF_eff = NF_cm + A

  so above the onset `CNR_cm(f) = L(f) − L̄ + L_onset − NF_cm − N_floor(6 MHz)` doesn't move with level: the lab's flat RxMER.
- **Onset.** `L_onset = 0 dBmV` (generic): the one tuner brief that names an AGC point states distortion "with 0 dBmV AGC attack point"
  [MC44S803, 2006, preliminary], a single-channel tuner, not a DOCSIS 3.1 part, and the sheet couldn't be opened to tell whether it's
  a property or a test condition. The lab bounds it from above: an onset over 0 dBmV would have RxMER rise from 0 to +10 dBmV.
- **Below the onset** nothing changes: `NF_cm` as before.
- **Every reader of the modem's noise figure** takes `NF_eff`: the per-point sum (§4.5) and the full-band capture's noise floor.
- **Optional.** A modem part that states no onset keeps a fixed noise figure, as before. Every generic modem states 0 dBmV.

`NF_cm` stays at the library's values (8, 10, 12 dB). The old tuner briefs give about 7 dB at full gain [MT2050; MC44S803], but
PHY Table 46's 41 dB at −6 dBmV bounds it at 10.4, and the generic parts sit at that bound; this task doesn't reopen it. (It did: see
Decisions.)

## Oracles

`N_floor(6 MHz)` = −57.42 dBmV (§4.1). As built, with `NF_cm` 7 dB (see Decisions):

- `L̄` of two 6 MHz channels at 0 and +10 dBmV, **7.40 dBmV**; of a 192 MHz OFDM channel at +5 and one 6 MHz SC-QAM at 0, **4.91 dBmV**.
- Onset 0 dBmV: at `L̄` = 0 dBmV, `NF_eff` **7 dB**, `CNR_cm` **50.42 dB**; at `L̄` = +10 dBmV, `NF_eff` **17 dB**, `CNR_cm` at a point at
  +10 dBmV **50.42 dB**: the same, as the lab read.
- At −6 dBmV, below the onset: `CNR_cm` **44.42 dB**, which meets PHY Table 46's 41 dB.
- §4.5's modem at 750 MHz (7.24 dBmV), taking its `L̄` as 7.24 dBmV: `NF_eff` 14.24 dB, `CNR_cm` 50.42 dB, and with §4.5's other terms
  (47, 72.71, 58, 44) MER **41.52 dB**, from 41.88.

## Tests

- The oracles, on `sim::noise::front_end_nf_db`.
- On `one_street`, a modem's RxMER mean moves by under 0.2 dB when its own drop gains 6 dB, where every modem sits above the onset;
  15 dB down, below the onset, the same 6 dB still gains it more than 1 dB. (Stepping the node's output, as first written, also
  moves every amp's own CNR, so the test steps the drop.)
- Determinism, the schema round trip and golden sample for version 4, and a version 3 library migrating.

## Out of scope

An AGC with its own time constant: it settles inside a sample. Distortion in the front end at high input. A noise figure that rises
less than dB for dB, as gain cut inside the LNA would give.

## Acceptance

`cargo fmt`, `cargo clippy -D warnings`, `cargo test --workspace` green. `one_street` keeps a valid level budget.

## Decisions made during the task

### Built (2026-11-21)

`sim::noise::front_end_nf_db` and `mean_level_dbmv`, §4.5.2, the oracles, `agc_onset_dbmv` 0 on every generic modem, component library
version 4.

- **`NF_cm` moved from 10 to 7 dB** (8/10/12 to 5/7/9 by part), the tuner briefs' figure, tagged `generic`. With 10 dB at onset 0, the
  sourced roll-off (`roll_off_falls_gradually_at_the_edge`, 21.5 ± 4 dB from PNM-HFC) dropped 25.9 dB, and a modem with the lab's
  ceiling would read 44.08 dB against the lab's 46.65. Above the onset only `L_onset − NF_cm` matters, so the noise figure, not the
  onset, was what both readings disagreed with. Raising the onset to +10 dBmV also passed the shapes, but only because it switched
  the law off: the fixture's modems have `L̄` of 6 to 16 dBmV, and an onset over 0 contradicts the lab's flat RxMER. At 7 dB the
  roll-off passes, Table 46 holds at 44.42 dB, and the lab-ceiling modem reads 45.23, still short of 46.65 (approx).
- **Two locality bounds of ours were restated.** `a_high_block_of_channels_hurts_its_ofdm_neighbour` held the rest of OFDM within
  0.5 dB, and `suckout_on_a_span` held 1000 MHz within 0.1 dB, of a level change elsewhere. Neither cited a source, and a composite AGC
  moves every subcarrier when the composite moves. Each now checks that what moves far from the feature moves flat, and that the
  feature sits on top.
- **Pins:** low-split `one_street` to `2e4e707c8a17af41`, high-split to `8ee0d6c567336bfc`. Task 36 moves neither, since no pinned
  fault hums. The migration what-if, 48 dB optics on an analog node, now costs 0.88 dB, from 0.95.
- **Two tests' setups moved with the noise figure, not their claims.** `tilt_only_matters_when_excessive` puts its modem 17 dB down,
  from 14, to keep it as short of headroom; `a_modem_too_far_down_stops_reporting` (datagen) needs a 33 dB drop, from 30, for a 15 dB
  fall, and the modem still drops off past 34.
- **The oracles are arithmetic on a stated `L̄`.** The sim's own `L̄` is checked through the level-step test.
