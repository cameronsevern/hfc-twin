# Task 37 — Structural return loss along healthy cable

**Build-order step:** after 36, at the user's call ("Yes, build them", then "Build it anyway" once the measurement below said it
changed little), before the training data is regenerated. It takes structural return loss out of task 32's "waits on a source".
**Depends on:** Tasks 21, 32, 33
**Produces:** `CableSpec::structural_return_loss`, component library version 5; healthy reflectors spread along every span and drop
whose part states it; `docs/physics.md` §14.1 with its oracles; pins moved on purpose.
**Load:** `CLAUDE.md`; `docs/physics.md` §1.1, §5.1, §14; `docs/reference/plant-and-powering.md` §1, §2.

## Goal

A real cable reflects a little all along its length, from small variations in its impedance. Its structural return loss (SRL) is
what a long reel returns in total. SCTE 15 sets a minimum for hardline: 30 dB over 5-1002 MHz, 24 dB over 1002-1218 and 20 dB over
1218-3000 [SCTE 15 §15.5 Table 8]. SCTE 74 sets one for drop: 20 dB to 1218 MHz and 15 dB above [SCTE 74 §11]. No source says where
a healthy reel sits above that limit, so this task puts every cable at the limit, the worst a compliant reel may be (approx).

## The measurement that came first (2026-11-21)

Before building, water's distributed steps (§8) were put on all 11 hardline spans of the as-built high-split fixture
(`one_street_as_built/plant_highsplit_rpd.json`, generic library), with no added loss (`k_w` 0), seed 3, one sample at 20 °C. Seven
modems report RxMER.

| Impedance variation | Per step | What it stands for | Largest change in a modem's RxMER mean | Run time |
|---|---|---|---|---|
| 1 % | about 46 dB return loss | about 34 dB summed over a span's 16 steps | 0.006 dB | 0.47 s, from 0.07 |
| 2.67 % (±2 Ω on 75 Ω) | about 37.5 dB | each step at the full tolerance, about 25 dB summed | 0.014 dB | 1.25 s, from 0.07 |

That probe covered no drops, and its slowness came from water's path: water's steps are fault reflectors, so every pair was kept to
the −80 dB fault floor, went through the off-path climb, and made every span live. Healthy cable needs none of that, and the task was
built anyway, on a path of its own.

## The model

- **Density.** A reel's SRL is the sum of reflections all along it, each seen back through the cable's loss to it and back. With a
  uniform reflection power `ρ(f)` per foot, a reel long enough that its far end doesn't matter returns
  `Γ²_srl = ∫ρ·e^(−2αx)dx = ρ/(2α)`, with `α` the cable's attenuation in nepers per foot, `A(f)/(100·8.686)` from §1.1 at 20 °C. So

      ρ(f) = 10^(−SRL(f)/10) · 2α(f)

  [inferred: a uniform, incoherent density is ours; the integral is textbook].
- **Steps.** A span or drop of length `L` carries `N = clamp(round(L / 50 ft), 2, 8)` healthy reflectors, one in each of `N` equal
  stretches at a seeded place inside it, each with power `ρ(f)·L/N` and a seeded sign. Each one's return loss is

      RL_step(f) = SRL(f) − 10·log10(2α(f)·L/N)

  tabulated at 5 MHz, the SRL table's points and every 100 MHz to 1218 MHz, held flat above, and interpolated in dB (§14). The walk's own cable loss between steps does
  the rest, so the span's summed reflection, seen from its top, is `Γ²_srl·(1 − e^(−2αL))` whatever `N` is.
- **The floor.** §5.1's floor is per pair, and splitting a span's reflection `N` ways would drop it under the floor just by being
  split. So a step's pair with another reflector is kept or dropped on the **span's summed** echo, the step's own plus `10·log10(N)`;
  what's dropped is counted at the 100 MHz reference. A step pairs with fittings, taps, actives, modems and faults, as a healthy
  reflector. Pairs of two steps are counted as dropped, not computed (see Decisions).
- **What's left out (approx).** Steps don't leak to other tap ports through isolation (§5.1's off-path echo), don't make a span live
  that nothing reads, and are evaluated as a home's echoes are, exactly every 32 points (§14). Temperature moves the walk's cable loss
  between steps but not `ρ`.
- **Seed.** The structure belongs to the reel: it's drawn from the edge's id and the domain-randomization seed (§8), the same stream
  family as fittings, so a clean and a faulted run of one plant share it. Without randomization the seed is 0.
- **Optional.** A cable part that states no SRL has no steps, as before.

## Oracles

`cable-500-p3` (`a` 0.0598, `b` 0.00046) at 750 MHz: `A` = **1.9827 dB/100 ft**, `2α` = **0.0045653 /ft**. A 300 ft span: `N` = 6, step
**36.42 dB**; summed from its top `30 − 10·log10(1 − e^(−1.3696))` = **31.27 dB**.

`drop-rg6` (`a` 0.2013, `b` 0.000136) at 750 MHz: `A` = **5.615 dB/100 ft**. A 100 ft drop at 20 dB: `N` = 2, step **21.89 dB**; summed
**21.39 dB**. Against a modem's 18 dB at its foot, about **−39.4 dB** summed, before the loss between.

## Tests

- The oracles, on the pure step function.
- The summed reflection of a span's steps, through their loss, matches the closed form within 0.2 dB at the `N` the rule gives and at 8, and a 5000 ft
  reel returns its SRL within 0.1 dB.
- On `one_street` and the as-built fixture: a modem's echo list gains echoes with cable SRL and loses them without it; RxMER moves by
  what's measured and recorded here; the level budget holds.
- Run time of the as-built high-split clean run recorded against the 0.07 s it took before.
- Determinism, the schema round trip and golden sample for version 5, a version 4 library migrating.

## Out of scope

A **periodic** defect, a reel's impedance varying with a fixed pitch from manufacture, which puts a narrow spike in return loss at the
frequency the pitch sets [Keysight E5061B help; Belden "How Wire Fails"; PNM-HFC §7.1.3.2]. No source gives a pitch or an amplitude.
Where a healthy reel sits above its standard's minimum.

## Acceptance

`cargo fmt`, `cargo clippy -D warnings`, `cargo test --workspace` green. `one_street` keeps a valid level budget.

## Decisions made during the task

### Built (2026-11-21)

`sim::cable::structure_steps`, `structure_step_rl_db`, `structure_summed_rl_db`; the walk's healthy steps (`walk::Structure`);
`CableSpec::structural_return_loss` on every cable and drop part; §14.1 with its oracles; component library version 5.

- **Steps are 50 ft, 2 to 8 a run**, not the 25 ft and 2 to 16 first written. On the as-built high-split clean run, 25 ft took 0.21 s
  against 0.08 without structure; 50 ft took 0.11 s against 0.07, with the same readings to within a few hundredths of a dB.
  The floor is judged on the run's sum, so the step count sets how finely the delay spread is drawn, not how much power there is.
- **What it moves.** With and without structure, seed 3, one sample at 20 °C, on both as-built profiles and `one_street`: RxMER means
  move by at most **0.03 dB**; the downstream channel estimate's peak-to-peak ripple by up to **1.0 dB**; SC-QAM pre-eq MTR by up to
  0.9 dB; reported levels by 0.1 to 0.3 dB; the upstream OFDMA pre-eq ripple by up to 0.34 dB. Hardline and drops share it about
  evenly: on the high-split fixture's seven modems, structure on drops alone took the ripple from 0.41-0.98 dB to 0.76-1.36,
  on hardline alone to 0.82-1.57, and on both to 0.94-1.67.
- **Cost.** Each modem now keeps 81 to 172 echoes, from 8 to 21, and §14's floor drops −37.6 to −41.5 dB a modem, from −38.4 to −42.0
  (physics §14), still 10 dB or more under what it keeps. Best of three on the high-split as-built fixture: a clean run 0.062 s to
  0.112 s (1.8×), a run with water along 300 ft of `span-3` 0.185 s to 0.266 s (1.4×). Designing the 600-home test maps went from 10.7 s to 15.8 s (urban, low split) and 8.9 to 13.5 s (suburban, high
  split), alone on this machine, inside the 30 s bar; under the whole suite at once the urban one took 36.5 s once. Regeneration will
  take roughly 1.5 to 1.8 times as long.
- **Two steps don't pair; they're counted.** Skipping their pairs was first written as about −60 to −90 dB, which holds on hardline
  but not on a 20 dB drop, where two steps 50 ft apart echo at about −49 dB. Computing every such pair kept 222 to 399 echoes a modem
  and moved its kept sum by under 0.05 dB, so they're counted as dropped instead (approx). Counting them showed a step's lowest return
  loss, at the band's top, overstated what's dropped, so a pair with a step is counted at the 100 MHz reference.
- **A walk-level oracle** checks `drop-2`'s three steps: six echoes against `modem-2` and `tap-1`'s port, at the hand law to 0.01 dB.
- **The table is tabulated at fixed frequencies**, to 1218 MHz and held flat above, after `a_grid_of_one_equals_a_larger_grid` caught a
  first version tabulated across the run's grid.
- **`section_13_premises`'s drop-amp figure** (−62.573 dB) is checked on the fixture without structure: the amp's CNR reads its input
  with the ripple there, and the drop's structure moves that 0.12 dB at 750 MHz.
- **Pins:** low-split `one_street` to `6f44c0c678121967`, high-split to `7e023a2f00591ea1`.
- **At the limit, knowingly.** Task 32 said putting every cable at its standard's minimum makes healthy cable as bad as the spec allows.
  That's what this does, at the user's call; the measurement above is what it costs. Where a healthy reel really sits is still unsourced.
