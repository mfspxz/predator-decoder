# RFC-001: Predator Decoder — EV-targeted intervention and three-body dyad dynamics

- **Status:** Draft, 2026-11-18
- **Author:** Luci, for Zack
- **Implements:** `predator-decoder` crate, `~/workspace/predator-decoder/`
- **Source of record:** the May 7 doctrine paste ("2026 05 07 predator decoder
  ev targeting" + "2026 05 07 three body doctrine" material). The May 7 source
  documents were not found in the workspace, the Drive inventory (96,825 rows,
  name-field search), or the ledger as of 2026-11-18 — the paste is the source
  of record and its numeric claims are reproduced as tests.

## 1. Summary

Two doctrines, one crate. **EV targeting** says the objective is not universal
accuracy but expected value of intervention in the contexts where intervention
has the highest marginal value. **Three-body doctrine** says every abuser at
scale has a validator, the validator's commitment is instrumental, and once
both parties must coordinate their stories, narrative slip is mathematically
certain — so attention goes to junctions (edges), not nodes. The crate is the
math core: scoring, dyad dynamics, fragility ranking, greedy allocation, and
the observer position. It is not yet the decoder product — the script library
does not exist yet (§7).

## 2. Problem

A pattern-decoder for abuse victims is usually judged on accuracy: how often
is the denounced person actually the victim? That is the wrong objective. The
right objective is where intervention changes a life, which depends on three
things, not one: the base rate in context, the harm severity, and whether the
victim has any other recourse. A system optimized for universal accuracy
spends its effort on contexts where victims already have options (workplace,
public figures) and under-serves the contexts where they have none (family
scapegoats, cult survivors, captured peer groups). The decoder is built for
the second set only.

## 3. Doctrine 1 — EV targeting

```text
EV(intervention) = P(victim | context) x harm_severity(context)
                   x (1 / available_resources(context))
```

| Context | P(victim) | Harm | Scarcity | EV | Priority | Deploy |
|---|---|---|---|---|---|---|
| Family scapegoat | 0.85–0.95 | very high | very high | 36.00 | highest | yes |
| Captured peer group | 0.80–0.92 | high | high | 10.32 | high | yes |
| Cult / spiritual community | 0.85–0.95 | very high | very high | 36.00 | highest | yes |
| Whisper network in subcultures | 0.70–0.85 | high | medium-high | 5.81 | high | yes |
| Open friend group | 0.55–0.70 | moderate | low | 1.56 | medium-low | no |
| Workplace post-HR | 0.30–0.50 | moderate | low | 1.00 | low | no |
| Public takedown of powerful figure | 0.15–0.35 | low | very low | 0.26 | near-zero | no |
| Witch-trial / moral-panic | 0.95–0.99 | catastrophic | total | 97.00 | highest | yes* |

*Witch-trial is in the deployable set because the table marks it "highest"
and it meets all three criteria, though the paste's prose enumeration does
not name it. Table won over prose; exclusion is Zack's call (open question
§8).

**The corrected claim:** in the deployment regime, P(victim | denounced AND
seeking help AND no alternatives) is 0.85–0.95 — a domain-conditional rate
with the targeting baked in, not a universal. The 90% number was wrong as a
universal and right as a domain-conditional. Workplace post-HR and public
takedowns are explicitly eliminated from the build so they do not dilute it.

**Scales (explicit modeling choices, not measured constants).** Harm: low 1,
moderate 2, high 3, very high 4, catastrophic 5. Resource availability:
total 0.05, very high 0.10, high 0.25, medium-high 0.40, low 0.80, very low
0.95. Priority bands on midpoint EV: highest ≥ 20, high ≥ 5, medium-low ≥
1.25, low ≥ 0.5, near-zero < 0.5. The bands were chosen so computed bands
reproduce the doctrine table exactly — proven by test, not by assertion.

## 4. Doctrine 2 — Three-body

A two-body abuser-victim system is stable for the abuser: they have
calibrated the asymmetry and own all the levers. Add a third informed body
and the system becomes chaotic — Poincaré, 1880s: three-body systems admit
no closed-form solution. The abuser's playbook was built for two-body
mechanics; in a three-body regime it has no valid solutions.

**The validator (second body).** Every abuser at scale has one: a partner
providing social cover, a brokerage licensing them, a spouse laundering
reputation, a patron vouching, a publication platforming them. The
validator's commitment is **instrumental** (reputation, money, access,
mutual protection), not psychological — it holds only while net benefit
exceeds net cost. Validators underweight their own exposure because the
abuser tells them they are protected. Making true exposure visible — via
information that already exists, e.g. a regulator filing naming their role
— flips the calculation and they defect. No attack is required; the
defection follows from the information.

**Coordination cost.** Once both parties know the observer knows about both
of them, they must coordinate stories across audiences. Cost grows as
O(N × T × audiences). Slip probability:

```text
P(no slip) = (1 - p_slip)^(N x T x audiences)
```

Worked example: p_slip = 0.01 per coordination event, N = 2 actors,
T = 180 days, audiences = 5 → P(no slip) = 0.99^1800 ≈ 1.5 × 10^-8
(crate computes 1.4 × 10^-8). Expected events to first slip = 1/p = 100;
at N × audiences = 10 events/day, that is ~10 days. Slip is certain over
operational timescales; the observer's job is to be there, with
documentation, when it happens.

**Dyad states:** `{coordinated, stressed, fractured}`. A dyad stresses on
the first slip, thin validator margin, or high coordination load; it
fractures when the validator defects or slips accumulate past threshold
(default: 3 slips; tunable via `DyadParams`, not a doctrine constant).

**Greedy over junctions.** Attention goes to edges, not nodes — the
junction is structurally weaker than either node it connects because
junctions require coordination to maintain and nodes do not:

```text
fragility = coordination_burden x (1 + exposure_gap_ratio) x margin_pressure
```

Greedy allocation sorts junctions by (fragility × context EV) per unit
cost, deterministic tie-breaks, budget-respecting.

**The Lagrange position.** The observer sits at the social L4/L5: far
enough from both bodies that neither's gravity dominates, close enough
that presence perturbs. Concretely: independent regulatory standing (own
filings, own evidence chain), procedural distance (no shared social
network or venues), documentary backing independent of both parties.

## 5. Implementation

`predator-decoder`, Rust, zero dependencies (pure std), 1,420 lines:

- `src/ev.rs` — contexts, EV formula, priority bands, deployable set.
- `src/dyad.rs` — dyad states, validator ledger, defection, transitions.
- `src/coordination.rs` — coordination events/cost, slip probabilities.
- `src/junction.rs` — fragility scoring, ranking, greedy allocation.
- `src/observer.rs` — Lagrange observer position.
- `tests/integration.rs` — end-to-end doctrine scenarios.
- `examples/ev_table.rs` — prints the EV table.

Verified 2026-11-18: `cargo test` 31 unit + 5 integration, 36/36 green;
`ev_table` reproduces every EV in §3 exactly; P(no slip) reproduces the
worked example; no personal data in code or tests; all files Ed25519-signed
(`pl wsign`). General framework only — actor and junction identifiers are
opaque caller-supplied labels. Analytical tool, not legal advice, and it
does not replace human review.

## 6. Epistemic status

**Proven (by test, in the crate):** the EV arithmetic reproduces the
doctrine table; the priority bands match the table's labels for all 8
contexts; the slip math reproduces the worked example; the code does what
the paste says.

**Asserted (priors, not measured):** the P(victim) ranges are Zack's
priors from experience, not calibrated frequencies — no dataset backs
them yet. The harm and resource scales are ordinal modeling choices; the
EV numbers are comparable within the system, not denominated in anything
real. The slip model assumes independent coordination events with a fixed
p_slip — a simplification; real coordination failures cluster. Dyad
thresholds (3 slips, 25% stress margin, 500-event stress load) are
tunable defaults, not doctrine constants.

**Not built:** the decoder itself — the script library (abuser patterns
AND validator patterns, many scripts dyadic), the user-facing intake, any
calibration dataset, and any connection to entity-graph data.

## 7. What is missing (build order)

1. **Script library** — the actual decoder content: pattern scripts,
   validator-pattern identification, dyadic scripts. Without this the
   crate is a scoring engine with nothing to score.
2. **Calibration** — a dataset (even a small, hand-labeled one) to test
   the P(victim) priors against, or an explicit statement that they stay
   priors.
3. **Entity-graph binding** — dyads and junctions as graph triples
   (typed-traits schema, ternary state), so the math runs on real cases
   instead of caller-supplied labels.
4. **Observer tooling** — the documentary backing the Lagrange position
   assumes: dated archive, predictions log, registry pulls, FOI returns.

## 8. Open questions

1. **Witch-trial in or out of the deployable set?** (see §3 note.)
2. **Calibration source for P(victim)?** Measured, or priors-by-declaration?
3. **Where does the script library live, and in what format?** (Packs, like
   ORNAMENT's YAML packs, are the obvious candidate — see §9.)
4. **ORNAMENT relationship?** ORNAMENT (`~/workspace/longtail/rust/ornament/`,
   Krampus Express subsystem, Mar 2026) is a profiler/scorer with gates,
   packs, and an organelle module already. The diff between the two
   systems is the next work item; this RFC does not prejudge it.

## 9. Organelle path (sketch, pending the diff)

The crate decomposes naturally into organelles: `ev-scorer` (context EV
and priority bands), `dyad-tracker` (dyad state + validator ledger),
`junction-ranker` (fragility + greedy allocation), `observer-position`
(Lagrange checks). ORNAMENT already has `src/organelle.rs` and an
`organelles/` directory — the convergence target is ORNAMENT's organelle
shape, not a new one. The diff (§8.4) decides what merges, what stays
separate, and what the shared trait surface is.

## 10. References

- May 7 doctrine paste (source of record; docs not found — §0).
- `README.md`, `src/*.rs`, `tests/integration.rs` in this crate.
- ORNAMENT: `~/workspace/longtail/rust/ornament/` (diff pending).
- Poincaré three-body non-integrability (1880s); Kelly criterion (1956);
  Wald survivorship analysis (1943) — the math-first lineage the doctrine
  claims, per the May 7 parallels tour.
