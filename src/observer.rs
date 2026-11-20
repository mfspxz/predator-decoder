//! The Lagrange observer position.
//!
//! In a three-body gravitational system, the L4/L5 Lagrange points are
//! positions where a small body sits in stable equilibrium relative to the
//! two larger ones — far enough from both that neither's gravity dominates,
//! close enough that presence is felt as a perturbation. Trojan asteroids
//! hold L4/L5 of Jupiter and the Sun for billions of years.
//!
//! The observer's optimal position in an abuser-validator system is the
//! social Lagrange point, defined by three properties:
//!
//! 1. **Independent standing**: their own filing, complaint, or evidence
//!    chain — not derivative of either party.
//! 2. **Procedural distance**: they do not share the parties' social
//!    network, venues, or audiences.
//! 3. **Documentary backing**: an evidence chain independent of both parties
//!    (dated archive, predictions log, registry pulls, records returns).
//!
//! From L4/L5 the observer perturbs the system without being torn apart by
//! it: the two main bodies burn coordination cost while the observer
//! harvests the resulting contradictions.

/// An observer's position relative to a dyad under scrutiny.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct ObserverPosition {
    /// Own independent standing (filing, complaint, evidence chain).
    pub independent_standing: bool,
    /// Procedurally distant (no shared network, venues, audiences).
    pub procedurally_distant: bool,
    /// Documentary backing independent of both parties.
    pub documentary_backing: bool,
}

impl ObserverPosition {
    /// All three Lagrange properties present.
    pub fn is_lagrange(&self) -> bool {
        self.independent_standing && self.procedurally_distant && self.documentary_backing
    }

    /// Stability score: how many of the three properties hold (0..=3).
    pub fn stability(&self) -> u8 {
        self.independent_standing as u8
            + self.procedurally_distant as u8
            + self.documentary_backing as u8
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lagrange_requires_all_three_properties() {
        let full = ObserverPosition {
            independent_standing: true,
            procedurally_distant: true,
            documentary_backing: true,
        };
        assert!(full.is_lagrange());
        assert_eq!(full.stability(), 3);

        for (standing, distant, backing) in [
            (false, true, true),
            (true, false, true),
            (true, true, false),
            (false, false, false),
        ] {
            let pos = ObserverPosition {
                independent_standing: standing,
                procedurally_distant: distant,
                documentary_backing: backing,
            };
            assert!(!pos.is_lagrange());
        }
    }

    #[test]
    fn stability_counts_properties() {
        let pos = ObserverPosition {
            independent_standing: true,
            procedurally_distant: false,
            documentary_backing: true,
        };
        assert_eq!(pos.stability(), 2);
    }
}
