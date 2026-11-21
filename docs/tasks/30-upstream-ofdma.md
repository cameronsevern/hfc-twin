# Task 30 — Upstream OFDMA RxMER at field level, in the training data

**Build-order step:** after 29, at the user's call ("Upstream OFDMA first"), before the training data is regenerated.
**Depends on:** Tasks 03 (§7.3), 16, 17, 22 (§17, §18)
**Produces:** a modem's own transmit MER in the return path, so a healthy upstream reads where the field does; upstream ingress
drawn across the whole return band, with the two in-home sources Comcast names; upstream RxMER as features; `docs/physics.md` §21
with its oracle; pins moved on purpose.
**Load:** `CLAUDE.md`; `docs/physics.md` §7.3, §17, §18; `docs/reference/pnm-upstream.md` §10; `docs/reference/rxmer-impairments.md`
§2; `docs/reference/phy-docsis31.md` §11.

## Goal

The sim draws upstream OFDMA RxMER per subcarrier, `P_rx(f) − N_node(f)` (§7.3), but nothing learns from it, and it's too clean.
A healthy modem on `one_street`'s high-split plant reads a flat **54.1 dB** (measured 2026-11-20), where Comcast's healthy OFDMA
captures read "over 40" and essentially flat [FERREIRA2023 §2, via rxmer-impairments.md §2]. Three things are missing:

1. **The modem's own transmit noise.** A DOCSIS 3.1 modem must transmit OFDMA with at least 44 dB MER at 100 % grant and 50 dB at
   5 %, with optimum pre-equalization [PHY §7.4.12.5.3.2 Tables 14–15] [normative]. That noise leaves the modem with its signal, so
   nothing in the plant can make the CMTS read better than it. The sim has no such term.
2. **Ingress where OFDMA is.** The sampler draws `UpstreamIngress` only in the bottom 35 MHz of the return band, so on high-split
   plant it never lands under an OFDMA channel. Comcast's labelled OFDMA classes are VHF ingress on TV channels 2–6 and an analog
   modulator on 61.1 or 66.1 MHz from an old VCR, console or set-top in the home [FERREIRA2023 §2.1.1, §2.1.2].
3. **No feature reads upstream RxMER.** Rows see the CMTS's per-channel SNR and the OFDMA pre-eq ripple, not the curve.

## The model

### Transmit MER (§21)

Each modem part may state `us_tx_mer_db`, the MER of its OFDMA transmitter. It combines in linear with §17's terms:

    1/lin(MER_us) = 1/lin(P_rx − N_node) + 1/lin(SNR_opt) + 1/lin(SNR_ceiling) + 1/lin(MER_tx)

- **Flat across the channel.** The transmitter's noise goes through pre-eq and the plant with the signal, so whatever the pre-eq
  undoes for the signal it undoes for that noise too, and it arrives at the CMTS at a constant ratio to the signal [inferred]. So
  `MER_tx` is one number per modem, not a curve. That's the opposite of the downstream, where the modem's own noise comes after the
  echo (§4.5, rxmer-impairments.md §3).
- **Full grant.** RxMER is read on probes, which fill every subcarrier of the channel [PHY §9.4.8], so the 100 % grant figure is the
  one that applies [inferred].
- **OFDMA only.** The PHY states no SC-QAM transmit MER in 3.1 mode [PHY §6.2.22, via phy-docsis31.md §11], so SC-QAM channels and
  the CMTS's per-channel `us_snr` stay as they are.
- **What it moves.** Upstream RxMER per subcarrier and its mean, and the OFDMA channel's `p_loss` (§7.4), because these are the same
  ratio. The migration planner reads `us_rxmer_mean_db` (task 10), so its high-split capacity falls with it. That's intended: the old
  number was too high.
- **Without it, as before.** A part that doesn't state it adds nothing, as with every §17 term.

**Library.** Every generic DOCSIS 3.1 modem in `fixtures/library/generic.json` states 44 dB, `spec_confidence: generic`, citing
PHY §7.4.12.5.3.2. It's the spec's floor, not a measured modem. A real one may do better, and with nothing better sourced the floor is
what we can defend.

**Oracles.**

- §7.3's high-split RPD, 54.13 dB, with `MER_tx` 44: −10·log10(10^−5.413 + 10^−4.4) = **43.60 dB**.
- The same with §17's 50 dB receiver ceiling as well: **42.70 dB**.
- Low-split analog, 52.13 dB of coax SNR with 40 dB optics and `MER_tx` 44: **38.36 dB**.

### Ingress across the return band

`UpstreamIngress` is unchanged. Only the sampler's draws change. Each draw picks one of these, with equal odds:

| Family | Where it enters | Centre, MHz | Width, MHz | Source |
|---|---|---|---|---|
| Low-band, as before | A random point (`random_entry`) | low 35 MHz of the return band | 4–20 | task 12 |
| Under any upstream channel | A random point | anywhere under an occupied SC-QAM or OFDMA channel, by width | 4–20 | [inferred] |
| VHF off-air pickup | A home, as §18's ambient pickup does | the centre of one of TV channels 2–6 | 6 | [FERREIRA2023 §2.1.1]; channel edges [47 CFR §73.603, not opened] |
| Analog modulator | A home | 61.1 or 66.1 | 1 (approx) | [FERREIRA2023 §2.1.2] |

TV channels 2–6 occupy 54–60, 60–66, 66–72, 76–82 and 82–88 MHz [47 CFR §73.603, not opened this session]. A family whose band no
upstream channel covers falls back to "Under any upstream channel": VHF on low-split, and on `d31_highsplit_1218_rpd`, the rows'
profile, which carries nothing between 38.8 and 108.5 MHz. A fault in vacant spectrum would label a row with something no channel
shows. Power keeps the old 0–30 dBmV range, and burst odds
stay at 30 %. Neither source gives a depth, so none of this sets one. The depth comes from the power and the home's path loss to the
node (§7.3). The cause class stays `UpstreamIngress`, so labels and the policy table don't change.

### Features

Per modem, from its OFDMA `us_rxmer`, worst channel first:

- `us_mer_mean_db`: the mean.
- `us_mer_p2_db`: the 2nd percentile.
- `us_mer_drift_db`: the mean against the design's own healthy prediction for this modem, as `mer_drift_db` does downstream.

Proposal rows gain `us_mer` (the drift) as one more inside, outside and difference triple, appended after the existing columns. A
model reads the features it names (task 24), so `ml/artifacts` keep loading and say what they said. They're stale, not broken, until
retraining.

## Deliverables

1. `docs/physics.md` §21, with the three oracles, and §7.3 and §17 pointing at it.
2. Component library schema version 3: `ModemSpec::us_tx_mer_db: Option<f64>`, a migration from 1 and 2, a round-trip test, and the
   golden sample updated.
3. The term in `sim::telemetry`'s OFDMA path, for `p_loss` and RxMER.
4. `us_tx_mer_db: 44` on every generic D3.1 modem.
5. The sampler's four families (`features::sampler`), and the three features with their proposal columns.
6. `docs/reference/rxmer-impairments.md` §4 and `pnm-upstream.md`'s implications updated for what's now modelled.
7. Every pin the change moves, moved with a history comment naming this task. `one_street` keeps a valid level budget.

## Tests

- The three oracles (`crates/sim/tests/oracles.rs`).
- A healthy modem on `one_street` high-split reads 43.6 ±0.5 dB, flat within the scatter (`field_shapes.rs`).
- On `d31_highsplit_1218_rpd_full`, whose OFDMA runs 40–135 MHz: VHF pickup at a home on channel 3 dips RxMER in 60–66 MHz and nowhere
  more than 1 MHz outside it, and the modulator on 61.1 MHz dips within ±1 MHz of it. These tests check band and width, not depth.
- The sampler: on the full high-split plan both in-home families appear and enter at a home; on the rows' high-split plan draws
  reach its OFDMA and none lands in its 40–108.5 MHz gap; on low-split, no draw's centre lies outside the return band.
  Deterministic given a seed.
- `ml/artifacts/proposal_gbdt.json` and `ml/artifacts/as_built/gbdt_maps.json` still load and give the same answer on a fixed row.
- Component library round trip, golden sample, and a version 2 library migrating to 3 unchanged apart from the version.
- Determinism, with every other oracle unchanged.

## Out of scope

- **RFoG.** Comcast names a third class, a departed customer's RFoG equipment left connected, wider than VHF [FERREIRA2023 §2.1.3].
  The paper couldn't be read on 2026-11-20 (the publisher's page no longer serves it), so there's no physical mechanism to
  parameterize. Under invariant 5 it waits for a source.
- **An upstream spectrum model.** A CNN on upstream curves, as task 17 is for downstream: these rows make one possible, and the data
  regeneration that follows can include upstream spectra.
- **Grant-dependent transmit MER.** The 5 % grant's 50 dB would matter for a modem that's lightly loaded. Probes don't see it.
- **Retraining.** It follows the regeneration, with the other physics the user asked for first (tasks 31 on).

## Acceptance

`cargo fmt`, `cargo clippy -D warnings`, `cargo test --workspace` green.

## Decisions made during the task

### Built (2026-11-20)

As specified. §21 in `docs/physics.md`; `ModemSpec::us_tx_mer_db` in component schema version 3, with `component_library.v2.json`
frozen and migrating; the term in `sim::telemetry`'s OFDMA path; 44 dB on the three generic D3.1 modems in `generic.json` and
`sourced.json`; the four ingress families in `features::sampler`; `us_mer_mean_db`, `us_mer_p2_db` and `us_mer_drift_db`, with
`us_mer_below`, `us_mer_outside` and `us_mer_delta` appended to the proposal rows.

- **Measured:** a healthy `one_street` high-split modem reads 43.6 dB (was 54.1). The §21 oracles match the sim to 0.05 dB.
- **Not a version 2 field.** `version_2_rf_fields` decides which model a plant is asked (task 24), so listing the new field there
  would have sent every plant with a generic D3.1 modem to the as-built model. It's left out, and so is `sim::support`'s list,
  which guards version 2 fields the sim might not price; this one it prices.
- **Pins:** the high-split `one_street` digest moved, with task 31's change, to `093b020aeda784c1`. Low-split held under this task,
  since it carries no OFDMA.
- **The shipped models load and give their old answers** (the parity tests); they're stale until retraining. Their reported numbers,
  in the README and `docs/model-selection.md`, and Operate's, stand for the physics before this task, as task 27's did.
- **Vacant spectrum.** The first sampler fell back only when a family's band left the return band, so on the rows' profile half the
  draws would have landed in 39–108.5 MHz, where no channel reads them. It now falls back unless an upstream channel covers the band.
- **The in-home families need a plan with OFDMA below 108 MHz.** Only `d31_highsplit_1218_rpd_full` has one, and training reads the
  shipped plans; only task 24's `full` read-out (`datagen ab-hybrid … full`) uses it. So regenerated training rows will hold neither
  family unless the regeneration trains on the full plans too. That's a choice for the regeneration, not made here.
