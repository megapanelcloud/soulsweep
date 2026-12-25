//! A sweep or a limit check somebody asked for, by command or as a function. The caller has
//! claimed the world.

use std::sync::Arc;

use soulshale_plugin::prelude::*;

use super::job::Finish;
use super::{plan, ticker};
use crate::state::{Busy, State};

/// Sweeps a world at once and starts its countdown over. The players of the world hear the
/// result, apart from `skip`; `log` also puts it into the server log.
pub fn sweep(
    state: &Arc<State>,
    busy: Busy,
    interval: u64,
    delay: u64,
    skip: Option<Uuid>,
    log: bool,
    done: Finish,
) -> Result<()> {
    let world = busy.world();
    state.with_timers(|timers| {
        if let Some(timer) = timers.get_mut(&world) {
            timer.sweep.restart(interval);
        }
    });
    // The countdown's bars are over.
    drop(state.take_bars(world));
    let announce = ticker::announce(state, log, skip);
    plan::sweep(state, busy, delay, then(done, announce))
}

/// Removes what is too many in the crowded chunks of a world.
pub fn limits(state: &Arc<State>, busy: Busy, delay: u64, log: bool, done: Finish) -> Result<()> {
    let report = ticker::report_limits(log);
    plan::limits(state, busy, delay, then(done, report))
}

fn then(first: Finish, second: Finish) -> Finish {
    Box::new(move |ctx, world, tally| {
        first(ctx, world, tally)?;
        second(ctx, world, tally)
    })
}
