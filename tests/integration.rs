//! End-to-end scenarios tying the EV-targeting and three-body doctrines
//! together. All fixtures are generic; no personal data, no named
//! individuals, no case material.

use predator_decoder::{
    coordination_events, expected_days_to_first_slip, greedy_allocate, p_at_least_one_slip,
    p_no_slip, rank_by_fragility, Actor, Context, Dyad, DyadState, Junction, ObserverPosition,
    Priority, ValidatorLedger,
};

fn close(a: f64, b: f64, eps: f64) -> bool {
    (a - b).abs() < eps
}

/// The doctrine's EV table, reproduced end to end through the public API.
#[test]
fn ev_table_reproduces_doctrine_priorities() {
    let expected = [
        (Context::FamilyScapegoat, Priority::Highest),
        (Context::CapturedPeerGroup, Priority::High),
        (Context::CultOrSpiritualCommunity, Priority::Highest),
        (Context::WhisperNetwork, Priority::High),
        (Context::OpenFriendGroup, Priority::MediumLow),
        (Context::WorkplacePostHr, Priority::Low),
        (Context::PublicTakedown, Priority::NearZero),
        (Context::WitchTrial, Priority::Highest),
    ];
    for (ctx, priority) in expected {
        assert_eq!(ctx.priority(), priority, "{}", ctx.name());
    }
}

/// The paste's worked coordination example, end to end.
#[test]
fn doctrine_slip_example_end_to_end() {
    assert_eq!(coordination_events(2, 180, 5), 1800);
    let p = p_no_slip(0.01, 2, 180, 5);
    assert!(p > 1.0e-8 && p < 2.0e-8, "P(no slip) = {p}");
    assert!(p_at_least_one_slip(0.01, 2, 180, 5) > 0.999_999_9);
    assert!(close(expected_days_to_first_slip(0.01, 2, 5), 10.0, 1e-9));
}

/// Full dyad lifecycle: coordinated -> stressed (slip) -> fractured
/// (validator defection on exposure reveal).
#[test]
fn dyad_lifecycle_coordinated_stressed_fractured() {
    let mut dyad = Dyad::new(
        Actor::abuser("primary"),
        Actor::validator("validator"),
        ValidatorLedger::new(100.0, 20.0, 120.0),
        5,
        0.01,
    );
    assert_eq!(dyad.state(), DyadState::Coordinated);

    dyad.record_slip();
    assert_eq!(dyad.state(), DyadState::Stressed);

    // The reveal: information that already exists enters the validator's
    // bubble. Net benefit goes +80 -> -20; the validator defects.
    assert!(dyad.ledger.flippable_by_reveal());
    dyad.reveal_validator_exposure();
    assert_eq!(dyad.state(), DyadState::Fractured);
}

/// The targeting rule in action: allocation runs over deployable contexts
/// only, ranked by junction fragility, greedy by value per cost.
#[test]
fn allocation_runs_over_deployable_contexts_only() {
    let mk = |id: &str, ctx: Context, audiences: u32, tracks: u32, cost: f64| Junction {
        id: id.to_string(),
        context: ctx,
        audiences,
        tracks,
        validator_benefit: 100.0,
        validator_true_exposure: 120.0,
        validator_perceived_exposure: 20.0,
        exposure_visible: false,
        cost,
    };
    let junctions = vec![
        mk("j-family", Context::FamilyScapegoat, 4, 3, 5.0),
        mk("j-cult", Context::CultOrSpiritualCommunity, 5, 3, 6.0),
        mk("j-whisper", Context::WhisperNetwork, 3, 2, 4.0),
        mk("j-workplace", Context::WorkplacePostHr, 5, 3, 1.0),
        mk("j-public", Context::PublicTakedown, 5, 3, 1.0),
    ];

    // The build eliminates workplace and public-figure domains explicitly.
    let deployable: Vec<Junction> = junctions
        .into_iter()
        .filter(|j| j.context.deployable())
        .collect();
    assert_eq!(deployable.len(), 3);
    assert!(deployable.iter().all(|j| !j.context.excluded_from_build()));

    // Fragility ranking puts the highest-burden junction first.
    let ranked = rank_by_fragility(&deployable);
    assert_eq!(ranked[0].id, "j-cult");

    // Greedy allocation within budget 10 takes cult (6) then whisper (4);
    // family (5) no longer fits.
    let taken = greedy_allocate(&deployable, 10.0);
    let ids: Vec<&str> = taken.iter().map(|j| j.id.as_str()).collect();
    assert_eq!(ids, vec!["j-cult", "j-whisper"]);
    let spent: f64 = taken.iter().map(|j| j.cost).sum();
    assert!(spent <= 10.0);
}

/// The Lagrange observer position: all three properties, stable.
#[test]
fn lagrange_observer_holds_all_three_properties() {
    let observer = ObserverPosition {
        independent_standing: true,
        procedurally_distant: true,
        documentary_backing: true,
    };
    assert!(observer.is_lagrange());
    assert_eq!(observer.stability(), 3);
}
