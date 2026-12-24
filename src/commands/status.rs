//! `/soulsweep status`: what happens next and what has happened.

use std::sync::atomic::Ordering;

use soulshale_plugin::Invocation;
use soulshale_plugin::prelude::*;

use super::{answer, asker, detail, label};
use crate::SoulSweep;
use crate::logic::text::{Arg, clock};
use crate::messages::Tone;
use crate::state::rules_of;

pub fn status(plugin: &SoulSweep, inv: &Invocation<'_>) -> Result<i32> {
    let state = &plugin.state;
    let asker = asker(inv);
    let settings = state.settings();
    answer(state, asker, "soulsweep.status.header", &[], Tone::Normal);
    for world in World::all()? {
        let rules = rules_of(&settings, world);
        let left = state.with_timers(|timers| timers.get(&world).map(|t| t.sweep.remaining()));
        match left.filter(|_| rules.sweep) {
            Some(left) => {
                let args = [label(world), Arg::Value(clock(left))];
                detail(state, asker, "soulsweep.status.next", &args);
            }
            None => detail(state, asker, "soulsweep.status.off", &[label(world)]),
        }
    }
    let totals = [&state.totals.items, &state.totals.mobs]
        .map(|total| Arg::Value(total.load(Ordering::Relaxed).to_string()));
    detail(state, asker, "soulsweep.status.total", &totals);
    Ok(1)
}
