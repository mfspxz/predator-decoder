//! Print the 8-context EV table from the doctrine.
//!
//! Run with: `cargo run --example ev_table`

use predator_decoder::Context;

fn main() {
    println!(
        "{:<38} {:>11} {:>6} {:>10} {:>8}  {:<11} {}",
        "Context", "P(victim)", "Harm", "1/Resources", "EV", "Priority", "Deploy?"
    );
    for ctx in Context::all() {
        let (lo, hi) = ctx.p_victim_range();
        println!(
            "{:<38} {:>4.2}-{:<5.2} {:>6.0} {:>10.2} {:>8.2}  {:<11?} {}",
            ctx.name(),
            lo,
            hi,
            ctx.harm().value(),
            ctx.scarcity().scarcity_multiplier(),
            ctx.ev(),
            ctx.priority(),
            if ctx.deployable() { "yes" } else { "no" },
        );
    }
}
