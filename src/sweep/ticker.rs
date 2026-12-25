//! The countdowns: once a second on the server-wide owner. The work itself runs on each world's
//! own thread, started a few ticks apart so that no tick carries them all.

use std::collections::HashMap;
use std::sync::Arc;
use std::sync::atomic::Ordering;

use soulshale_plugin::abi::Str;
use soulshale_plugin::prelude::*;

use super::notify::{self, Notice, Place};
use super::{bars, plan};
use crate::config::Rules;
use crate::logic::timer::Countdown;
use crate::logic::warning::{self, Show};
use crate::state::{State, Timers, Work, rules_of};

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
    let steps = state.with_timers(|timers| tick(timers, &worlds, limit_interval));
    drop(state.take_bars_of_other(|world| worlds.iter().any(|(w, _)| *w == world)));
    let display = settings.sweep.warning_display;
    for (delay, (step, (_, rules))) in (0u64..).zip(steps.into_iter().zip(&worlds)) {
        let show = match step.left {
            Some(left) => warning::show(display, &rules.warnings, left),
            None => Show::Nothing,
        };
        if !matches!(show, Show::Bar { .. }) {
            drop(state.take_bars(step.world));
        }
        // A world that cannot be started, for example while it unloads, does not stop the others.
        if let Err(e) = start_due(state, &step, delay * STAGGER, show) {
            soulshale_plugin::warn!("could not start in {}: {e}", name(step.world));
        }
    }
    Ok(())
}

fn start_due(state: &Arc<State>, step: &Step, delay: u64, show: Show) -> Result<()> {
    let world = step.world;
    if show != Show::Nothing {
        let state = Arc::clone(state);
        scheduler::run_on(Owner::World(world.0), 0, move |ctx| {
            warn(ctx, &state, world, show)
        })?;
    }
    // A world that is still being worked on is left to that.
    if step.sweep
        && let Some(busy) = state.claim(world, Work::Sweep)
    {
        plan::sweep(state, busy, delay, announce(state, true, None))?;
    }
    if step.limits
        && let Some(busy) = state.claim(world, Work::Limits)
    {
        plan::limits(state, busy, delay, report_limits(true))?;
    }
    Ok(())
}

fn warn(ctx: &Ctx<'_>, state: &Arc<State>, world: World, show: Show) -> Result<()> {
    let (seconds, place) = match show {
        Show::Bar { left, window } => return bars::update(ctx, state, world, left, window),
        Show::Chat(seconds) => (seconds, Place::Chat),
        Show::Actionbar(seconds) => (seconds, Place::Actionbar),
        Show::Nothing => return Ok(()),
    };
    notify::world(ctx, state, world, Notice::Warning(seconds), place, None)
}

/// What one second brought for a world.
struct Step {
    world: World,
    sweep: bool,
    limits: bool,
    /// Seconds to the next timed sweep; `None` in the second of a sweep and without a timer.
    left: Option<u64>,
}

/// Counts every world down by one second and forgets the worlds that are gone.
fn tick(
    timers: &mut HashMap<World, Timers>,
    worlds: &[(World, Rules)],
    limit_interval: u64,
) -> Vec<Step> {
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
            let sweep = rules.sweep && timer.sweep.tick(rules.interval);
            let limits = rules.limits && timer.limits.tick(limit_interval);
            Step {
                world: *world,
                sweep,
                limits,
                left: (rules.sweep && !sweep).then(|| timer.sweep.remaining()),
            }
        })
        .collect()
}

/// What happens after a timed sweep, and after one by command. A command's answer says it
/// already, so only timed work is logged.
pub fn announce(state: &Arc<State>, log: bool, skip: Option<Uuid>) -> super::job::Finish {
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
            let notice = Notice::Result(tally.items);
            notify::world(ctx, &state, world, notice, Place::Chat, skip)?;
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
