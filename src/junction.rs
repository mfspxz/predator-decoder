//! Junction-fragility ranking and greedy allocation over junctions.
//!
//! In a network model, attention goes to edges, not nodes. The junction
//! between an abuser and a validator is structurally weaker than either node
//! it connects, because junctions require coordination to maintain and nodes
//! do not. Greedy allocation over highest-value junctions: poke the junction,
//! the bees come out of it, swarm both nodes simultaneously, and the dyad
//! fractures.
//!
//! # Fragility
//!
//! Fragility ranks junctions by how much coordination is required to
//! maintain the dyad's coherent story, amplified by the validator's exposure
//! gap and margin pressure:
//!
//! ```text
//! fragility = coordination_burden x (1 + exposure_gap_ratio) x margin_pressure
//! ```
//!
//! - `coordination_burden = audiences x tracks`: the coordination surface
//!   the dyad must maintain (distinct audiences times procedural tracks).
//! - `exposure_gap_ratio`: how much the validator underestimates their true
//!   exposure, as a fraction of true exposure. Zero once the truth is
//!   visible (the leverage is spent).
//! - `margin_pressure = 1 / (1 + max(0, benefit - true_exposure))`: 1.0
//!   when the validator is already net-negative on true numbers, decaying as
//!   their true margin grows.
//!
//! Fragility is a relative score for ranking, not a probability.
//!
//! # Allocation value
//!
//! `allocation_value = fragility x context EV`: the junction's fragility
//! weighted by the EV of intervening in its context. Greedy allocation sorts
//! by value per unit cost and takes junctions while the budget lasts — the
//! greedy-salesman rule applied to junctions.

use crate::ev::Context;

/// A junction: the edge between an abuser and a validator in one deployment
/// context. Identifiers are opaque labels supplied by the caller.
#[derive(Debug, Clone, PartialEq)]
pub struct Junction {
    pub id: String,
    pub context: Context,
    /// Distinct audiences the dyad must stay consistent across.
    pub audiences: u32,
    /// Procedural tracks under scrutiny (regulatory, social, etc.).
    pub tracks: u32,
    /// What the validator gains from the alliance.
    pub validator_benefit: f64,
    /// Exposure the validator actually carries.
    pub validator_true_exposure: f64,
    /// Exposure the validator believes they carry.
    pub validator_perceived_exposure: f64,
    /// Whether the true exposure is already visible to the validator.
    pub exposure_visible: bool,
    /// Cost to allocate attention to this junction.
    pub cost: f64,
}

impl Junction {
    /// Coordination surface: audiences x tracks (minimum 1).
    pub fn coordination_burden(&self) -> f64 {
        (self.audiences.max(1) * self.tracks.max(1)) as f64
    }

    /// How much the validator underestimates their true exposure, as a
    /// fraction of true exposure in [0, 1). Zero once the truth is visible.
    pub fn exposure_gap_ratio(&self) -> f64 {
        if self.exposure_visible {
            return 0.0;
        }
        let gap = (self.validator_true_exposure - self.validator_perceived_exposure).max(0.0);
        gap / self.validator_true_exposure.max(1.0)
    }

    /// Pressure from the validator's true margin: 1.0 when the validator is
    /// already net-negative on true numbers, decaying toward 0 as their true
    /// margin grows.
    pub fn margin_pressure(&self) -> f64 {
        let net_true = self.validator_benefit - self.validator_true_exposure;
        1.0 / (1.0 + net_true.max(0.0))
    }

    /// Junction fragility: burden x (1 + gap ratio) x margin pressure.
    pub fn fragility(&self) -> f64 {
        self.coordination_burden() * (1.0 + self.exposure_gap_ratio()) * self.margin_pressure()
    }

    /// Allocation value: fragility weighted by the context's EV.
    pub fn allocation_value(&self) -> f64 {
        self.fragility() * self.context.ev()
    }

    /// Value per unit cost. A zero-cost junction with positive value is
    /// infinitely dense (free value goes first).
    pub fn value_per_cost(&self) -> f64 {
        let value = self.allocation_value();
        if self.cost <= 0.0 {
            if value > 0.0 {
                f64::INFINITY
            } else {
                0.0
            }
        } else {
            value / self.cost
        }
    }
}

/// Rank junctions by fragility, highest first. Ties break on id (ascending)
/// so the order is deterministic.
pub fn rank_by_fragility(junctions: &[Junction]) -> Vec<&Junction> {
    let mut ranked: Vec<&Junction> = junctions.iter().collect();
    ranked.sort_by(|a, b| {
        b.fragility()
            .total_cmp(&a.fragility())
            .then_with(|| a.id.cmp(&b.id))
    });
    ranked
}

/// Greedy allocation over junctions: sort by value per cost (highest first),
/// then take junctions while the budget lasts.
///
/// Tie-breaks: fragility (highest first), then id (ascending), so the
/// allocation is deterministic. Junctions that do not fit the remaining
/// budget are skipped, not deferred — greedy takes what fits now.
pub fn greedy_allocate(junctions: &[Junction], budget: f64) -> Vec<&Junction> {
    let mut ranked: Vec<&Junction> = junctions.iter().collect();
    ranked.sort_by(|a, b| {
        b.value_per_cost()
            .total_cmp(&a.value_per_cost())
            .then_with(|| b.fragility().total_cmp(&a.fragility()))
            .then_with(|| a.id.cmp(&b.id))
    });
    let mut remaining = budget;
    let mut taken = Vec::new();
    for junction in ranked {
        if junction.cost <= remaining {
            taken.push(junction);
            remaining -= junction.cost;
        }
    }
    taken
}

#[cfg(test)]
mod tests {
    use super::*;

    fn junction(
        id: &str,
        audiences: u32,
        tracks: u32,
        benefit: f64,
        true_exp: f64,
        perceived_exp: f64,
        cost: f64,
    ) -> Junction {
        Junction {
            id: id.to_string(),
            context: Context::FamilyScapegoat, // EV 36.0
            audiences,
            tracks,
            validator_benefit: benefit,
            validator_true_exposure: true_exp,
            validator_perceived_exposure: perceived_exp,
            exposure_visible: false,
            cost,
        }
    }

    #[test]
    fn fragility_matches_hand_computation() {
        // Burden 5 x 3 = 15; gap (120-20)/120 = 5/6; margin 1/(1+0) = 1.
        // Fragility = 15 x (1 + 5/6) x 1 = 27.5.
        let j = junction("j1", 5, 3, 100.0, 120.0, 20.0, 1.0);
        assert!((j.fragility() - 27.5).abs() < 1e-9);
    }

    #[test]
    fn fragility_components_behave() {
        // Wide margin, no gap, minimal burden: nearly zero fragility.
        let calm = junction("calm", 1, 1, 100.0, 50.0, 50.0, 1.0);
        assert!((calm.fragility() - (1.0 * 1.0 * (1.0 / 51.0))).abs() < 1e-9);
        // Revealing the exposure spends the gap leverage.
        let mut exposed = junction("exposed", 5, 3, 100.0, 120.0, 20.0, 1.0);
        let before = exposed.fragility();
        exposed.exposure_visible = true;
        assert!(exposed.exposure_gap_ratio() == 0.0);
        assert!(exposed.fragility() < before);
        // More audiences / more tracks raise fragility.
        let wide = junction("wide", 10, 3, 100.0, 120.0, 20.0, 1.0);
        let narrow = junction("narrow", 5, 3, 100.0, 120.0, 20.0, 1.0);
        assert!(wide.fragility() > narrow.fragility());
    }

    #[test]
    fn rank_by_fragility_orders_highest_first_with_deterministic_ties() {
        let a = junction("b-id", 1, 1, 100.0, 50.0, 50.0, 1.0);
        let b = junction("a-id", 1, 1, 100.0, 50.0, 50.0, 1.0);
        let c = junction("c-id", 5, 3, 100.0, 120.0, 20.0, 1.0);
        let junctions = [a, b, c];
        let ranked = rank_by_fragility(&junctions);
        let ids: Vec<&str> = ranked.iter().map(|j| j.id.as_str()).collect();
        // c is most fragile; a-id and b-id tie and break on id ascending.
        assert_eq!(ids, vec!["c-id", "a-id", "b-id"]);
    }

    #[test]
    fn greedy_allocate_takes_highest_density_within_budget() {
        // All FamilyScapegoat (EV 36), fragility 1.0 each:
        //   A: cost 6 -> vpc 6.0; B: cost 12 -> vpc 3.0.
        // C: fragility 2.0 (audiences 2), cost 9 -> value 72, vpc 8.0.
        let a = junction("a", 1, 1, 10.0, 10.0, 10.0, 6.0);
        let b = junction("b", 1, 1, 10.0, 10.0, 10.0, 12.0);
        let c = junction("c", 2, 1, 10.0, 10.0, 10.0, 9.0);
        assert!((a.fragility() - 1.0).abs() < 1e-9);
        assert!((c.fragility() - 2.0).abs() < 1e-9);
        let junctions = [a, b, c];
        let taken = greedy_allocate(&junctions, 15.0);
        let ids: Vec<&str> = taken.iter().map(|j| j.id.as_str()).collect();
        // C first (vpc 8), then A (vpc 6); B does not fit the remainder.
        assert_eq!(ids, vec!["c", "a"]);
        let spent: f64 = taken.iter().map(|j| j.cost).sum();
        assert!((spent - 15.0).abs() < 1e-9);
    }

    #[test]
    fn greedy_allocate_is_deterministic_and_respects_budget() {
        let js: Vec<Junction> = (0..10)
            .map(|i| {
                junction(
                    &format!("j{i}"),
                    1 + (i % 5),
                    1 + (i % 3),
                    100.0,
                    50.0 + 10.0 * i as f64,
                    20.0,
                    1.0 + i as f64,
                )
            })
            .collect();
        let first = greedy_allocate(&js, 20.0);
        let second = greedy_allocate(&js, 20.0);
        let ids1: Vec<&str> = first.iter().map(|j| j.id.as_str()).collect();
        let ids2: Vec<&str> = second.iter().map(|j| j.id.as_str()).collect();
        assert_eq!(ids1, ids2);
        let spent: f64 = first.iter().map(|j| j.cost).sum();
        assert!(spent <= 20.0);
    }

    #[test]
    fn zero_cost_junction_goes_first() {
        let free = junction("free", 1, 1, 10.0, 10.0, 10.0, 0.0);
        let paid = junction("paid", 1, 1, 10.0, 10.0, 10.0, 5.0);
        assert!(free.value_per_cost().is_infinite());
        let junctions = [paid, free];
        let taken = greedy_allocate(&junctions, 5.0);
        assert_eq!(taken[0].id, "free");
    }

    #[test]
    fn allocation_value_weights_fragility_by_context_ev() {
        let mut high_ev = junction("h", 1, 1, 10.0, 10.0, 10.0, 1.0);
        high_ev.context = Context::WitchTrial; // EV 97
        let mut low_ev = junction("l", 1, 1, 10.0, 10.0, 10.0, 1.0);
        low_ev.context = Context::PublicTakedown; // EV ~0.26
        assert!(high_ev.allocation_value() > low_ev.allocation_value());
        assert!(low_ev.allocation_value() < high_ev.allocation_value() / 100.0);
    }
}
