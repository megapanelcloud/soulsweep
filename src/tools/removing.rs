//! `sweep` and `limits` in one world, answered when the removing is over.

use std::collections::BTreeMap;
use std::sync::{Arc, Mutex};

use soulshale_plugin::calls::{Answer, Data};
use soulshale_plugin::prelude::*;

use super::{No, count, send};
use crate::config::Rules;
use crate::state::{Busy, State, Work, lock, rules_of};
use crate::sweep::job::Finish;
use crate::sweep::{manual, ticker};

/// Claims the world the request names, unless nothing could be removed there.
fn claim(state: &Arc<State>, request: &Data, work: Work) -> std::result::Result<(Busy, Rules), No> {
    let typed = request.get::<String>("world")?;
    let world = World::find(&typed)
        .map_err(|_| No::Refused("not-found", "There is no such world.".to_owned()))?;
    let settings = state.settings();
    if settings.unreadable {
        let why = "config.toml is rejected; nothing is removed until it is fixed and reloaded.";
        return Err(No::Refused("failed", why.to_owned()));
    }
    let rules = rules_of(&settings, world);
    let (possible, why) = match work {
        Work::Sweep => (rules.may_sweep, "The config says not to sweep this world."),
        Work::Limits => (rules.has_limits(), "No limit is set for this world."),
    };
    if !possible {
        return Err(No::Refused("off", why.to_owned()));
    }
    let busy = state.claim(world, work).ok_or_else(|| {
        let why = "This world is being worked on already.";
        No::Refused("busy", why.to_owned())
    })?;
    Ok((busy, rules))
}

/// Ticks in which the world has to take the work up. An empty server that is paused ticks no
/// world, and what was asked for must not happen long after the call.
const START_WITHIN: u64 = 100;

/// Hands the work to the world's thread. If that has not run in time, nothing is removed.
pub(super) fn start(
    state: &Arc<State>,
    request: &Data,
    work: Work,
    who: String,
    answer: Answer,
) -> Result<()> {
    let (busy, rules) = match claim(state, request, work) {
        Ok(claimed) => claimed,
        Err(no) => {
            send(answer, Err(no));
            return Ok(());
        }
    };
    let world = busy.world();
    // Whoever takes this first does it: the world, or the check that gives up.
    let waiting = Arc::new(Mutex::new(Some((busy, answer))));
    let taken = Arc::clone(&waiting);
    let state = Arc::clone(state);
    scheduler::run_on(Owner::World(world.0), 0, move |_| {
        let Some((busy, answer)) = lock(&taken).take() else {
            return Ok(());
        };
        remove(&state, busy, rules.interval, work, &who, answer)
    })?;
    scheduler::run_on(Owner::Global, START_WITHIN, move |_| {
        // Taken out first: the lock is not held while the answer goes out.
        let left = lock(&waiting).take();
        if let Some((busy, answer)) = left {
            drop(busy);
            let why = "The world is not ticking, as on an empty server that is paused.";
            send(answer, Err(No::Refused("paused", why.to_owned())));
        }
        Ok(())
    })?;
    Ok(())
}

fn remove(
    state: &Arc<State>,
    busy: Busy,
    interval: u64,
    work: Work,
    who: &str,
    answer: Answer,
) -> Result<()> {
    let name = ticker::name(busy.world());
    let function = match work {
        Work::Sweep => "sweep",
        Work::Limits => "limits",
    };
    soulshale_plugin::info!("{who} used {function}: world={name}");
    let done: Finish = Box::new(move |_, _, tally| {
        let mut told = BTreeMap::from([
            ("world".to_owned(), Data::from(name)),
            ("items".to_owned(), Data::from(count(tally.items))),
            ("stacks".to_owned(), Data::from(count(tally.stacks))),
        ]);
        if work == Work::Limits {
            told.insert("mobs".to_owned(), Data::from(count(tally.mobs)));
        }
        send(answer, Ok(Data::Fields(told)));
        Ok(())
    });
    match work {
        Work::Sweep => manual::sweep(state, busy, interval, 0, None, true, done),
        Work::Limits => manual::limits(state, busy, 0, true, done),
    }
}
