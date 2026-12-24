//! `/soulsweep now` and `/soulsweep limits`: at once, in every world.

use std::sync::Arc;

use soulshale_plugin::Invocation;
use soulshale_plugin::prelude::*;

use super::{answer, asker, label};
use crate::SoulSweep;
use crate::logic::text::Arg;
use crate::messages::Tone;
use crate::state::{State, rules_of};
use crate::sweep::job::Finish;
use crate::sweep::{plan, ticker};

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
        let interval = rules.interval;
        state.with_timers(|timers| {
            if let Some(timer) = timers.get_mut(&world) {
                timer.sweep.restart(interval);
            }
        });
        // The countdown's bars are over.
        drop(state.take_bars(world));
        // The asker reads the answer and needs no announcement on top.
        let announce = ticker::announce(state, false, asker);
        let shared = Arc::clone(state);
        let finish: Finish = Box::new(move |ctx, world, tally| {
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
            announce(ctx, world, tally)
        });
        report_start(
            state,
            asker,
            world,
            plan::sweep(state, world, delay, finish),
        );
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
        .filter(|&world| {
            let rules = rules_of(&settings, world);
            rules.may_limit && (rules.items_per_chunk > 0 || !rules.mobs.is_empty())
        })
        .collect();
    if worlds.is_empty() {
        answer(state, asker, "soulsweep.limits.unset", &[], Tone::Error);
        return Ok(0);
    }
    for (delay, world) in (0u64..).zip(worlds) {
        let report = ticker::report_limits(false);
        let shared = Arc::clone(state);
        let finish: Finish = Box::new(move |ctx, world, tally| {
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
            report(ctx, world, tally)
        });
        report_start(
            state,
            asker,
            world,
            plan::limits(state, world, delay, finish),
        );
    }
    Ok(1)
}

fn unreadable(state: &State, asker: Option<Uuid>) {
    answer(state, asker, "soulsweep.unreadable", &[], Tone::Error);
}

/// A world that cannot be started, for example while it unloads, does not stop the others.
fn report_start(state: &State, asker: Option<Uuid>, world: World, started: Result<bool>) {
    match started {
        Ok(true) => {}
        Ok(false) => answer(state, asker, "soulsweep.busy", &[label(world)], Tone::Error),
        Err(e) => soulshale_plugin::warn!("could not start in {}: {e}", ticker::name(world)),
    }
}
