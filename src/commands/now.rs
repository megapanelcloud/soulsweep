//! `/soulsweep now` and `/soulsweep limits`: at once, in every world.

use soulshale_plugin::prelude::*;
use soulshale_plugin::{Invocation, TextColor};

use super::{answer, asker, world_name};
use crate::SoulSweep;
use crate::state::rules_of;
use crate::sweep::job::Finish;
use crate::sweep::{plan, ticker};

/// Sweeps every world, also without a timer, and starts the countdowns over. A world whose own
/// table says `sweep = false` is left alone.
pub fn sweep(plugin: &SoulSweep, _: &Ctx<'_>, inv: &Invocation<'_>) -> Result<i32> {
    let state = &plugin.state;
    let asker = asker(inv);
    let settings = state.settings();
    if settings.unreadable {
        unreadable(asker);
        return Ok(0);
    }
    for (delay, world) in (0u64..).zip(World::all()?) {
        let rules = rules_of(&settings, world);
        if !rules.may_sweep {
            continue;
        }
        let interval = rules.interval;
        state.with_timers(|timers| {
            if let Some(timer) = timers.get_mut(&world) {
                timer.sweep.restart(interval);
            }
        });
        let announce = ticker::announce(state, false);
        let finish: Finish = Box::new(move |ctx, world, tally| {
            let args = [
                world_name(world),
                tally.items.to_string(),
                tally.stacks.to_string(),
            ];
            answer(
                asker,
                "soulsweep.now.done",
                "%s: removed %s items in %s stacks",
                &args,
                TextColor::GREEN,
            );
            announce(ctx, world, tally)
        });
        report_start(asker, world, plan::sweep(state, world, delay, finish));
    }
    Ok(1)
}

pub fn limits(plugin: &SoulSweep, _: &Ctx<'_>, inv: &Invocation<'_>) -> Result<i32> {
    let state = &plugin.state;
    let asker = asker(inv);
    let settings = state.settings();
    if settings.unreadable {
        unreadable(asker);
        return Ok(0);
    }
    for (delay, world) in (0u64..).zip(World::all()?) {
        if !rules_of(&settings, world).may_limit {
            continue;
        }
        let report = ticker::report_limits(false);
        let finish: Finish = Box::new(move |ctx, world, tally| {
            let args = [
                world_name(world),
                tally.mobs.to_string(),
                tally.items.to_string(),
            ];
            answer(
                asker,
                "soulsweep.limits.done",
                "%s: removed %s mobs and %s items over the limits",
                &args,
                TextColor::GREEN,
            );
            report(ctx, world, tally)
        });
        report_start(asker, world, plan::limits(state, world, delay, finish));
    }
    Ok(1)
}

fn unreadable(asker: Option<Uuid>) {
    answer(
        asker,
        "soulsweep.unreadable",
        "Nothing is removed while config.toml is rejected. Fix it and run /soulsweep reload.",
        &[],
        TextColor::RED,
    );
}

/// A world that cannot be started, for example while it unloads, does not stop the others.
fn report_start(asker: Option<Uuid>, world: World, started: Result<bool>) {
    match started {
        Ok(true) => {}
        Ok(false) => busy(asker, world),
        Err(e) => soulshale_plugin::warn!("could not start in {}: {e}", world_name(world)),
    }
}

fn busy(asker: Option<Uuid>, world: World) {
    answer(
        asker,
        "soulsweep.busy",
        "%s is being worked on already",
        &[world_name(world)],
        TextColor::YELLOW,
    );
}
