//! `/soulsweep now` and `/soulsweep limits`: at once, in every world.

use std::sync::Arc;

use soulshale_plugin::Invocation;
use soulshale_plugin::prelude::*;

use super::{answer, asker, label};
use crate::SoulSweep;
use crate::logic::text::Arg;
use crate::messages::Tone;
use crate::state::{State, Work, rules_of};
use crate::sweep::job::Finish;
use crate::sweep::{manual, ticker};

/// Sweeps every world, also without a timer, and starts the countdowns over. A world whose own
/// table says `sweep = false` is left alone.
pub fn sweep(plugin: &SoulSweep, _: &Ctx<'_>, inv: &Invocation<'_>) -> Result<i32> {
    let state = &plugin.state;
    let asker = asker(inv);
    let settings = state.settings();
    if settings.unreadable {
        unreadable(state, asker);
        return Ok(0);
    }
    let mut open = false;
    for (delay, world) in (0u64..).zip(World::all()?) {
        let rules = rules_of(&settings, world);
        if !rules.may_sweep {
            continue;
        }
        open = true;
        let Some(busy) = state.claim(world, Work::Sweep) else {
            answer(state, asker, "soulsweep.busy", &[label(world)], Tone::Error);
            continue;
        };
        let shared = Arc::clone(state);
        let finish: Finish = Box::new(move |_, world, tally| {
            if tally.stacks == 0 {
                let args = [label(world)];
                answer(&shared, asker, "soulsweep.now.none", &args, Tone::Normal);
            } else {
                let args = [
                    label(world),
                    Arg::Value(tally.items.to_string()),
                    Arg::Value(tally.stacks.to_string()),
                ];
                answer(&shared, asker, "soulsweep.now.done", &args, Tone::Normal);
            }
            Ok(())
        });
        // The asker reads the answer and needs no announcement on top.
        let started = manual::sweep(state, busy, rules.interval, delay, asker, false, finish);
        report_start(world, started);
    }
    if !open {
        answer(state, asker, "soulsweep.now.no_world", &[], Tone::Error);
    }
    Ok(1)
}

pub fn limits(plugin: &SoulSweep, _: &Ctx<'_>, inv: &Invocation<'_>) -> Result<i32> {
    let state = &plugin.state;
    let asker = asker(inv);
    let settings = state.settings();
    if settings.unreadable {
        unreadable(state, asker);
        return Ok(0);
    }
    let worlds: Vec<World> = World::all()?
        .into_iter()
        .filter(|&world| rules_of(&settings, world).has_limits())
        .collect();
    if worlds.is_empty() {
        answer(state, asker, "soulsweep.limits.unset", &[], Tone::Error);
        return Ok(0);
    }
    for (delay, world) in (0u64..).zip(worlds) {
        let Some(busy) = state.claim(world, Work::Limits) else {
            answer(state, asker, "soulsweep.busy", &[label(world)], Tone::Error);
            continue;
        };
        let shared = Arc::clone(state);
        let finish: Finish = Box::new(move |_, world, tally| {
            if tally.mobs == 0 && tally.items == 0 {
                let args = [label(world)];
                answer(&shared, asker, "soulsweep.limits.none", &args, Tone::Normal);
            } else {
                let args = [
                    label(world),
                    Arg::Value(tally.mobs.to_string()),
                    Arg::Value(tally.items.to_string()),
                ];
                answer(&shared, asker, "soulsweep.limits.done", &args, Tone::Normal);
            }
            Ok(())
        });
        report_start(world, manual::limits(state, busy, delay, false, finish));
    }
    Ok(1)
}

fn unreadable(state: &State, asker: Option<Uuid>) {
    answer(state, asker, "soulsweep.unreadable", &[], Tone::Error);
}

/// A world that cannot be started, for example while it unloads, does not stop the others.
fn report_start(world: World, started: Result<()>) {
    if let Err(e) = started {
        soulshale_plugin::warn!("could not start in {}: {e}", ticker::name(world));
    }
}
