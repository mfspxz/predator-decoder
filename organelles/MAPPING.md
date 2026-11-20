# predator-decoder — organelle mapping decisions

Migration 2026-11-18, mirroring ORNAMENT's Tier A shape (`longtail/rust/
ornament/organelles/MAPPING.md`): decompose ACTUAL capabilities; map-or-design
per unit, justified here.

## Capability units found (from the crate's public modules — 6 units)

| Unit | Source | Organelle op | Decision |
|---|---|---|---|
| EV table for all 8 contexts | `ev::Context` (ev.rs) — EV, EV range, priority band (midpoint + conservative), deployable flag | `ev_table` | **Bespoke** (`pd`). Justification: the doctrine's EV arithmetic over its 8 fixed contexts. No reference organelle scores intervention EV. |
| Assess an abuser-validator dyad | `dyad::Dyad` (dyad.rs) — state machine over validator ledger, slips, coordination load | `dyad_assess` | **Bespoke** (`pd`). Justification: the three-body dyad model (instrumental defection, exposure reveal, slip-driven transitions). No reference organelle models dyads. |
| Rank junctions by fragility | `junction::rank_by_fragility` (junction.rs) | `junction_rank` | **Bespoke** (`pd`). Justification: fragility = burden × (1 + gap ratio) × margin pressure; domain-specific ranking. |
| Greedy allocation over junctions | `junction::greedy_allocate` (junction.rs) | `greedy_allocate` | **Bespoke** (`pd`). Justification: value-per-cost greedy with deterministic tie-breaks over the same junction model. Split from `junction_rank` because ranking and budget-constrained taking are distinct operations (cf. ORNAMENT splitting `pack_load`/`pack_check` from shared pack code). |
| Slip probabilities | `coordination::{p_no_slip, p_no_slip_clustered, expected_days_to_first_slip}` (coordination.rs) | `slip_prob` | **Bespoke** (`pd`). Justification: the coordination-event model (N × T × audiences) plus the clustered-failure variant. No reference organelle computes narrative-slip survival. |
| Check the Lagrange observer position | `observer::ObserverPosition` (observer.rs) | `observer_check` | **Bespoke** (`pd`). Justification: the three-property Lagrange check. Trivial computation, domain-specific meaning. |

## Why one organelle, six ops

The six ops are the crate's six public capability units — each independently
callable, each sharing the doctrine model (`Context`, `Dyad`, `Junction`) but
no mutable state. Splitting into six organelles would create six manifests and
registrations for six stateless pure functions; the host's unit of capability
here is the op (all are ReadOnly, no capability gates needed). One organelle
(`pd`), six ops — the decomposition follows the module seams, which are the
code's real public surface.

## Reference-organelle check (all 12 considered, none adopted)

- `ref-model-call`: calls an OpenAI-compatible endpoint. All six ops are
  deterministic arithmetic — no model involved. Rejected: honesty.
- `ref-json-validate`: validates caller JSON against a schema. We *compute*
  over domain inputs. Rejected.
- `ref-text-transform`: pure string transforms. Our only text handling is
  context slug parsing. Rejected.
- `ref-hash-seal` / `ref-kv-store` / `ref-file-cas` / `ref-ledger-append` /
  `ref-time-oracle` / `ref-geo-point` / `ref-http-fetch` / `ref-notify` /
  `ref-scrape-extract`: no overlap.
- Verdict: genuinely bespoke across all six ops. Nothing reinvented that
  already existed.

## Execution facts

- All six ops ReadOnly; no capability gates; no writes, no network, no
  filesystem (all inputs arrive as JSON values).
- Proven valence: deterministic math over inputs (EV arithmetic, dyad state
  machine, fragility ranking, slip probabilities). The bands and states are
  targeting decisions, never conclusions about real people — Proven describes
  the computation's integrity, not an inflated claim about conclusions.
- No secrets (`granted_capabilities` empty); identifiers are opaque
  caller-supplied labels.
- Stateless: suspend = no-op, kill = drop in-flight; host emits final receipt.
- Envelope: 1 cpu / 256 MB / 30 s wall-time.
- Codon `pd` verified free across all 826 estate manifests (2026-11-18).
