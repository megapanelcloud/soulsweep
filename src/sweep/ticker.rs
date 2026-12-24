//! The countdowns: once a second on the server-wide owner. The work itself runs on each world's
//! own thread, started a few ticks apart so that no tick carries them all.

use std::collections::HashMap;
use std::sync::Arc;
use std::sync::atomic::Ordering;

use soulshale_plugin::abi::Str;
use soulshale_plugin::prelude::*;

use super::notify::{self, Notice};
use super::plan;
use crate::config::Rules;
use crate::logic::timer::{Countdown, Due};
use crate::state::{State, Timers, rules_of};

const SECOND: u64 = 20;
/// Ticks between the starts of two worlds' work.
const STAGGER: u64 = 5;

pub fn start(state: &Arc<State>) -> Result<()> {
    let state = Arc::clone(state);
    scheduler::every(Owner::Global, SECOND, SECOND, move |_| second(&state))?;
    Ok(())
}

fn second(state: &Arc<State>) -> Result<()> {
    let settings = state.settings();
    let worlds: Vec<(World, Rules)> = World::all()?
        .into_iter()
        .map(|world| (world, rules_of(&settings, world)))
        .collect();
    let limit_interval = settings.limits.interval_seconds;
    let due = state.with_timers(|timers| tick(timers, &worlds, limit_interval));
    for (delay, (world, sweep, limits)) in (0u64..).zip(due) {
        // A world that cannot be started, for example while it unloads, does not stop the others.
        if let Err(e) = start_due(state, world, delay * STAGGER, sweep, limits) {
            soulshale_plugin::warn!("could not start in {}: {e}", name(world));
        }
    }
    Ok(())
}

fn start_due(state: &Arc<State>, world: World, delay: u64, sweep: Due, limits: Due) -> Result<()> {
    match sweep {
        Due::Warning(seconds) => {
            let state = Arc::clone(state);
            scheduler::run_on(Owner::World(world.0), 0, move |ctx| {
                notify::world(ctx, &state, world, Notice::Warning(seconds))
            })?;
        }
        Due::Now => {
            plan::sweep(state, world, delay, announce(state, true))?;
        }
        Due::Nothing => {}
    }
    if limits == Due::Now {
        plan::limits(state, world, delay, report_limits(true))?;
    }
    Ok(())
}

/// Counts every world down by one second and forgets the worlds that are gone.
fn tick(
    timers: &mut HashMap<World, Timers>,
    worlds: &[(World, Rules)],
    limit_interval: u64,
) -> Vec<(World, Due, Due)> {
    timers.retain(|world, _| worlds.iter().any(|(w, _)| w == world));
    worlds
        .iter()
        .map(|(world, rules)| {
            let timer = timers.entry(*world).or_insert_with(|| Timers {
                sweeps: rules.sweep,
                sweep: Countdown::new(rules.interval),
                limits: Countdown::new(limit_interval),
            });
            timer.sweeps = rules.sweep;
            let sweep = if rules.sweep {
                timer.sweep.tick(rules.interval, &rules.warnings)
            } else {
                Due::Nothing
            };
            let limits = if rules.limits {
                timer.limits.tick(limit_interval, &[])
            } else {
                Due::Nothing
            };
            (*world, sweep, limits)
        })
        .collect()
}

/// What happens after a timed sweep, and after one by command. A command's answer says it
/// already, so only timed work is logged.
pub fn announce(state: &Arc<State>, log: bool) -> super::job::Finish {
    let state = Arc::clone(state);
    Box::new(move |ctx, world, tally| {
        if tally.stacks == 0 {
            return Ok(());
        }
        // A world with nothing to remove does not overwrite what another one reported.
        state
            .totals
            .last_items
            .store(tally.items, Ordering::Relaxed);
        if log {
            soulshale_plugin::info!(
                "swept {}: {} items in {} stacks",
                name(world),
                tally.items,
                tally.stacks
            );
        }
        if state.settings().sweep.announce_result {
            notify::world(ctx, &state, world, Notice::Result(tally.items))?;
        }
        Ok(())
    })
}

pub fn report_limits(log: bool) -> super::job::Finish {
    Box::new(move |_, world, tally| {
        if log && (tally.mobs > 0 || tally.stacks > 0) {
            soulshale_plugin::info!(
                "limits in {}: removed {} mobs and {} items in {} stacks",
                name(world),
                tally.mobs,
                tally.items,
                tally.stacks
            );
        }
        Ok(())
    })
}

/// The world's dimension, as `/soulsweep status` and the log show it.
pub fn name(world: World) -> String {
    let mut name = String::from("an unknown world");
    // A world that was just unloaded has no name any more.
    let _ = world.info(|info| name = copy(info.dimension));
    name
}

/// The SDK has no safe way to read the strings of a world's info.
#[allow(unsafe_code)]
fn copy(text: Str) -> String {
    if text.len == 0 {
        return String::new();
    }
    // SAFETY: the host's string is valid UTF-8 memory of this length for the whole call, and
    // this runs inside it.
    let bytes = unsafe { std::slice::from_raw_parts(text.ptr, text.len) };
    String::from_utf8_lossy(bytes).into_owned()
}
