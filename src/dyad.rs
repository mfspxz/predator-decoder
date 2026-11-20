//! Three-body dyad dynamics: abuser-validator pairs and their states.
//!
//! Every abuser at scale has a validator — a partner, institution, or
//! associate providing social cover. The two have different commitments:
//!
//! - Abuser: commitment is **psychological** (compulsion, pattern-locked).
//!   It does not respond to cost.
//! - Validator: commitment is **instrumental** (reputation laundering, money,
//!   access, mutual protection). It holds only while net benefit exceeds net
//!   cost, so it defects the moment that flips.
//!
//! The dyad's state lives in `{coordinated, stressed, fractured}`:
//!
//! - **Coordinated**: the pair sustains a coherent story; validator net
//!   benefit is comfortable; coordination load is manageable.
//! - **Stressed**: a slip has occurred, the validator's margin is thin, or
//!   coordination load is high. The story still holds, barely.
//! - **Fractured**: the validator has defected (net benefit below zero) or
//!   slips have accumulated past the fracture threshold. The dyad can no
//!   longer coordinate.
//!
//! The key move is not attacking the validator — it is making the validator's
//! true exposure visible to them (information that already exists, just not
//! in their information bubble). The defection follows automatically.

use crate::coordination::{coordination_events, p_no_slip};

/// Role of an actor in the dyad model.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Role {
    Abuser,
    Validator,
}

/// What holds an actor in the dyad.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Commitment {
    /// Psychological compulsion; does not respond to cost.
    Psychological,
    /// Instrumental alliance; holds only while net benefit > net cost.
    Instrumental,
}

/// State of an abuser-validator dyad.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum DyadState {
    Coordinated,
    Stressed,
    Fractured,
}

/// An actor in the dyad model. Identifiers are opaque labels supplied by the
/// caller; this crate never attaches them to real people.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Actor {
    pub id: String,
    pub role: Role,
    pub commitment: Commitment,
}

impl Actor {
    /// Primary actor: psychological commitment.
    pub fn abuser(id: impl Into<String>) -> Self {
        Actor {
            id: id.into(),
            role: Role::Abuser,
            commitment: Commitment::Psychological,
        }
    }

    /// Validating actor: instrumental commitment.
    pub fn validator(id: impl Into<String>) -> Self {
        Actor {
            id: id.into(),
            role: Role::Validator,
            commitment: Commitment::Instrumental,
        }
    }
}

/// The validator's running cost-benefit ledger.
///
/// The validator underweights their own exposure because the abuser tells
/// them they are protected: `perceived_exposure` is what they believe,
/// `true_exposure` is what they actually carry. Until the true exposure is
/// made visible, decisions run on the perceived number.
#[derive(Debug, Clone, PartialEq)]
pub struct ValidatorLedger {
    /// What the validator gains from the alliance (money, access, cover).
    pub benefit: f64,
    /// Exposure the validator believes they carry.
    pub perceived_exposure: f64,
    /// Exposure the validator actually carries.
    pub true_exposure: f64,
    /// Whether the true exposure has been made visible to the validator.
    pub exposure_visible: bool,
}

impl ValidatorLedger {
    pub fn new(benefit: f64, perceived_exposure: f64, true_exposure: f64) -> Self {
        ValidatorLedger {
            benefit,
            perceived_exposure,
            true_exposure,
            exposure_visible: false,
        }
    }

    /// The exposure figure the validator is currently deciding on.
    pub fn effective_exposure(&self) -> f64 {
        if self.exposure_visible {
            self.true_exposure
        } else {
            self.perceived_exposure
        }
    }

    /// Current net benefit: benefit minus effective exposure.
    pub fn net_benefit(&self) -> f64 {
        self.benefit - self.effective_exposure()
    }

    /// Net benefit if the true exposure were revealed.
    pub fn net_benefit_if_revealed(&self) -> f64 {
        self.benefit - self.true_exposure
    }

    /// The gap between true and perceived exposure (floored at zero).
    /// This is the leverage: the larger the gap, the more the validator's
    /// calculation moves when the truth becomes visible.
    pub fn exposure_gap(&self) -> f64 {
        (self.true_exposure - self.perceived_exposure).max(0.0)
    }

    /// True when the validator's current net benefit is negative — the
    /// instrumental alliance no longer pays, so they defect.
    pub fn defects(&self) -> bool {
        self.net_benefit() < 0.0
    }

    /// True when revealing the true exposure would flip the validator to
    /// defection (currently holding, would defect if informed).
    pub fn flippable_by_reveal(&self) -> bool {
        !self.defects() && self.net_benefit_if_revealed() < 0.0
    }

    /// Make the true exposure visible to the validator. No attack — just
    /// information that already exists entering their information bubble.
    pub fn reveal_exposure(&mut self) {
        self.exposure_visible = true;
    }
}

/// Tunable thresholds for dyad state assessment.
#[derive(Debug, Clone, PartialEq)]
pub struct DyadParams {
    /// Slips at or above this count fracture the dyad.
    pub fracture_slips: u32,
    /// Net benefit below this fraction of benefit stresses the dyad.
    pub stress_margin: f64,
    /// Coordination events above this count stress the dyad.
    pub stress_load: u64,
}

impl Default for DyadParams {
    fn default() -> Self {
        DyadParams {
            fracture_slips: 3,
            stress_margin: 0.25,
            stress_load: 500,
        }
    }
}

/// An abuser-validator dyad under scrutiny.
#[derive(Debug, Clone)]
pub struct Dyad {
    pub primary: Actor,
    pub validator: Actor,
    pub ledger: ValidatorLedger,
    /// Distinct audiences the dyad must stay consistent across.
    pub audiences: u32,
    /// Days under scrutiny so far.
    pub days_under_scrutiny: u32,
    /// Narrative slips recorded so far.
    pub slips: u32,
    /// Per-event slip probability.
    pub p_slip: f64,
    pub params: DyadParams,
    state: DyadState,
}

impl Dyad {
    pub fn new(
        primary: Actor,
        validator: Actor,
        ledger: ValidatorLedger,
        audiences: u32,
        p_slip: f64,
    ) -> Self {
        let mut dyad = Dyad {
            primary,
            validator,
            ledger,
            audiences,
            days_under_scrutiny: 0,
            slips: 0,
            p_slip,
            params: DyadParams::default(),
            state: DyadState::Coordinated,
        };
        dyad.assess();
        dyad
    }

    pub fn with_params(mut self, params: DyadParams) -> Self {
        self.params = params;
        self.assess();
        self
    }

    pub fn state(&self) -> DyadState {
        self.state
    }

    /// Coordination events so far: N = 2 actors x days x audiences.
    pub fn coordination_events(&self) -> u64 {
        coordination_events(2, self.days_under_scrutiny, self.audiences)
    }

    /// P(no slip) over the scrutiny so far.
    pub fn p_no_slip(&self) -> f64 {
        p_no_slip(self.p_slip, 2, self.days_under_scrutiny, self.audiences)
    }

    /// Record one narrative slip (a contradiction between the two actors'
    /// stories) and re-assess.
    pub fn record_slip(&mut self) {
        self.slips += 1;
        self.assess();
    }

    /// Advance the scrutiny clock and re-assess.
    pub fn advance_days(&mut self, days: u32) {
        self.days_under_scrutiny += days;
        self.assess();
    }

    /// Reveal the validator's true exposure and re-assess.
    pub fn reveal_validator_exposure(&mut self) {
        self.ledger.reveal_exposure();
        self.assess();
    }

    /// Recompute the dyad state from current inputs.
    ///
    /// - Fractured: the validator defects, or slips reach the fracture
    ///   threshold.
    /// - Stressed: at least one slip, validator net benefit below the stress
    ///   margin, or coordination load above the stress threshold.
    /// - Coordinated: otherwise.
    pub fn assess(&mut self) {
        self.state = if self.ledger.defects() || self.slips >= self.params.fracture_slips {
            DyadState::Fractured
        } else if self.slips >= 1
            || self.ledger.net_benefit() < self.params.stress_margin * self.ledger.benefit
            || self.coordination_events() > self.params.stress_load
        {
            DyadState::Stressed
        } else {
            DyadState::Coordinated
        };
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn healthy_dyad() -> Dyad {
        // Benefit 100, perceived exposure 20, true exposure 120, not yet
        // visible: net +80 on perceived numbers, would be -20 if revealed.
        Dyad::new(
            Actor::abuser("primary"),
            Actor::validator("validator"),
            ValidatorLedger::new(100.0, 20.0, 120.0),
            2,
            0.01,
        )
    }

    #[test]
    fn new_dyad_starts_coordinated() {
        let dyad = healthy_dyad();
        assert_eq!(dyad.state(), DyadState::Coordinated);
        assert_eq!(dyad.slips, 0);
        assert_eq!(dyad.coordination_events(), 0);
    }

    #[test]
    fn validator_defection_is_instrumental() {
        let mut ledger = ValidatorLedger::new(100.0, 20.0, 120.0);
        assert!(!ledger.defects());
        assert!(ledger.flippable_by_reveal());
        assert!((ledger.exposure_gap() - 100.0).abs() < 1e-9);
        ledger.reveal_exposure();
        assert!(ledger.defects());
        assert!((ledger.net_benefit() - (-20.0)).abs() < 1e-9);
    }

    #[test]
    fn reveal_without_gap_changes_nothing() {
        // Validator already prices exposure correctly: reveal is a no-op.
        let mut ledger = ValidatorLedger::new(100.0, 120.0, 120.0);
        assert!(ledger.defects()); // already net-negative on true numbers
        ledger.reveal_exposure();
        assert!(ledger.defects());
        assert!(!ledger.flippable_by_reveal());
    }

    #[test]
    fn one_slip_stresses_the_dyad() {
        let mut dyad = healthy_dyad();
        dyad.record_slip();
        assert_eq!(dyad.state(), DyadState::Stressed);
    }

    #[test]
    fn three_slips_fracture_the_dyad() {
        let mut dyad = healthy_dyad();
        dyad.record_slip();
        dyad.record_slip();
        assert_eq!(dyad.state(), DyadState::Stressed);
        dyad.record_slip();
        assert_eq!(dyad.state(), DyadState::Fractured);
    }

    #[test]
    fn revealing_exposure_fractures_via_defection() {
        let mut dyad = healthy_dyad();
        assert_eq!(dyad.state(), DyadState::Coordinated);
        dyad.reveal_validator_exposure();
        assert_eq!(dyad.state(), DyadState::Fractured);
        assert!(dyad.ledger.defects());
    }

    #[test]
    fn coordination_load_stresses_the_dyad() {
        let mut dyad = healthy_dyad();
        // 2 actors x 200 days x 2 audiences = 800 events > 500 stress load.
        dyad.advance_days(200);
        assert_eq!(dyad.coordination_events(), 800);
        assert_eq!(dyad.state(), DyadState::Stressed);
        // And P(no slip) has collapsed over that span.
        assert!(dyad.p_no_slip() < 0.001);
    }

    #[test]
    fn thin_validator_margin_stresses_the_dyad() {
        // Net benefit 10 on benefit 100: below the 25% stress margin.
        let dyad = Dyad::new(
            Actor::abuser("primary"),
            Actor::validator("validator"),
            ValidatorLedger::new(100.0, 90.0, 95.0),
            1,
            0.01,
        );
        assert_eq!(dyad.state(), DyadState::Stressed);
    }

    #[test]
    fn abuser_commitment_is_psychological_validator_is_instrumental() {
        assert_eq!(Actor::abuser("x").commitment, Commitment::Psychological);
        assert_eq!(Actor::validator("y").commitment, Commitment::Instrumental);
    }
}
