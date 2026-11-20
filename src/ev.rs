//! EV-targeted intervention.
//!
//! Objective function:
//! ```text
//! EV(intervention) = P(victim | context) x harm_severity(context)
//!                    x (1 / available_resources(context))
//! ```
//!
//! Three terms: the base rate in context, the severity of the harm, and the
//! scarcity of the victim's alternatives. The product reorders the priority
//! list dramatically versus accuracy alone: contexts where victims have
//! options score low even when the base rate is decent, because the marginal
//! value of intervention there is small.
//!
//! # Scales (explicit modeling choices)
//!
//! The doctrine gives ordinal labels. This module maps them to numbers:
//!
//! - Harm severity: low = 1, moderate = 2, high = 3, very high = 4,
//!   catastrophic = 5.
//! - Resource availability (0..1, the inverse of scarcity): total scarcity =
//!   0.05, very high = 0.10, high = 0.25, medium-high = 0.40, low = 0.80,
//!   very low = 0.95. The EV term is `1 / availability`.
//! - P(victim | context) is a range; the point EV uses the midpoint and
//!   [`Context::ev_range`] gives the bounds.
//!
//! Priority bands are derived from the midpoint EV, with thresholds chosen
//! so the computed bands reproduce the doctrine's table exactly (proven by
//! [`Context::priority`] tests): highest >= 20, high >= 5, medium-low >=
//! 1.25, low >= 0.5, near-zero < 0.5.

/// The eight deployment contexts from the doctrine table.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Context {
    /// P 0.85-0.95, harm very high (lifelong), scarcity very high.
    FamilyScapegoat,
    /// P 0.80-0.92, harm high, scarcity high.
    CapturedPeerGroup,
    /// P 0.85-0.95, harm very high, scarcity very high.
    CultOrSpiritualCommunity,
    /// P 0.70-0.85, harm high, scarcity medium-high.
    WhisperNetwork,
    /// P 0.55-0.70, harm moderate, scarcity low.
    OpenFriendGroup,
    /// P 0.30-0.50, harm moderate, scarcity low. Explicitly excluded.
    WorkplacePostHr,
    /// P 0.15-0.35, harm low, scarcity very low. Explicitly excluded.
    PublicTakedown,
    /// P 0.95-0.99, harm catastrophic, scarcity total.
    WitchTrial,
}

/// Ordinal harm severity, mapped to 1..=5.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum HarmSeverity {
    Low,
    Moderate,
    High,
    VeryHigh,
    Catastrophic,
}

impl HarmSeverity {
    /// Numeric weight: low = 1, moderate = 2, high = 3, very high = 4,
    /// catastrophic = 5.
    pub fn value(self) -> f64 {
        match self {
            HarmSeverity::Low => 1.0,
            HarmSeverity::Moderate => 2.0,
            HarmSeverity::High => 3.0,
            HarmSeverity::VeryHigh => 4.0,
            HarmSeverity::Catastrophic => 5.0,
        }
    }
}

/// Ordinal resource scarcity for the victim (the inverse of available
/// resources / recourse).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum ResourceScarcity {
    /// No recourse at all.
    Total,
    VeryHigh,
    High,
    MediumHigh,
    Low,
    VeryLow,
}

impl ResourceScarcity {
    /// Available resources as a fraction in (0, 1]. Lower availability means
    /// a larger EV multiplier.
    pub fn availability(self) -> f64 {
        match self {
            ResourceScarcity::Total => 0.05,
            ResourceScarcity::VeryHigh => 0.10,
            ResourceScarcity::High => 0.25,
            ResourceScarcity::MediumHigh => 0.40,
            ResourceScarcity::Low => 0.80,
            ResourceScarcity::VeryLow => 0.95,
        }
    }

    /// The `1 / available_resources` term of the EV formula.
    pub fn scarcity_multiplier(self) -> f64 {
        1.0 / self.availability()
    }
}

/// EV-weighted intervention priority band, derived from the midpoint EV.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Priority {
    NearZero,
    Low,
    MediumLow,
    High,
    Highest,
}

impl Priority {
    /// Band thresholds on midpoint EV: highest >= 20, high >= 5,
    /// medium-low >= 1.25, low >= 0.5, near-zero < 0.5.
    pub fn from_ev(ev: f64) -> Self {
        if ev >= 20.0 {
            Priority::Highest
        } else if ev >= 5.0 {
            Priority::High
        } else if ev >= 1.25 {
            Priority::MediumLow
        } else if ev >= 0.5 {
            Priority::Low
        } else {
            Priority::NearZero
        }
    }
}

/// Domain-conditional claim for the deployment regime: in the contexts where
/// a decoder system would actually be deployed, P(victim | denounced AND
/// seeking help AND no alternatives) is 0.85-0.95. This is a property of the
/// selected regime, not a universal base rate.
pub const DEPLOYMENT_P_RANGE: (f64, f64) = (0.85, 0.95);

impl Context {
    /// All eight contexts in table order.
    pub fn all() -> [Context; 8] {
        [
            Context::FamilyScapegoat,
            Context::CapturedPeerGroup,
            Context::CultOrSpiritualCommunity,
            Context::WhisperNetwork,
            Context::OpenFriendGroup,
            Context::WorkplacePostHr,
            Context::PublicTakedown,
            Context::WitchTrial,
        ]
    }

    /// Stable slug for the context (inverse of `from_slug`).
    pub fn slug(self) -> &'static str {
        match self {
            Context::FamilyScapegoat => "family_scapegoat",
            Context::CapturedPeerGroup => "captured_peer_group",
            Context::CultOrSpiritualCommunity => "cult_or_spiritual_community",
            Context::WhisperNetwork => "whisper_network",
            Context::OpenFriendGroup => "open_friend_group",
            Context::WorkplacePostHr => "workplace_post_hr",
            Context::PublicTakedown => "public_takedown",
            Context::WitchTrial => "witch_trial",
        }
    }

    /// Human-readable name of the context.
    pub fn name(self) -> &'static str {
        match self {
            Context::FamilyScapegoat => "Family scapegoat",
            Context::CapturedPeerGroup => "Captured peer group",
            Context::CultOrSpiritualCommunity => "Cult / spiritual community",
            Context::WhisperNetwork => "Whisper network in subcultures",
            Context::OpenFriendGroup => "Open friend group",
            Context::WorkplacePostHr => "Workplace post-HR",
            Context::PublicTakedown => "Public takedown of powerful figure",
            Context::WitchTrial => "Witch-trial / moral-panic",
        }
    }

    /// P(victim | context) as a (low, high) range from the doctrine table.
    pub fn p_victim_range(self) -> (f64, f64) {
        match self {
            Context::FamilyScapegoat => (0.85, 0.95),
            Context::CapturedPeerGroup => (0.80, 0.92),
            Context::CultOrSpiritualCommunity => (0.85, 0.95),
            Context::WhisperNetwork => (0.70, 0.85),
            Context::OpenFriendGroup => (0.55, 0.70),
            Context::WorkplacePostHr => (0.30, 0.50),
            Context::PublicTakedown => (0.15, 0.35),
            Context::WitchTrial => (0.95, 0.99),
        }
    }

    /// Midpoint of the P(victim | context) range.
    pub fn p_victim_mid(self) -> f64 {
        let (lo, hi) = self.p_victim_range();
        (lo + hi) / 2.0
    }

    /// Harm severity for the context.
    pub fn harm(self) -> HarmSeverity {
        match self {
            Context::FamilyScapegoat => HarmSeverity::VeryHigh,
            Context::CapturedPeerGroup => HarmSeverity::High,
            Context::CultOrSpiritualCommunity => HarmSeverity::VeryHigh,
            Context::WhisperNetwork => HarmSeverity::High,
            Context::OpenFriendGroup => HarmSeverity::Moderate,
            Context::WorkplacePostHr => HarmSeverity::Moderate,
            Context::PublicTakedown => HarmSeverity::Low,
            Context::WitchTrial => HarmSeverity::Catastrophic,
        }
    }

    /// Resource scarcity for the victim in this context.
    pub fn scarcity(self) -> ResourceScarcity {
        match self {
            Context::FamilyScapegoat => ResourceScarcity::VeryHigh,
            Context::CapturedPeerGroup => ResourceScarcity::High,
            Context::CultOrSpiritualCommunity => ResourceScarcity::VeryHigh,
            Context::WhisperNetwork => ResourceScarcity::MediumHigh,
            Context::OpenFriendGroup => ResourceScarcity::Low,
            Context::WorkplacePostHr => ResourceScarcity::Low,
            Context::PublicTakedown => ResourceScarcity::VeryLow,
            Context::WitchTrial => ResourceScarcity::Total,
        }
    }

    /// EV(intervention) at the midpoint of the P range.
    pub fn ev(self) -> f64 {
        self.p_victim_mid() * self.harm().value() * self.scarcity().scarcity_multiplier()
    }

    /// EV(intervention) at the low and high ends of the P range.
    pub fn ev_range(self) -> (f64, f64) {
        let (lo, hi) = self.p_victim_range();
        let rest = self.harm().value() * self.scarcity().scarcity_multiplier();
        (lo * rest, hi * rest)
    }

    /// EV-weighted priority band, derived from the midpoint EV.
    pub fn priority(self) -> Priority {
        Priority::from_ev(self.ev())
    }

    /// EV-weighted priority band from the LOW end of the EV range
    /// (fail-closed: the band holds even at the pessimistic end of the
    /// P(victim) range). Proven by test to match `priority()` for all 8
    /// contexts — the doctrine bands are robust to interval uncertainty,
    /// not midpoint artifacts.
    pub fn priority_conservative(self) -> Priority {
        Priority::from_ev(self.ev_range().0)
    }

    /// Priority band at each end of the EV range. When both ends agree,
    /// the band is stable across the whole P(victim) interval. Only
    /// WorkplacePostHr straddles a boundary (Low..MediumLow) — every other
    /// context's band is interval-stable.
    pub fn priority_range(self) -> (Priority, Priority) {
        let (lo, hi) = self.ev_range();
        (Priority::from_ev(lo), Priority::from_ev(hi))
    }

    /// Parse a context from a slug ("family_scapegoat") or display name
    /// ("Family scapegoat"). Case-insensitive; None on no match.
    pub fn from_slug(s: &str) -> Option<Context> {
        // Normalize: lowercase, every non-alphanumeric run becomes one '_',
        // no leading/trailing '_'. So "Witch-trial / moral-panic" and
        // "witch_trial__moral_panic" both become "witch_trial_moral_panic".
        let mut norm = String::new();
        let mut last_underscore = true;
        for c in s.trim().to_lowercase().chars() {
            if c.is_alphanumeric() {
                norm.push(c);
                last_underscore = false;
            } else if !last_underscore {
                norm.push('_');
                last_underscore = true;
            }
        }
        if norm.ends_with('_') {
            norm.pop();
        }
        match norm.as_str() {
            "family_scapegoat" => Some(Context::FamilyScapegoat),
            "captured_peer_group" => Some(Context::CapturedPeerGroup),
            "cult_or_spiritual_community" | "cult_spiritual_community" | "cult" => {
                Some(Context::CultOrSpiritualCommunity)
            }
            "whisper_network" | "whisper_network_in_subcultures" => {
                Some(Context::WhisperNetwork)
            }
            "open_friend_group" => Some(Context::OpenFriendGroup),
            "workplace_post_hr" | "workplace" => Some(Context::WorkplacePostHr),
            "public_takedown" | "public_takedown_of_powerful_figure" => {
                Some(Context::PublicTakedown)
            }
            "witch_trial" | "witch_trial_moral_panic" => Some(Context::WitchTrial),
            _ => None,
        }
    }

    /// True when the decoder is built for this context: priority Highest or
    /// High. The deployable set is family scapegoats, captured peer groups,
    /// cult / spiritual communities, whisper-network exiles, and
    /// witch-trial / moral-panic contexts (highest EV in the table).
    pub fn deployable(self) -> bool {
        matches!(self.priority(), Priority::Highest | Priority::High)
    }

    /// True for the domains the doctrine explicitly eliminates from the build
    /// so they do not dilute it: workplace post-HR and public takedowns of
    /// powerful figures.
    pub fn excluded_from_build(self) -> bool {
        matches!(self, Context::WorkplacePostHr | Context::PublicTakedown)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn close(a: f64, b: f64) -> bool {
        (a - b).abs() < 1e-9
    }

    #[test]
    fn midpoint_evs_match_hand_computation() {
        assert!(close(Context::FamilyScapegoat.ev(), 36.0));
        assert!(close(Context::CapturedPeerGroup.ev(), 10.32));
        assert!(close(Context::CultOrSpiritualCommunity.ev(), 36.0));
        assert!(close(Context::WhisperNetwork.ev(), 5.8125));
        assert!(close(Context::OpenFriendGroup.ev(), 1.5625));
        assert!(close(Context::WorkplacePostHr.ev(), 1.0));
        assert!(close(Context::PublicTakedown.ev(), 0.25 / 0.95));
        assert!(close(Context::WitchTrial.ev(), 97.0));
    }

    #[test]
    fn derived_priorities_match_doctrine_table() {
        assert_eq!(Context::FamilyScapegoat.priority(), Priority::Highest);
        assert_eq!(Context::CapturedPeerGroup.priority(), Priority::High);
        assert_eq!(Context::CultOrSpiritualCommunity.priority(), Priority::Highest);
        assert_eq!(Context::WhisperNetwork.priority(), Priority::High);
        assert_eq!(Context::OpenFriendGroup.priority(), Priority::MediumLow);
        assert_eq!(Context::WorkplacePostHr.priority(), Priority::Low);
        assert_eq!(Context::PublicTakedown.priority(), Priority::NearZero);
        assert_eq!(Context::WitchTrial.priority(), Priority::Highest);
    }

    #[test]
    fn ev_ordering_matches_table() {
        // The product reorders the list: witch-trial > family = cult >
        // captured peer > whisper > open friend > workplace > public takedown.
        let ev = |c: Context| c.ev();
        assert!(ev(Context::WitchTrial) > ev(Context::FamilyScapegoat));
        assert!(close(
            ev(Context::FamilyScapegoat),
            ev(Context::CultOrSpiritualCommunity)
        ));
        assert!(ev(Context::FamilyScapegoat) > ev(Context::CapturedPeerGroup));
        assert!(ev(Context::CapturedPeerGroup) > ev(Context::WhisperNetwork));
        assert!(ev(Context::WhisperNetwork) > ev(Context::OpenFriendGroup));
        assert!(ev(Context::OpenFriendGroup) > ev(Context::WorkplacePostHr));
        assert!(ev(Context::WorkplacePostHr) > ev(Context::PublicTakedown));
    }

    #[test]
    fn ev_range_contains_midpoint() {
        for ctx in Context::all() {
            let (lo, hi) = ctx.ev_range();
            assert!(lo <= ctx.ev() && ctx.ev() <= hi);
            assert!(lo < hi);
        }
    }

    #[test]
    fn deployable_set_is_the_high_ev_contexts() {
        let deployable: Vec<Context> = Context::all()
            .into_iter()
            .filter(|c| c.deployable())
            .collect();
        assert_eq!(
            deployable,
            vec![
                Context::FamilyScapegoat,
                Context::CapturedPeerGroup,
                Context::CultOrSpiritualCommunity,
                Context::WhisperNetwork,
                Context::WitchTrial,
            ]
        );
    }

    #[test]
    fn conservative_banding_matches_midpoint_banding() {
        // The doctrine bands do not depend on midpoints: banding from the
        // pessimistic end of the EV range reproduces all 8 bands.
        for ctx in Context::all() {
            assert_eq!(
                ctx.priority_conservative(),
                ctx.priority(),
                "{}: conservative {:?} != midpoint {:?}",
                ctx.name(),
                ctx.priority_conservative(),
                ctx.priority()
            );
        }
    }

    #[test]
    fn priority_range_stable_except_workplace() {
        // 7 of 8 contexts hold one band across the whole P interval.
        // Workplace straddles Low/MediumLow — the only band sensitive to
        // where P falls in its range.
        for ctx in Context::all() {
            let (lo, hi) = ctx.priority_range();
            if ctx == Context::WorkplacePostHr {
                assert_eq!((lo, hi), (Priority::Low, Priority::MediumLow));
            } else {
                assert_eq!(lo, hi, "{}: band straddles {:?}", ctx.name(), (lo, hi));
            }
        }
    }

    #[test]
    fn from_slug_parses_slugs_and_display_names() {
        assert_eq!(
            Context::from_slug("family_scapegoat"),
            Some(Context::FamilyScapegoat)
        );
        assert_eq!(
            Context::from_slug("Family scapegoat"),
            Some(Context::FamilyScapegoat)
        );
        assert_eq!(
            Context::from_slug("witch-trial / moral-panic"),
            Some(Context::WitchTrial)
        );
        assert_eq!(Context::from_slug("nope"), None);
    }

    #[test]
    fn excluded_domains_are_workplace_and_public_takedown() {
        assert!(Context::WorkplacePostHr.excluded_from_build());
        assert!(Context::PublicTakedown.excluded_from_build());
        for ctx in Context::all() {
            if ctx.deployable() {
                assert!(!ctx.excluded_from_build());
            }
        }
    }
}
