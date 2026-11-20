# Diff: predator-decoder vs ORNAMENT (2026-11-18)

Both crates read in full (ORNAMENT 1,670 lines + CLI; predator-decoder 1,420
lines + RFC-001). ORNAMENT verified running end to end the same day (pack-load,
pack-check, profile, questions; 21/21 lib tests before this change, 22/22
after). This document is the diff, the convergence record, and the math
dial-in log.

## 1. One line each

- **ORNAMENT** (`~/workspace/longtail/rust/ornament/`, v1.0.0, Krampus
  Express subsystem reconstructed Mar–Oct 2026): a signal-pack profiler.
  YAML packs (signals/clusters/hypotheses/questions) + observations →
  cluster strengths → hypothesis support with Wilson intervals, inference
  ceilings, provenance chains, calibration questions, calibration scoring.
  Doctrine: MACHINE STOPS HERE — hypotheses are not conclusions; verdicts
  are SUPPORTED | WEAK | INSUFFICIENT, never REFUTED.
- **predator-decoder** (this crate, v0.1.0, built 2026-11-18): a doctrine
  math core. Fixed context enums + dyad/junction parameters → EV and
  priority bands, dyad states, fragility rankings, greedy allocations, slip
  probabilities, Lagrange observer checks. No packs, no CLI, no uncertainty
  quantification on its priors — until this change.

## 2. Capability table

| Capability | ORNAMENT | predator-decoder |
|---|---|---|
| Inputs | YAML packs + observations | Context enums + dyad/junction params |
| Core computation | Weighted cluster scoring → hypothesis support | EV arithmetic + dyad state machine + fragility ranking |
| Uncertainty | Wilson interval, inference ceiling, sample quality | P ranges existed but collapsed to midpoints (fixed §5.1) |
| Ambiguity handling | Ambiguity gate (0.5x discount, uncalibrated O-3) | None |
| Double-count guard | `is_inherited` existed but was ORPHANED (fixed §5.3) | N/A |
| Calibration loop | Questions → grades → correction deltas | None — P priors uncalibrated |
| Packs / data-driven | Yes (YAML packs, merge + collision detection) | No — doctrine constants in code |
| CLI | Yes (5 commands) | No |
| Organelle | Tier A (`or`, 5 ops, receipt-chained) since Oct 10 | Tier A (`pd`, 6 ops) as of this change (§6) |
| Tests | 22/22 lib | 40 unit + 5 integration |
| Dependencies | serde, serde_json, serde_yaml, sha2, hex, host crates | Pure std core; serde_json + host crates for organelle only |

## 3. Convergences (same shape, different calibration)

1. **Ordinal → numeric mappings.** ORNAMENT's `weight_value` (negligible
   0.25 / light 0.5 / moderate 1.0 / strong 1.5 / decisive 2.0) and the
   decoder's harm scale (1–5) and availability scale (0.05–0.95) are the
   same move: doctrine ordinals made computable. Neither is measured.
2. **Provenance discounting.** ORNAMENT's ownership discount (self 1.0 /
   shared 0.7 / ambiguous 0.4 / other 0.1) and the decoder's validator
   ledger (perceived vs true exposure) both discount evidence by
   provenance. Different mechanisms, same family.
3. **Uncalibrated constants, same epistemic status.** ORNAMENT's 0.5x
   ambiguity discount (UNKNOWN O-3) and the decoder's DyadParams defaults
   (3 slips, 0.25 margin, 500-event load) are judgment calls awaiting
   calibration data. Both are now named and tunable (§5.3, DyadParams).
4. **Non-independence.** ORNAMENT's `is_inherited` (a repeat is not
   independent evidence) is the conceptual fix for the decoder's slip
   model, which assumed independent coordination events (§5.2).
5. **Calibration is the shared gap.** ORNAMENT has the feedback loop
   (questions → grades → deltas); the decoder has the uncalibrated priors.
   The loop is the mechanism that would eventually calibrate the P(victim)
   ranges — but no ground-truth dataset exists for either yet.

## 4. Divergences (irreducible — do not merge)

1. **Entity profiling vs doctrine scoring.** ORNAMENT scores observations
   about a subject against a pack. The decoder scores doctrine-defined
   contexts and dyads. Different inputs, different outputs; neither
   subsumes the other.
2. **Data-driven vs doctrine-fixed.** ORNAMENT's content lives in YAML
   packs (swappable, mergeable). The decoder's content is the doctrine
   table, compiled into enums. The decoder's script library (RFC-001 §7.1)
   should live in ORNAMENT packs when it exists — the pack is the format,
   but the content does not exist yet and no placeholder pack was written.
3. **Machine-stops-here vs targeting decisions.** ORNAMENT never concludes.
   The decoder's `deployable()` IS a decision — but a targeting decision
   (where to intervene), not a truth verdict (who is guilty). The
   distinction is load-bearing and is stated on the organelle manifest.
4. **CLI vs library.** ORNAMENT has a 5-command CLI; the decoder has none
   (its surface is the organelle + the Rust API). No CLI was added — the
   organelle is the interface.

## 5. Math dial-in log (this change)

### 5.1 EV interval banding (ev.rs)

`priority()` banded on the midpoint EV while `ev_range()` existed unused
for banding. Added `priority_conservative()` (band from the pessimistic
end) and `priority_range()` (band at each end). **Finding: the doctrine
bands are robust — conservative banding reproduces all 8 bands, and 7 of
8 bands are stable across the whole P interval. Only Workplace straddles
a boundary (Low..MediumLow).** The bands are not midpoint artifacts.

### 5.2 Clustered slips (coordination.rs)

The slip model assumed independent events; real failures cluster. Added
`p_no_slip_clustered(..., rho)` with effective events
`n_eff = 1 + (n-1)(1-rho)`: rho = 0 reproduces the independent case
exactly, rho = 1 is one effective event. **At rho = 0.5 the doctrine
example softens from ~1.5e-8 to ~1.2e-4** — four orders of magnitude, which
is the size of the independence assumption's error at that correlation.
rho is an explicit parameter, not a hidden constant; default behavior is
unchanged.

### 5.3 ORNAMENT: inheritance guard wired, discount named (profiler.rs)

- `is_inherited` was ORPHANED — defined in `gates.rs`, used only in its
  own tests, never consumed by the profiler (same class of finding as the
  audit's R-6 orphaned ambiguity gate). It is now wired into
  `score_cluster`: inherited signals are skipped from both numerator and
  denominator (a repeat is not negative evidence), counted as
  `ClusterStrength.n_inherited`, and surfaced as a
  `gate/inheritance_skip` provenance step. New test
  `inherited_signal_not_double_counted`. **Live output unchanged on the
  sample pack** (distinct stems: curation 0.82, opsec 0.16, support 0.632).
- The 0.5x ambiguity discount is now the named constant
  `AMBIGUITY_DISCOUNT` with its O-3 UNKNOWN status in the doc comment.
  No behavior change; the uncalibrated constant is visible and tunable in
  one place.

### 5.4 Not done (needs data, not math)

- Calibrating the P(victim) ranges, the 0.5x discount, or the DyadParams
  defaults: no ground-truth dataset exists. The ORNAMENT calibration loop
  is the mechanism; the data is the missing input.
- An inference ceiling on EV: the P ranges carry no sample size, so there
  is nothing to ceiling against. Ceiling arrives with calibration data.

## 6. Organelle conversion (this change)

- **ORNAMENT:** already Tier A (`or`, 5 ops). Nothing converted; verified
  running (tests 22/22, CLI end to end, receipt chain in tests).
- **predator-decoder:** now Tier A (`pd`, 6 ops) mirroring ORNAMENT's
  shape exactly: private `src/organelle.rs`, static manifest
  (`organelles/predator-decoder.manifest.json`, pinned to the Rust
  manifest by test), `organelles/MAPPING.md`, `organelles/execution.json`.
  Ops: `ev_table`, `dyad_assess`, `junction_rank`, `greedy_allocate`,
  `slip_prob`, `observer_check`. All ReadOnly, Proven valence, hash-chained
  receipts. Codon `pd` verified free across all 826 estate manifests.
  Core stays pure std; only `organelle.rs` touches `serde_json` and the
  host crates. Host test proves registration + all 6 ops + clean failures
  + receipt chain (>= 10 receipts).
- **Estate-level note (not fixed here):** ORNAMENT's organelle module is
  exercised only in tests — `Ornament` is never constructed in production
  builds (dead-code warnings), and the module is private, so host
  registration happens through the estate's manifest loader, not through
  the crate API. predator-decoder mirrors the pattern exactly; the
  registration mechanics are estate-level, out of scope for this diff.

## 7. Open questions (unchanged from RFC-001 §8, plus one)

1. Witch-trial in or out of the deployable set? (Zack's call.)
2. Calibration source for P(victim)? (Needs data; ORNAMENT's loop is the
   mechanism.)
3. Script library format: ORNAMENT packs, decided here (§4.2). Content
   still to be written — needs Zack's scripts, not a placeholder.
4. Estate organelle registration mechanics (§6 note) — out of scope.
