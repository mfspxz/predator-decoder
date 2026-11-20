# predator-decoder

EV-targeted intervention and three-body dyad dynamics for abuse-pattern
decoding. A general analytical framework — no personal data, no named
individuals, no case material.

## The two doctrines

### 1. EV targeting

The objective is not universal accuracy. It is expected value of
intervention in the contexts where intervention has the highest marginal
value:

```text
EV(intervention) = P(victim | context) x harm_severity(context)
                   x (1 / available_resources(context))
```

Three terms: base rate in context, harm severity, and scarcity of the
victim's alternatives. The product reorders the priority list versus
accuracy alone — contexts where victims have options score low even when
the base rate is decent, because the marginal value of help there is small.

| Context | P(victim) | Harm | Scarcity | EV | Priority |
|---|---|---|---|---|---|
| Family scapegoat | 0.85–0.95 | very high | very high | 36.00 | highest |
| Captured peer group | 0.80–0.92 | high | high | 10.32 | high |
| Cult / spiritual community | 0.85–0.95 | very high | very high | 36.00 | highest |
| Whisper network in subcultures | 0.70–0.85 | high | medium-high | 5.81 | high |
| Open friend group | 0.55–0.70 | moderate | low | 1.56 | medium-low |
| Workplace post-HR | 0.30–0.50 | moderate | low | 1.00 | low |
| Public takedown of powerful figure | 0.15–0.35 | low | very low | 0.26 | near-zero |
| Witch-trial / moral-panic | 0.95–0.99 | catastrophic | total | 97.00 | highest |

The decoder is built for the Highest/High set only. Workplace post-HR and
public takedowns are explicitly eliminated from the build so they do not
dilute it. The corrected claim: in the deployment regime,
P(victim | denounced AND seeking help AND no alternatives) is 0.85–0.95 —
a domain-conditional rate with the targeting baked in, not a universal.

**Interval robustness (2026-11-18).** Banding from the pessimistic end of
the EV range reproduces all 8 bands (`Context::priority_conservative`),
so the bands do not depend on midpoints. Seven of eight bands are stable
across the whole P interval (`Context::priority_range`); only Workplace
straddles a boundary (Low..MediumLow).

**Scales (explicit modeling choices).** Harm: low = 1, moderate = 2,
high = 3, very high = 4, catastrophic = 5. Resource availability (inverse
of scarcity): total = 0.05, very high = 0.10, high = 0.25, medium-high =
0.40, low = 0.80, very low = 0.95. Priority bands on midpoint EV: highest
≥ 20, high ≥ 5, medium-low ≥ 1.25, low ≥ 0.5, near-zero < 0.5. The bands
reproduce the doctrine table exactly (proven by test).

### 2. Three-body doctrine

A two-body abuser-victim system is stable for the abuser. Every abuser at
scale has a validator (second body) whose commitment is **instrumental**,
not psychological — it holds only while net benefit exceeds net cost. The
validator underweights their own exposure; making the true exposure visible
flips the calculation and they defect.

Once both parties must coordinate their stories, coordination cost grows
as O(N × T × audiences) and narrative slip becomes mathematically certain:

```text
P(no slip) = (1 - p_slip)^(N x T x audiences)
```

Worked example: p_slip = 0.01, N = 2, T = 180 days, audiences = 5 →
P(no slip) = 0.99^1800 ≈ 1.5 × 10^-8.

**Clustered failures (2026-11-18).** The independent model overstates how
fast a narrative collapses — real coordination failures cluster.
`p_no_slip_clustered(..., rho)` interpolates the effective event count:
rho = 0 reproduces the independent case exactly, rho = 1 is a single
effective event. At rho = 0.5 the worked example softens from ~1.5e-8 to
~1.2e-4.

Dyad states: `{coordinated, stressed, fractured}`. A dyad fractures when
the validator defects or slips accumulate past threshold; it stresses on
the first slip, thin validator margin, or high coordination load.

Attention goes to **junctions** (edges), not nodes, ranked by fragility:

```text
fragility = coordination_burden x (1 + exposure_gap_ratio) x margin_pressure
```

Greedy allocation sorts junctions by (fragility × context EV) per unit
cost and takes them while the budget lasts — greedy salesman over
highest-value junctions. The observer holds the Lagrange position:
independent standing, procedural distance, documentary backing.

## Layout

- `src/ev.rs` — contexts, EV formula, priority bands, deployable set.
- `src/coordination.rs` — coordination events/cost, slip probabilities.
- `src/dyad.rs` — dyad states, validator ledger, defection, transitions.
- `src/junction.rs` — fragility scoring, ranking, greedy allocation.
- `src/observer.rs` — Lagrange observer position.
- `src/organelle.rs` — Tier A organelle (codon `pd`, 6 ops, receipt-chained).
- `organelles/` — static manifest, mapping decisions, execution envelope.
- `tests/integration.rs` — end-to-end doctrine scenarios.
- `examples/ev_table.rs` — prints the EV table (`cargo run --example ev_table`).

## Organelle

`predator-decoder` is a Tier A organelle (codon `pd`, mirroring ORNAMENT's
shape — see `DIFF-ORNAMENT.md`): six ReadOnly ops (`ev_table`,
`dyad_assess`, `junction_rank`, `greedy_allocate`, `slip_prob`,
`observer_check`) served through `organelle-host` with a hash-chained
receipt log. The core math stays pure std; only `organelle.rs` touches
`serde_json` and the host crates.

## Build and test

```sh
export PATH="$HOME/.cargo/bin:$PATH"
cargo test
cargo run --example ev_table
```

No dependencies; pure std.

## Scope

General framework only. No personal data in code or tests; actor and
junction identifiers are opaque caller-supplied labels. This is an
analytical tool, not legal advice, and it does not replace human review.

## Sources

Implemented from the doctrine text supplied with the work order (May 7
"predator decoder ev targeting" and "three body doctrine" material). The
May 7 source documents were not found in the workspace or the Drive
inventory at build time (verified 2026-11-18 by filename search, content
grep, and Drive inventory name-field search), so the supplied paste is the
source of record; its numeric claims are reproduced as tests.
