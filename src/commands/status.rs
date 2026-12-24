//! `/soulsweep status`: what happens next and what has happened.

use std::sync::atomic::Ordering;

use soulshale_plugin::prelude::*;
use soulshale_plugin::{Invocation, TextColor};

use super::{answer, asker, world_name};
use crate::SoulSweep;
use crate::logic::text::clock;
use crate::state::rules_of;

pub fn status(plugin: &SoulSweep, inv: &Invocation<'_>) -> Result<i32> {
    let state = &plugin.state;
    let asker = asker(inv);
    let settings = state.settings();
    for world in World::all()? {
        let rules = rules_of(&settings, world);
        let left = state.with_timers(|timers| timers.get(&world).map(|t| t.sweep.remaining()));
        match left.filter(|_| rules.sweep) {
            Some(left) => answer(
                asker,
                "soulsweep.status.next",
                "%s: next sweep in %s",
                &[world_name(world), clock(left)],
                TextColor::GRAY,
            ),
            None => answer(
                asker,
                "soulsweep.status.off",
                "%s: no timed sweeps",
                &[world_name(world)],
                TextColor::GRAY,
            ),
        }
    }
    let totals = [
        state.totals.items.load(Ordering::Relaxed).to_string(),
        state.totals.mobs.load(Ordering::Relaxed).to_string(),
    ];
    answer(
        asker,
        "soulsweep.status.total",
        "Removed since the start: %s items, %s mobs",
        &totals,
        TextColor::GRAY,
    );
    Ok(1)
}
