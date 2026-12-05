# Task 36 — Hum from a failing or overloaded supply

**Build-order step:** after 35, at the user's call ("Yes, build them"), before the training data is regenerated. It takes the hum item out
of task 32's "waits on a source".
**Depends on:** Tasks 16, 32, 35
**Produces:** `hum_pct_pp` on `PowerSupplySag`, fault schema version 6; a hum term in §4.5 at every active a humming supply feeds;
`docs/physics.md` §6.4 with its oracles; the sampler drawing it.
**Load:** `CLAUDE.md`; `docs/physics.md` §4.5, §6, §8; `docs/reference/plant-and-powering.md` §11.

## Goal

Hum is amplitude modulation under 1 kHz from the power system. Its main sources are amps with defective module supplies and overloaded
system supplies [SCTE 183 §4.4]. The limit is 3 % p-p [SCTE 183 §1.10, §4.5; SCTE 40 Table 4]. A receiver's AGC and main tap track
moderate hum, then errors arrive abruptly [SCTE 183 §4.5], and one vendor puts 5 % as typically fine and 7 % as MER under 32 dB with
uncorrectables on some demodulators [VIAVI hum application note]. Nothing gives how a supply's load sets hum depth, so the depth is the
fault's parameter, and the effect on a modem is computed.

## The model

- **The parameter.** `PowerSupplySag` gains `hum_pct_pp`, optional, default 0: the hum, peak-to-peak percent of carrier, that the supply
  leaves on the output of every active it feeds (a node or an amp). It follows the fault's schedule and onset, as `v_delta` does. One
  fault, a supply that sags and hums, since SCTE names an overloaded supply as a cause; the sag can be 0.
- **Not computed from load.** The one load figure read, −60 dBc at 15 A for a line extender [CommScope FM332], taken as `20·log10` of the
  p-p ratio, is 0.1 % p-p (approx). Linear in current, even 30 A would leave 0.2 %, a term of 63 dB, under every other one. So hum from
  current passing through a healthy active isn't built; the hum that matters comes from a supply failing to regulate, which nothing
  sources [inferred].
- **At the receiver.** Untracked AM of `m` p-p moves the amplitude ±`m/2` as a sine, so its RMS error relative to the signal is
  `m/(2√2)`:

      MER_hum = −20·log10(m / (2·√2))

  [inferred: no AGC tracking]. It enters §4.5's sum as a flat term at the active's output, since it's a share of the signal there, like
  `MER_src`. It is checked against the one figure given: 7 % gives 32.1 dB, at VIAVI's "MER under 32 dB" (approx).
- **Through a cascade.** Each humming active adds its own term, so depths add as power, `m² = Σ m_i²` [inferred: supplies on one
  utility are at one line frequency but at no known phase to each other].
- **Downstream only.** VIAVI's and SCTE's figures are downstream; the return path keeps no hum term.
- **FEC** reads the average, as RxMER does. A sine's peak is 3 dB over its average; the burst precedent (§8, `burst`) isn't used, since
  no source says how a demodulator's FEC sees a 60 Hz envelope.

## Oracles

- 3 % p-p: `MER_hum` **39.49 dB**. 5 %: **35.05 dB**. 7 %: **32.13 dB**.
- Two actives at 5 % each: **32.04 dB**.
- §4.5's modem (41.88 dB) under one active at 5 %: **35.05 ⊕ 41.88 = 34.23 dB**.

## Tests

- The oracles, on `sim::noise::mer_hum_db`.
- On `one_street`, 7 % on the supply: every modem it feeds loses RxMER to about 32 dB and below. (A modem fed by no humming active
  can't be shown there: one supply feeds the whole fixture.)
- 0 % moves nothing: on the same fixture every modem reads as with no fault, and the pins, with no hum, don't move.
- Fault schema version 6: round trip, golden sample, a version 5 set migrating, `model_can_read("6")`.
- The sampler draws it on some supply sags, at 1 to 10 % (approx); determinism.
  (Not built as a test of its own: the draw runs in every sampler test, and none asserts on it.)

## Out of scope

Hum computed from load, or from a supply's waveform. A defective module supply in one amp alone. Hum on the return path. A hum reading in
any observation: DOCSIS reports none.

## Acceptance

`cargo fmt`, `cargo clippy -D warnings`, `cargo test --workspace` green.

## Decisions made during the task

### Built (2026-11-21)

`sim::noise::mer_hum_db`, §6.4, `hum_pct_pp` on `PowerSupplySag`, the oracles, the `one_street` test and the sampler draw, as specified.

- **Where it's stored.** The fault puts each fed active's depth in the overlay (`active_hum_pct`), and the walk adds `MER_hum` at that
  active's output, a node's or an amp's, downstream only. Two sags on one supply add as power, as two actives do.
- **Schemas.** Fault schema version 6 and work order version 7, which only follows it, as version 6 followed fault version 5. A version 5
  fault set and a version 6 work order migrate unchanged.
- **Diagnosis** proposes no humming supply: its supply candidates carry no hum, and refining one keeps whatever hum it has. A modem
  losing RxMER flat across the band to a humming supply is left to the trained models, which see it in the regenerated rows.
- **No pin moved**: no pinned fault hums, and absent or 0 % adds nothing.
- **The load figure.** At 0.1 % for 15 A, FM332's figure would put a healthy active's hum 63 dB or more down, so the
  pass-through law isn't built. That leaves the depth with no anchor in load at all: the sampler's 1 to 10 % is ours.
