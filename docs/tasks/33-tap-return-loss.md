# Task 33 — Tap return loss by frequency and port, from the data sheets

**Build-order step:** after 32, at the user's call ("I thought you said there was more physics to build"), before the training data
is regenerated.
**Depends on:** Tasks 21, 22 (§14), 23
**Produces:** `return_loss_by_port` on every generic tap the version 2 rules place, from a tap data sheet; §14's floor figure
remeasured; `docs/reference/design-practice.md` §2 with the sheets' tables.
**Load:** `CLAUDE.md`; `docs/physics.md` §5.1, §14; `docs/reference/design-practice.md` §2; `docs/realism-review.md` S3.

## Goal

The sensitivity report on as-built plant puts tap return loss among the estimates that move the most answers (`docs/realism-review.md`,
status after task 24). §14 already reads a tap's return loss by frequency and by class of port, but no generic tap states a table, so
every tap reflects a flat 18 dB everywhere: a number from memory.

A check of the other estimates the report ranks high, made on 2026-11-21, found nothing else to fill:

- **Amp and node return loss.** Every sheet that states it gives one number, 16 dB, forward and return, with no port split
  [CS-BLE120; CS-MB120; CISCO-HGBT; CS-NC2000; CS-NC4000S4 (> 16)]. The generic actives already state 16.
- **Noise figure, CIN and source MER tables.** The amps, node, RPD and CMTS the rules place already state them (§17). No sheet
  read gives a Remote PHY or node source MER; NC2000's and NC4000S4's MER is the whole optical link's.
- **Cable loss.** The coax guide [CS-COAX-QRG] and the P3 product pages print no attenuation as text. The cables stay on SCTE 15's
  maxima and their earlier fits.

## The model

Unchanged: §14. Only the parts change.

**The tables** [CS-FFTQ, 1514660 Rev B, 2-2023], a 1.2 GHz tap matching the generic taps' band, stated as "Specification" with no
typical:

| Port | 5-9 MHz | 10-749 MHz | 750-1000 MHz | 1001-1218 MHz |
|---|---|---|---|---|
| Tap ports, every port count | 16 | 17 | 17 | 16 |
| Input and through, 2-way | 16 | 17 | 16 | 16 |
| Input and through, 4- and 8-way | 16 | 16 | 16 | 16 |

Each band is written as points at its edges, so §2.1's linear interpolation ramps across the 1 MHz between bands.

**Why a sheet's limit is used as the value here, when task 32 wouldn't do that for structural return loss.** Four sheets agree within
2 dB in the band the sim uses: TEL-4RTP's minimum is 16-18 dB, ANX-MHT's 15-17 dB above 12 MHz and OTTZ's 16 dB [design-practice.md §2].
SCTE 183 also puts new taps at 15-18 dB [SCTE 183 §9.1, plant-and-powering.md §4]. For structural return loss, nothing says how far a
healthy reel sits above SCTE 15's limit. So this is (approx): a real tap may do a dB or two better.

**Which parts.** Every `Generic` tap with a `plugin_family`: the faceplate, terminating and legacy `-1g` taps the version 2 rules
place. A terminating tap has no through port, so no through table. The legacy 1 GHz taps take the same table (approx): no sheet for a
legacy tap was read. The version 1 taps (`tap-generic-*-4p`) are untouched, so version 1 plant and its pins don't move, and
`return_loss_by_port` doesn't send a plant to the version 2 model that wasn't already sent there. Each tap keeps its single
`return_loss_db` for readers outside the sim (approx).

**Not taken.** ANX-MHT's tap ports at 5-12 MHz read as low as 6 dB on some 2-way values (MHT2220), and OTTZ gives 12 dB below 10 MHz
as a typical. Those are the bottom of the return band, on particular values from other vendors. One vendor's table is used whole, rather
than a mix of vendors' worst cases.

## Deliverables

1. The tables on the generic taps in `fixtures/library/generic.json` and `sourced.json`.
2. `docs/reference/design-practice.md` §2 with each sheet's return loss by band and port.
3. §14's floor figure remeasured, and its test moved with it.
4. `docs/library.md` naming the sheet.

## Tests

- §14's floor figure on the as-built fixture, both profiles.
- Every other oracle, pin and designer bar unchanged.

## Acceptance

`cargo fmt`, `cargo clippy -D warnings`, `cargo test --workspace` green.

## Decisions made during the task

### Built (2026-11-21)

As specified, on 76 taps (38 in each library).

- **§14's figure moved.** Each modem's dropped echoes now sum to −38.4 to −42.0 dB (`modem-1` −42.04; it was −41.75), and it keeps 8 to
  21 echoes summing to −27.2 to −31.7 dB, 10 to 12 dB above what's dropped. The taps reflect 1 to 2 dB more, so more pairs clear the
  −50 dB floor. Both profiles give the same figures, since the figure is read at 100 MHz.
- **No pin moved.** `one_street` and the version 1 designer use version 1 taps.
