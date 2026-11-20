//! Coordination cost and narrative-slip probability.
//!
//! Once both parties in a dyad know they are under scrutiny, they must
//! coordinate their stories: synchronized denials, aligned narratives across
//! audiences, no contradictions in separate communications, continuous
//! information-sharing about who asked what. Coordination cost grows as
//!
//! ```text
//! O(N x T x audiences)
//! ```
//!
//! where N is the number of actors, T the time under scrutiny (days), and
//! audiences the number of distinct contexts they must stay consistent
//! across. The probability of sustaining a consistent narrative is
//!
//! ```text
//! P(no slip) = (1 - p_slip)^(N x T x audiences)
//! ```
//!
//! Doctrine example: at p_slip = 0.01 per coordination event, N = 2 actors,
//! T = 180 days, audiences = 5, P(no slip) = 0.99^1800 = 1.5e-8. Slip is
//! mathematically certain over operational timescales.

/// Number of coordination events: N actors x T days x audiences.
///
/// Each (actor, day, audience) triple is one opportunity for the coordinated
/// story to slip.
pub fn coordination_events(actors: u32, days: u32, audiences: u32) -> u64 {
    actors as u64 * days as u64 * audiences as u64
}

/// Total coordination cost for N actors over T days across `audiences`
/// distinct contexts, at `cost_per_event` per coordination event.
pub fn coordination_cost(
    actors: u32,
    days: u32,
    audiences: u32,
    cost_per_event: f64,
) -> f64 {
    coordination_events(actors, days, audiences) as f64 * cost_per_event
}

/// P(no slip): the probability that a coordinated narrative survives all
/// coordination events without contradiction.
///
/// # Panics
///
/// Panics if `p_slip` is not in `[0, 1)`.
pub fn p_no_slip(p_slip: f64, actors: u32, days: u32, audiences: u32) -> f64 {
    assert!(
        (0.0..1.0).contains(&p_slip),
        "p_slip must be in [0, 1), got {p_slip}"
    );
    let n = coordination_events(actors, days, audiences) as f64;
    (1.0 - p_slip).powf(n)
}

/// P(at least one slip) = 1 - P(no slip).
pub fn p_at_least_one_slip(p_slip: f64, actors: u32, days: u32, audiences: u32) -> f64 {
    1.0 - p_no_slip(p_slip, actors, days, audiences)
}

/// P(no slip) under clustered failures: correlation `rho` in [0, 1]
/// reduces the effective independent event count to
/// `n_eff = 1 + (n - 1) * (1 - rho)`. `rho = 0` reproduces `p_no_slip`
/// exactly (independent events); `rho = 1` means perfect correlation
/// (one effective event, P = 1 - p_slip).
///
/// Modeling choice: linear interpolation in effective-event space. Real
/// coordination failures cluster (one contradiction triggers more), so the
/// independent model overstates how fast the narrative collapses — the
/// clustered variant bounds that error. The doctrine's independence
/// assumption is the `rho = 0` special case, not a separate claim.
pub fn p_no_slip_clustered(
    p_slip: f64,
    actors: u32,
    days: u32,
    audiences: u32,
    rho: f64,
) -> f64 {
    assert!(
        (0.0..1.0).contains(&p_slip),
        "p_slip must be in [0, 1), got {p_slip}"
    );
    assert!(
        (0.0..=1.0).contains(&rho),
        "rho must be in [0, 1], got {rho}"
    );
    let n = coordination_events(actors, days, audiences) as f64;
    if n == 0.0 {
        return 1.0;
    }
    let n_eff = 1.0 + (n - 1.0) * (1.0 - rho);
    (1.0 - p_slip).powf(n_eff)
}

/// Expected days until the first narrative slip, under a geometric model:
/// each day produces `actors x audiences` coordination events, each slipping
/// independently with probability `p_slip`.
///
/// # Panics
///
/// Panics if `p_slip` is not in `(0, 1)` or if `actors` or `audiences` is 0.
pub fn expected_days_to_first_slip(p_slip: f64, actors: u32, audiences: u32) -> f64 {
    assert!(
        p_slip > 0.0 && p_slip < 1.0,
        "p_slip must be in (0, 1), got {p_slip}"
    );
    assert!(actors >= 1, "actors must be >= 1");
    assert!(audiences >= 1, "audiences must be >= 1");
    1.0 / (p_slip * actors as f64 * audiences as f64)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn coordination_events_are_n_times_t_times_audiences() {
        assert_eq!(coordination_events(2, 180, 5), 1800);
        assert_eq!(coordination_events(1, 1, 1), 1);
        assert_eq!(coordination_events(3, 30, 4), 360);
        assert_eq!(coordination_events(2, 0, 5), 0);
    }

    #[test]
    fn coordination_cost_scales_linearly_in_events() {
        assert!((coordination_cost(2, 180, 5, 1.0) - 1800.0).abs() < 1e-9);
        assert!((coordination_cost(2, 180, 5, 0.5) - 900.0).abs() < 1e-9);
        // Doubling the actors doubles the cost; doubling the time doubles it again.
        let base = coordination_cost(2, 90, 5, 1.0);
        assert!((coordination_cost(4, 90, 5, 1.0) - 2.0 * base).abs() < 1e-9);
        assert!((coordination_cost(2, 180, 5, 1.0) - 2.0 * base).abs() < 1e-9);
    }

    #[test]
    fn doctrine_example_p_no_slip_is_about_1_point_5e_neg_8() {
        // The paste's worked example: p_slip = 0.01, N = 2, T = 180,
        // audiences = 5 -> P(no slip) = 0.99^1800 ~= 1.5 x 10^-8.
        let p = p_no_slip(0.01, 2, 180, 5);
        assert!(p > 1.0e-8 && p < 2.0e-8, "got {p}");
        assert!(p_at_least_one_slip(0.01, 2, 180, 5) > 0.999_999_9);
    }

    #[test]
    fn p_no_slip_edge_cases() {
        // No events: the narrative cannot slip.
        assert_eq!(p_no_slip(0.01, 2, 0, 5), 1.0);
        // Zero slip probability: never slips.
        assert_eq!(p_no_slip(0.0, 2, 180, 5), 1.0);
        // Single event: exactly 1 - p.
        assert!((p_no_slip(0.01, 1, 1, 1) - 0.99).abs() < 1e-12);
        // More actors / more time / more audiences strictly decrease survival.
        let base = p_no_slip(0.01, 2, 30, 2);
        assert!(p_no_slip(0.01, 3, 30, 2) < base);
        assert!(p_no_slip(0.01, 2, 60, 2) < base);
        assert!(p_no_slip(0.01, 2, 30, 4) < base);
    }

    #[test]
    fn expected_days_to_first_slip_matches_geometric_mean() {
        // p = 0.01, N = 2, audiences = 5 -> 10 events/day, E[days] = 10.
        assert!((expected_days_to_first_slip(0.01, 2, 5) - 10.0).abs() < 1e-9);
        // Halving p doubles the wait; doubling audiences halves it.
        assert!((expected_days_to_first_slip(0.005, 2, 5) - 20.0).abs() < 1e-9);
        assert!((expected_days_to_first_slip(0.01, 2, 10) - 5.0).abs() < 1e-9);
    }

    #[test]
    fn clustered_rho_zero_reproduces_independent() {
        let ind = p_no_slip(0.01, 2, 180, 5);
        let clu = p_no_slip_clustered(0.01, 2, 180, 5, 0.0);
        assert!((ind - clu).abs() < 1e-18, "rho=0 must equal independent: {ind} vs {clu}");
    }

    #[test]
    fn clustered_rho_one_is_a_single_event() {
        // Perfect correlation: one effective event, P = 1 - p.
        let p = p_no_slip_clustered(0.01, 2, 180, 5, 1.0);
        assert!((p - 0.99).abs() < 1e-12, "got {p}");
    }

    #[test]
    fn clustered_is_monotone_in_rho_and_bounded() {
        let ind = p_no_slip(0.01, 2, 180, 5);
        let mid = p_no_slip_clustered(0.01, 2, 180, 5, 0.5);
        let one = p_no_slip_clustered(0.01, 2, 180, 5, 1.0);
        // More correlation -> higher survival, bounded by the single-event case.
        assert!(ind < mid && mid < one, "{ind} < {mid} < {one}");
        // At rho = 0.5 the doctrine example's collapse softens by ~4 orders.
        assert!(mid > 1.0e-5 && mid < 1.0e-3, "got {mid}");
    }

    #[test]
    #[should_panic(expected = "p_slip must be in [0, 1)")]
    fn p_no_slip_rejects_p_of_one() {
        let _ = p_no_slip(1.0, 2, 10, 2);
    }

    #[test]
    #[should_panic(expected = "p_slip must be in [0, 1)")]
    fn p_no_slip_rejects_negative_p() {
        let _ = p_no_slip(-0.01, 2, 10, 2);
    }
}
