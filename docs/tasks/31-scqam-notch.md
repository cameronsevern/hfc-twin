# Task 31 — An SC-QAM equalizer in a notch

**Build-order step:** after 30, at the user's call ("then do the rest too"), from task 27's out of scope.
**Depends on:** Task 27
**Produces:** an SC-QAM channel's MER read as a linear MMSE equalizer's, across enough of the channel to see a narrow notch;
`docs/physics.md` §4.5 with its oracle; pins moved on purpose.
**Load:** `CLAUDE.md`; `docs/physics.md` §4.5; `docs/tasks/27-scqam-equalizer.md`.

## Goal

Task 27 left "an equalizer's noise enhancement in a deep notch" out. Reading the code on 2026-11-20 shows it was half there already.
An SC-QAM channel's MER is `−10·log10` of the mean of `1/SNR(f)` over its points, with each point's noise taken against the signal
the notch has left there (§4.5). That is a zero-forcing linear equalizer's output SNR: it divides out the channel, so it raises the
noise wherever the channel is low ("noise enhancement" [Cioffi, EE379A L13, ZFE slides]), and its SNR is the harmonic mean of
`SNR(f)` [inferred]. Two things are wrong with it:

1. **Too few points.** A channel is read at 5 points, 1.2 MHz apart, so a notch narrower than about 1 MHz can fall between them and
   never be seen, or land on one and count for a fifth of the channel.
2. **Zero forcing is the worst case.** A real adaptive equalizer converges by least mean squares, toward the MMSE solution, which
   doesn't chase a null to infinity. Its filter differs from zero forcing only by a 1/SNR term in the denominator, which "limits noise
   enhancement"; the two are the same at infinite SNR, and the MMSE-LE can't do worse [Cioffi, EE379A L14 slides 13–14, Sec 3.5.2].
   Per frequency, its unbiased output SNR is

       SNR_MMSE-LE = 1 / mean_f( 1 / (1 + SNR(f)) ) − 1

   with the unbiased SNR the biased one less 1 [Cioffi, EE379A L14 slide 15; L13, Theorem 3.2.1]; the per-frequency mean is our
   reduction of the MMSE error over the band [inferred]. Lectures read 2026-11-20. At 30 dB or more everywhere the two differ by under
   0.01 dB, so only a deep notch tells them apart.

## The model

- **Points.** 25 per channel, 0.24 MHz apart, centred as before, so a 1 MHz notch covers four or more. (Built with 13: see Decisions.)
- **MER.** The MMSE-LE form above, with `SNR(f)` the §4.5 sum at that point, the residual echo (task 27) included at every point
  as before. Level is still the mean power over the points.
- OFDM is unchanged: each subcarrier is its own channel and has no equalizer to share noise across it.

## Deliverables

1. `docs/physics.md` §4.5's SC-QAM paragraph, with the oracle.
2. `sim::noise::sc_mmse_le_mer_db`, and the SC-QAM path built on it with more points.
3. Oracles as tests (`crates/sim/tests/oracles.rs`).
4. Every pin the change moves, moved with a history comment naming this task. `one_street` keeps a valid level budget.

## Oracles

- Flat 40 dB at every point: ZF and MMSE both **40.00 dB**.
- 25 points, 24 at 40 dB and one at 0 dB (a deep, narrow notch): ZF 25/(24·10⁻⁴ + 1) = **13.97 dB**; MMSE-LE
  25/(24/10001 + 1/2) − 1 = **16.88 dB**.
- 25 points, 20 at 40 dB and 5 at −10 dB (a wide notch below the noise): ZF **−3.01 dB**; MMSE-LE **6.53 dB**.
- 25 points, 20 at 40 dB and 5 at 10 dB: ZF **16.97 dB**; MMSE-LE **17.30 dB**.

## Tests

- The oracles.
- A 1 MHz, 40 dB suckout centred in one SC-QAM channel gives that channel uncorrectable codewords on a 3.0 modem, and none on its
  neighbours.
- Determinism, with every other oracle unchanged.

## Out of scope

A decision-feedback equalizer, which would do better still: no source says what a DOCSIS 3.0 modem's demodulator uses. An equalizer
that adapts over time.

## Acceptance

`cargo fmt`, `cargo clippy -D warnings`, `cargo test --workspace` green.

## Decisions made during the task

### Built (2026-11-20)

`sim::noise::sc_mmse_le_mer_db`, §4.5's paragraph, and the oracles and the notch test in `crates/sim/tests/oracles.rs`, as specified.

- **13 points, not 25.** Operate's demo day ran 2.58 s of wall time per world hour at 5 points, 2.89 s at 13 and 3.28 s at 25 (task 28
  had it at 2.57). 13 keeps points 0.46 MHz apart, so a 1 MHz notch still covers two, for 12 % more time instead of 28 %.
- **Pins:** low-split `one_street` to `935c1f4eb5450836`, high-split, with task 30's change, to `093b020aeda784c1`. Models
  trained before this read a 3.0 modem's SC-QAM MER through the old form; they're stale until retraining, as task 27's were.
- **The notch test runs twice:** at 609.0 MHz, on one of the old five points, and at 609.6, between two of them.

- **The test notch is 40 dB, not 30.** On `one_street`'s `modem-1`, at 10 dBmV, a 30 dB, 1 MHz notch leaves the channel enough
  margin that it decodes with no errors at all; at 40 dB it loses 1.7 % of codewords and its neighbours none. The physics didn't
  change to pass: the spec's number was a guess at where errors start.
