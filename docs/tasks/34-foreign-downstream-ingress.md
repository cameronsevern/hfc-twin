# Task 34 — A former customer's fiber downstream in the return band

**Build-order step:** after 33, before the training data is regenerated. It takes the RFoG item out of task 30's out of scope and
task 32's "waits on a source".
**Depends on:** Task 30
**Produces:** a fifth upstream ingress family in `features::sampler`; a sim test of its shape; the reference notes updated.
**Load:** `CLAUDE.md`; `docs/tasks/30-upstream-ofdma.md`; `docs/physics.md` §7.3; `docs/reference/rxmer-impairments.md` §2.

## Goal

Comcast labels a third in-home class of OFDMA ingress beside VHF pickup and an analog modulator. Task 30 couldn't read the paper, so it
left it out. The paper is readable from the Internet Archive's copy of the publisher's download [FERREIRA2023, read 2026-11-21]. §2.1.3:

> "RFoG (Radio Frequency over Glass) impairments are caused by customers who have disconnected their service and moved to another Fiber
> broadband provider but are still connected to our network. … RFoG ingress impacts a much wider portion of the OFDMA spectrum because a
> set of downstream channels from the Fiber broadband provider interferes with our OFDMA spectrum."

So the mechanism is plain ingress. A home's coax is still on the tap and also carries another provider's downstream from its fiber ONT,
which leaks back up the drop into the return band. That's the same physics as `UpstreamIngress` entering at a home. Neither burst-mode
optics nor optical beat interference is involved: the name is the paper's label for it.

## The model

`UpstreamIngress` and §7.3 are unchanged. The sampler gains a family:

| Family | Where it enters | Band, MHz | Level | Source |
|---|---|---|---|---|
| Foreign downstream | A home, as task 30's in-home families do | 54 to the top of the return band | 0-30 dBmV in each 6 MHz, summed over the band | Cause [FERREIRA2023 §2.1.3]; lower edge read off Figure 4; top and level [inferred] |

- **Lower edge, 54 MHz.** Figure 4's three captures step down from about 48 dB to about 27 dB at 54 MHz and stay down to the top of the
  plotted OFDMA channel, about 85 MHz, apart from a few narrow peaks. Read off the plot, not stated.
- **Upper edge.** A downstream plan runs on well above any return band, so the family covers the rest of the band [inferred].
- **Level.** The paper states none. `power_dbmv` is total power in the band, so the family draws its level per 6 MHz downstream
  channel, on the same 0 to 30 dBmV the other in-home families draw for their whole band, and sums it over the width:
  `P = U(0, 30) + 10·log10(bw / 6)` [inferred]. Drawn as a total, its per-channel level would sit 14 dB under a VHF channel's.
- **Odds.** Five families, equal odds.
- **Where it lands.** The band from 54 MHz overlaps the rows' high-split OFDMA (108.5-203.45 MHz), so unlike VHF and the modulator it
  reaches training rows. On low split the band is outside the return band, and the draw falls back to "under any upstream channel".

## Tests

- **Sampler:**
  - on the full high-split plan and the rows' high-split plan, foreign-downstream draws appear, at a home, with exactly that band;
  - on low split, none;
  - deterministic.
- **Sim, on `d31_highsplit_1218_rpd_full`:** 20 dBmV per 6 MHz from 54 to 204 MHz at a home leaves RxMER below 53 MHz within 0.5 dB,
  and drops every subcarrier above 55 MHz by more than 3 dB, within a 4 dB spread: a step, not a notch. These check band and shape,
  not depth.

## Out of scope

The other provider's channel plan, which the paper doesn't give, so no channel structure inside the band. The narrow peaks in Figure 4.
A diagnosis cause class of its own: it stays `UpstreamIngress`, so labels and the policy table don't change.

## Acceptance

`cargo fmt`, `cargo clippy -D warnings`, `cargo test --workspace` green.

## Decisions made during the task

### Built (2026-11-21)

As specified.

- **Measured:** on `high_full()`, `FAR` falls 27.9 to 31.0 dB across 55-204 MHz, a 3.1 dB slope from the path between the home and
  the node. The first bound, a 3 dB spread, was a guess. It's 4 dB now, and the slope is real physics, not a fit.
