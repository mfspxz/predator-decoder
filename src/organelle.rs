//! predator-decoder as an organelle (Tier A native migration, mirroring
//! ORNAMENT's organelle shape).
//!
//! The EV-targeting + three-body math core through the host:
//!   ev_table       {}                                              -> all 8 contexts with EV, range, priority, deployable
//!   dyad_assess    {primary_id, validator_id, benefit, exposures, audiences, days, slips, p_slip, params?} -> dyad state
//!   junction_rank  {junctions[]}                                   -> junctions ranked by fragility
//!   greedy_allocate {junctions[], budget}                          -> greedy allocation by value per cost
//!   slip_prob      {p_slip, actors, days, audiences, rho?}        -> P(no slip), expected days, clustered variant
//!   observer_check {independent_standing, procedurally_distant, documentary_backing} -> Lagrange position
//!
//! All ReadOnly. Deterministic math over inputs; no conclusions about real
//! people — identifiers are opaque caller-supplied labels, and the EV bands
//! are targeting decisions, not truth verdicts.
//!
//! Execution personality: no filesystem, no network, no secrets. Stateless:
//! suspend = no-op, kill = drop. Resource envelope: 1 cpu, 256 MB, 30 s
//! wall-time.
//!
//! Private module by design (as in ORNAMENT): the host registers the
//! organelle; the crate's own API is unchanged.

use crate::coordination::{
    coordination_events, expected_days_to_first_slip, p_at_least_one_slip, p_no_slip,
    p_no_slip_clustered,
};
use crate::dyad::{Actor, Dyad, DyadParams, DyadState, ValidatorLedger};
use crate::ev::{Context, HarmSeverity, Priority, ResourceScarcity};
use crate::junction::{greedy_allocate, rank_by_fragility, Junction};
use crate::observer::ObserverPosition;
use organelle_host::{CallContext, HostRef, Organelle, OrganelleError};
use organelle_manifest::{
    Authority, Contract, MutationClass, OrganelleManifest, ReceiptPolicy, Transport, Valence,
    MANIFEST_SCHEMA_VERSION, RECEIPT_ALGORITHM,
};
use serde_json::Value;
use std::sync::Arc;

fn str_schema() -> Value {
    serde_json::json!({"type": "string"})
}

fn num_schema() -> Value {
    serde_json::json!({"type": "number"})
}

fn int_schema() -> Value {
    serde_json::json!({"type": "integer"})
}

fn bool_schema() -> Value {
    serde_json::json!({"type": "boolean"})
}

fn junction_schema() -> Value {
    let s = str_schema();
    let n = num_schema();
    let i = int_schema();
    let b = bool_schema();
    serde_json::json!({"type": "array", "items": {"type": "object",
        "required": ["id", "context", "audiences", "tracks", "validator_benefit",
                     "validator_true_exposure", "validator_perceived_exposure", "cost"],
        "properties": {"id": s, "context": s, "audiences": i, "tracks": i,
            "validator_benefit": n, "validator_true_exposure": n,
            "validator_perceived_exposure": n, "exposure_visible": b, "cost": n}}})
}

fn manifest() -> OrganelleManifest {
    let s = str_schema();
    let n = num_schema();
    let i = int_schema();
    let b = bool_schema();
    let j = junction_schema();
    OrganelleManifest {
        schema_version: MANIFEST_SCHEMA_VERSION.to_string(),
        name: "predator-decoder".to_string(),
        codon: "pd".to_string(),
        version: "0.1.0".to_string(),
        description: "EV-targeted intervention and three-body dyad dynamics: context EV table, dyad assessment, junction ranking, greedy allocation, slip probabilities, Lagrange observer check (organelle)".to_string(),
        contracts: vec![
            Contract {
                op: "ev_table".to_string(),
                description: "all 8 deployment contexts with EV, EV range, priority band (midpoint + conservative), deployable flag".to_string(),
                input_schema: serde_json::json!({"type": "object"}),
                mutation_class: None, required_capability: None,
            },
            Contract {
                op: "dyad_assess".to_string(),
                description: "assess an abuser-validator dyad: state, validator net benefit, defection, coordination events, P(no slip)".to_string(),
                input_schema: serde_json::json!({"type":"object",
                    "required":["primary_id","validator_id","benefit","perceived_exposure","true_exposure","audiences","days","slips","p_slip"],
                    "properties":{"primary_id":s,"validator_id":s,"benefit":n,
                        "perceived_exposure":n,"true_exposure":n,"exposure_visible":b,
                        "audiences":i,"days":i,"slips":i,"p_slip":n,
                        "fracture_slips":i,"stress_margin":n,"stress_load":i}}),
                mutation_class: None, required_capability: None,
            },
            Contract {
                op: "junction_rank".to_string(),
                description: "rank junctions by fragility, highest first, deterministic ties".to_string(),
                input_schema: serde_json::json!({"type":"object","required":["junctions"],
                    "properties":{"junctions":j.clone()}}),
                mutation_class: None, required_capability: None,
            },
            Contract {
                op: "greedy_allocate".to_string(),
                description: "greedy allocation over junctions by value per cost within a budget".to_string(),
                input_schema: serde_json::json!({"type":"object","required":["junctions","budget"],
                    "properties":{"junctions":j,"budget":n}}),
                mutation_class: None, required_capability: None,
            },
            Contract {
                op: "slip_prob".to_string(),
                description: "coordination events, P(no slip), P(at least one slip), expected days to first slip; rho adds the clustered-failure variant".to_string(),
                input_schema: serde_json::json!({"type":"object",
                    "required":["p_slip","actors","days","audiences"],
                    "properties":{"p_slip":n,"actors":i,"days":i,"audiences":i,"rho":n}}),
                mutation_class: None, required_capability: None,
            },
            Contract {
                op: "observer_check".to_string(),
                description: "check an observer position against the three Lagrange properties".to_string(),
                input_schema: serde_json::json!({"type":"object",
                    "required":["independent_standing","procedurally_distant","documentary_backing"],
                    "properties":{"independent_standing":b,"procedurally_distant":b,"documentary_backing":b}}),
                mutation_class: None, required_capability: None,
            },
        ],
        authority: Authority {
            mutation_class: MutationClass::ReadOnly,
            // Deterministic math over inputs (EV arithmetic, dyad state
            // machine, fragility ranking, slip probabilities). The bands
            // and states are targeting decisions, never conclusions about
            // real people — honestly Proven.
            declared_valence: Valence::Proven,
            required_capability: None,
            granted_capabilities: vec![],
        },
        transports: Transport::all().to_vec(),
        receipt_policy: ReceiptPolicy {
            content_addressed: true,
            algorithm: RECEIPT_ALGORITHM.to_string(),
            chain: true,
        },
    }
}

pub struct PredatorDecoder {
    manifest: OrganelleManifest,
}

pub fn organelle() -> Arc<dyn Organelle> {
    Arc::new(PredatorDecoder { manifest: manifest() })
}

fn failed(msg: impl Into<String>) -> OrganelleError {
    OrganelleError::failed(msg.into())
}

fn req_str<'a>(input: &'a Value, k: &str) -> Result<&'a str, OrganelleError> {
    input
        .get(k)
        .and_then(|v| v.as_str())
        .ok_or_else(|| failed(format!("missing required input: {k}")))
}

fn req_f64(input: &Value, k: &str) -> Result<f64, OrganelleError> {
    input
        .get(k)
        .and_then(|v| v.as_f64())
        .ok_or_else(|| failed(format!("missing required numeric input: {k}")))
}

fn req_u32(input: &Value, k: &str) -> Result<u32, OrganelleError> {
    input
        .get(k)
        .and_then(|v| v.as_u64())
        .and_then(|v| u32::try_from(v).ok())
        .ok_or_else(|| failed(format!("missing required integer input: {k}")))
}

fn opt_bool(input: &Value, k: &str) -> bool {
    input.get(k).and_then(|v| v.as_bool()).unwrap_or(false)
}

fn opt_f64(input: &Value, k: &str) -> Option<f64> {
    input.get(k).and_then(|v| v.as_f64())
}

fn opt_u32(input: &Value, k: &str) -> Option<u32> {
    input
        .get(k)
        .and_then(|v| v.as_u64())
        .and_then(|v| u32::try_from(v).ok())
}

fn harm_str(h: HarmSeverity) -> &'static str {
    match h {
        HarmSeverity::Low => "low",
        HarmSeverity::Moderate => "moderate",
        HarmSeverity::High => "high",
        HarmSeverity::VeryHigh => "very_high",
        HarmSeverity::Catastrophic => "catastrophic",
    }
}

fn scarcity_str(s: ResourceScarcity) -> &'static str {
    match s {
        ResourceScarcity::Total => "total",
        ResourceScarcity::VeryHigh => "very_high",
        ResourceScarcity::High => "high",
        ResourceScarcity::MediumHigh => "medium_high",
        ResourceScarcity::Low => "low",
        ResourceScarcity::VeryLow => "very_low",
    }
}

fn priority_str(p: Priority) -> &'static str {
    match p {
        Priority::NearZero => "near_zero",
        Priority::Low => "low",
        Priority::MediumLow => "medium_low",
        Priority::High => "high",
        Priority::Highest => "highest",
    }
}

fn state_str(s: DyadState) -> &'static str {
    match s {
        DyadState::Coordinated => "coordinated",
        DyadState::Stressed => "stressed",
        DyadState::Fractured => "fractured",
    }
}

fn parse_junction(v: &Value) -> Result<Junction, OrganelleError> {
    let context_str = req_str(v, "context")?;
    let context = Context::from_slug(context_str)
        .ok_or_else(|| failed(format!("unknown context: {context_str}")))?;
    Ok(Junction {
        id: req_str(v, "id")?.to_string(),
        context,
        audiences: req_u32(v, "audiences")?,
        tracks: req_u32(v, "tracks")?,
        validator_benefit: req_f64(v, "validator_benefit")?,
        validator_true_exposure: req_f64(v, "validator_true_exposure")?,
        validator_perceived_exposure: req_f64(v, "validator_perceived_exposure")?,
        exposure_visible: opt_bool(v, "exposure_visible"),
        cost: req_f64(v, "cost")?,
    })
}

fn parse_junctions(input: &Value) -> Result<Vec<Junction>, OrganelleError> {
    let arr = input
        .get("junctions")
        .and_then(|v| v.as_array())
        .ok_or_else(|| failed("missing required input: junctions"))?;
    arr.iter().map(parse_junction).collect()
}

impl Organelle for PredatorDecoder {
    fn manifest(&self) -> OrganelleManifest {
        self.manifest.clone()
    }

    fn handle(
        &self,
        _ctx: &CallContext,
        _host: &dyn HostRef,
        op: &str,
        input: Value,
    ) -> Result<Value, OrganelleError> {
        match op {
            "ev_table" => {
                let contexts: Vec<Value> = Context::all()
                    .iter()
                    .map(|c| {
                        let (plo, phi) = c.p_victim_range();
                        let (elo, ehi) = c.ev_range();
                        serde_json::json!({
                            "id": c.slug(),
                            "name": c.name(),
                            "p_range": [plo, phi],
                            "harm": harm_str(c.harm()),
                            "scarcity": scarcity_str(c.scarcity()),
                            "ev": c.ev(),
                            "ev_range": [elo, ehi],
                            "priority": priority_str(c.priority()),
                            "priority_conservative": priority_str(c.priority_conservative()),
                            "deployable": c.deployable(),
                            "excluded_from_build": c.excluded_from_build(),
                        })
                    })
                    .collect();
                Ok(serde_json::json!({"contexts": contexts}))
            }
            "dyad_assess" => {
                let p_slip = req_f64(&input, "p_slip")?;
                if !(0.0..1.0).contains(&p_slip) {
                    return Err(failed(format!("p_slip must be in [0, 1), got {p_slip}")));
                }
                let mut dyad = Dyad::new(
                    Actor::abuser(req_str(&input, "primary_id")?),
                    Actor::validator(req_str(&input, "validator_id")?),
                    ValidatorLedger::new(
                        req_f64(&input, "benefit")?,
                        req_f64(&input, "perceived_exposure")?,
                        req_f64(&input, "true_exposure")?,
                    ),
                    req_u32(&input, "audiences")?,
                    p_slip,
                );
                if let (Some(f), Some(m), Some(l)) = (
                    opt_u32(&input, "fracture_slips"),
                    opt_f64(&input, "stress_margin"),
                    opt_u32(&input, "stress_load"),
                ) {
                    dyad = dyad.with_params(DyadParams {
                        fracture_slips: f,
                        stress_margin: m,
                        stress_load: l as u64,
                    });
                }
                if opt_bool(&input, "exposure_visible") {
                    dyad.reveal_validator_exposure();
                }
                dyad.advance_days(req_u32(&input, "days")?);
                for _ in 0..req_u32(&input, "slips")? {
                    dyad.record_slip();
                }
                Ok(serde_json::json!({
                    "state": state_str(dyad.state()),
                    "net_benefit": dyad.ledger.net_benefit(),
                    "net_benefit_if_revealed": dyad.ledger.net_benefit_if_revealed(),
                    "defects": dyad.ledger.defects(),
                    "flippable_by_reveal": dyad.ledger.flippable_by_reveal(),
                    "exposure_gap": dyad.ledger.exposure_gap(),
                    "coordination_events": dyad.coordination_events(),
                    "p_no_slip": dyad.p_no_slip(),
                }))
            }
            "junction_rank" => {
                let junctions = parse_junctions(&input)?;
                let ranked: Vec<Value> = rank_by_fragility(&junctions)
                    .iter()
                    .map(|j| {
                        serde_json::json!({
                            "id": j.id,
                            "context": j.context.slug(),
                            "fragility": j.fragility(),
                            "allocation_value": j.allocation_value(),
                            "value_per_cost": j.value_per_cost(),
                        })
                    })
                    .collect();
                Ok(serde_json::json!({"ranked": ranked}))
            }
            "greedy_allocate" => {
                let junctions = parse_junctions(&input)?;
                let budget = req_f64(&input, "budget")?;
                let taken = greedy_allocate(&junctions, budget);
                let spent: f64 = taken.iter().map(|j| j.cost).sum();
                let ids: Vec<&str> = taken.iter().map(|j| j.id.as_str()).collect();
                Ok(serde_json::json!({
                    "taken": ids,
                    "spent": spent,
                    "remaining": budget - spent,
                }))
            }
            "slip_prob" => {
                let p_slip = req_f64(&input, "p_slip")?;
                if !(0.0..1.0).contains(&p_slip) {
                    return Err(failed(format!("p_slip must be in [0, 1), got {p_slip}")));
                }
                let actors = req_u32(&input, "actors")?;
                let days = req_u32(&input, "days")?;
                let audiences = req_u32(&input, "audiences")?;
                if actors == 0 || audiences == 0 {
                    return Err(failed("actors and audiences must be >= 1"));
                }
                let mut out = serde_json::json!({
                    "events": coordination_events(actors, days, audiences),
                    "p_no_slip": p_no_slip(p_slip, actors, days, audiences),
                    "p_at_least_one_slip": p_at_least_one_slip(p_slip, actors, days, audiences),
                    "expected_days_to_first_slip": if p_slip > 0.0 {
                        Value::from(expected_days_to_first_slip(p_slip, actors, audiences))
                    } else {
                        Value::Null
                    },
                });
                if let Some(rho) = opt_f64(&input, "rho") {
                    if !(0.0..=1.0).contains(&rho) {
                        return Err(failed(format!("rho must be in [0, 1], got {rho}")));
                    }
                    out["p_no_slip_clustered"] =
                        Value::from(p_no_slip_clustered(p_slip, actors, days, audiences, rho));
                    out["rho"] = Value::from(rho);
                }
                Ok(out)
            }
            "observer_check" => {
                let pos = ObserverPosition {
                    independent_standing: opt_bool(&input, "independent_standing"),
                    procedurally_distant: opt_bool(&input, "procedurally_distant"),
                    documentary_backing: opt_bool(&input, "documentary_backing"),
                };
                // All three are required inputs; a missing key is an error,
                // not a false. (opt_bool defaults false, so check presence.)
                for k in [
                    "independent_standing",
                    "procedurally_distant",
                    "documentary_backing",
                ] {
                    if input.get(k).and_then(|v| v.as_bool()).is_none() {
                        return Err(failed(format!("missing required input: {k}")));
                    }
                }
                Ok(serde_json::json!({
                    "is_lagrange": pos.is_lagrange(),
                    "stability": pos.stability(),
                }))
            }
            _ => Err(OrganelleError::not_found(format!("unknown op {op}"))),
        }
    }
}

#[cfg(test)]
mod tests {
    // TEST-CLASS: MIXED (mirrors ORNAMENT R-7). Property: registration/serving
    // behavior. Change-detection: static_manifest_validates +
    // rust_manifest_matches_static_json pin the manifest JSON to the Rust
    // code — expect breakage on manifest edits, not behavior changes.
    use super::*;
    use organelle_host::Host;
    use organelle_manifest::validate_manifest_json;

    fn manifest_json() -> Value {
        let txt = include_str!("../organelles/predator-decoder.manifest.json");
        serde_json::from_str(txt).expect("manifest JSON parses")
    }

    fn junction_json(id: &str, audiences: u32, cost: f64) -> Value {
        serde_json::json!({
            "id": id, "context": "family_scapegoat",
            "audiences": audiences, "tracks": 3,
            "validator_benefit": 100.0, "validator_true_exposure": 120.0,
            "validator_perceived_exposure": 20.0, "exposure_visible": false,
            "cost": cost,
        })
    }

    #[test]
    fn static_manifest_validates() {
        let v = manifest_json();
        let m = validate_manifest_json(&v).expect("static manifest must validate");
        assert_eq!(m.name, "predator-decoder");
        assert_eq!(m.codon, "pd");
        assert_eq!(m.contracts.len(), 6);
    }

    #[test]
    fn rust_manifest_matches_static_json() {
        let from_rust = serde_json::to_value(manifest()).unwrap();
        let from_file = manifest_json();
        assert_eq!(from_rust, from_file, "Rust manifest() and organelles/*.json must agree");
    }

    #[test]
    fn registers_and_serves_through_host_with_receipts() {
        let host = Host::new();
        host.register(organelle()).expect("registration must succeed");
        let ctx = CallContext::new("pd-test", vec![]);

        // ev_table: 8 contexts, witch-trial EV 97
        let ev = host
            .call(&ctx, "pd", "ev_table", serde_json::json!({}))
            .expect("ev_table");
        let contexts = ev.output["contexts"].as_array().unwrap();
        assert_eq!(contexts.len(), 8);
        let witch = contexts
            .iter()
            .find(|c| c["id"] == "witch_trial")
            .unwrap();
        assert!((witch["ev"].as_f64().unwrap() - 97.0).abs() < 1e-9);
        assert_eq!(witch["priority"], "highest");

        // dyad_assess: healthy dyad stays coordinated; reveal fractures it
        let dyad_in = serde_json::json!({
            "primary_id": "p1", "validator_id": "v1",
            "benefit": 100.0, "perceived_exposure": 20.0, "true_exposure": 120.0,
            "audiences": 2, "days": 0, "slips": 0, "p_slip": 0.01,
        });
        let d0 = host
            .call(&ctx, "pd", "dyad_assess", dyad_in.clone())
            .expect("dyad_assess");
        assert_eq!(d0.output["state"], "coordinated");
        assert_eq!(d0.output["flippable_by_reveal"], true);
        let mut dyad_reveal = dyad_in.clone();
        dyad_reveal["exposure_visible"] = Value::Bool(true);
        let d1 = host
            .call(&ctx, "pd", "dyad_assess", dyad_reveal)
            .expect("dyad_assess reveal");
        assert_eq!(d1.output["state"], "fractured");

        // junction_rank + greedy_allocate
        let junctions = vec![junction_json("j1", 5, 6.0), junction_json("j2", 1, 12.0)];
        let rank = host
            .call(&ctx, "pd", "junction_rank", serde_json::json!({"junctions": junctions}))
            .expect("junction_rank");
        let ranked = rank.output["ranked"].as_array().unwrap();
        assert_eq!(ranked[0]["id"], "j1", "wider junction ranks first");
        let alloc = host
            .call(
                &ctx,
                "pd",
                "greedy_allocate",
                serde_json::json!({"junctions": [junction_json("j1", 5, 6.0), junction_json("j2", 1, 12.0)], "budget": 15.0}),
            )
            .expect("greedy_allocate");
        assert_eq!(alloc.output["taken"][0], "j1");

        // slip_prob: doctrine example + clustered variant
        let slip = host
            .call(
                &ctx,
                "pd",
                "slip_prob",
                serde_json::json!({"p_slip": 0.01, "actors": 2, "days": 180, "audiences": 5, "rho": 0.5}),
            )
            .expect("slip_prob");
        assert_eq!(slip.output["events"], 1800);
        let p = slip.output["p_no_slip"].as_f64().unwrap();
        assert!(p > 1.0e-8 && p < 2.0e-8);
        let pc = slip.output["p_no_slip_clustered"].as_f64().unwrap();
        assert!(pc > p, "clustering softens the collapse");

        // observer_check: full position is Lagrange
        let obs = host
            .call(
                &ctx,
                "pd",
                "observer_check",
                serde_json::json!({"independent_standing": true, "procedurally_distant": true, "documentary_backing": true}),
            )
            .expect("observer_check");
        assert_eq!(obs.output["is_lagrange"], true);
        assert_eq!(obs.output["stability"], 3);

        // missing required input -> clean failure, still receipted
        assert!(host
            .call(&ctx, "pd", "dyad_assess", serde_json::json!({}))
            .is_err());
        // unknown op -> clean failure
        assert!(host.call(&ctx, "pd", "bogus", serde_json::json!({})).is_err());
        // out-of-range p_slip -> clean failure, no panic
        assert!(host
            .call(
                &ctx,
                "pd",
                "slip_prob",
                serde_json::json!({"p_slip": 1.0, "actors": 2, "days": 1, "audiences": 1})
            )
            .is_err());

        let n = host.verify_chain().expect("receipt chain must verify");
        assert!(n >= 10, "register + 7 calls + 3 failures = >=10 receipts, got {n}");
    }
}
