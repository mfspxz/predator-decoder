//! Predator-decoder: EV-targeted intervention and three-body dyad dynamics.
//!
//! A general analytical framework implementing two doctrines:
//!
//! 1. **EV targeting.** The objective is not universal accuracy. It is expected
//!    value of intervention in the contexts where intervention has the highest
//!    marginal value:
//!    ```text
//!    EV(intervention) = P(victim | context) x harm_severity(context)
//!                       x (1 / available_resources(context))
//!    ```
//!    See [`ev`].
//!
//! 2. **Three-body doctrine.** A two-body abuser-victim system is stable for
//!    the abuser. Every abuser at scale has a validator (second body), and the
//!    validator's commitment is instrumental, not psychological — it holds
//!    only while net benefit exceeds net cost. Making the validator's true
//!    exposure visible flips the calculation, and once both parties must
//!    coordinate their stories, narrative slip becomes mathematically certain
//!    over operational timescales. Attention goes to junctions (edges), not
//!    nodes, ranked by fragility. See [`dyad`], [`coordination`],
//!    [`junction`], [`observer`].
//!
//! # Scope
//!
//! This crate is a general framework. It contains no personal data, no named
//! individuals, and no case material. Context names are generic categories
//! from the doctrine. It is an analytical tool, not legal advice and not a
//! substitute for human review.
//!
//! # Sources
//!
//! Implemented from the doctrine text supplied with the work order (May 7
//! "predator decoder ev targeting" and "three body doctrine" material). The
//! May 7 source documents were not found in the workspace or the Drive
//! inventory at build time, so the paste is the source of record; numeric
//! claims from the paste are reproduced as tests (see `tests/`).

mod organelle;

pub mod coordination;
pub mod dyad;
pub mod ev;
pub mod junction;
pub mod observer;

pub use coordination::{
    coordination_cost, coordination_events, expected_days_to_first_slip, p_at_least_one_slip,
    p_no_slip, p_no_slip_clustered,
};
pub use dyad::{Actor, Commitment, Dyad, DyadParams, DyadState, Role, ValidatorLedger};
pub use ev::{Context, HarmSeverity, Priority, ResourceScarcity};
pub use junction::{greedy_allocate, rank_by_fragility, Junction};
pub use observer::ObserverPosition;
