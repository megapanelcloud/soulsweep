//! Finds what a job has to look at and starts it.

use std::collections::BTreeMap;
use std::sync::Arc;

use soulshale_plugin::abi::entities::EntityInfo;
use soulshale_plugin::prelude::*;
use soulshale_plugin::raw;

use super::job::{Finish, Job, Tally, Target};
use crate::config::Rules;
use crate::logic::limits::{self, Chunk};
use crate::logic::queue::{Group, Queue};
use crate::state::{Busy, State, rules_of};

/// Removes the dropped items of the claimed world, after `delay` ticks.
pub fn sweep(state: &Arc<State>, busy: Busy, delay: u64, finish: Finish) -> Result<()> {
    start(state, busy, delay, finish, move |ctx, state, world, _| {
        let members: Vec<Uuid> = entities(ctx, world, state.item_kind)?
            .iter()
            .map(|e| e.uuid)
            .collect();
        Ok(vec![Group {
            kind: Target::Items,
            members,
            quota: usize::MAX,
        }])
    })
}

/// Removes what is too many in the crowded chunks of the claimed world.
pub fn limits(state: &Arc<State>, busy: Busy, delay: u64, finish: Finish) -> Result<()> {
    start(
        state,
        busy,
        delay,
        finish,
        move |ctx, state, world, rules| crowded(ctx, world, state.item_kind, rules),
    )
}

fn start(
    state: &Arc<State>,
    busy: Busy,
    delay: u64,
    finish: Finish,
    find: impl FnOnce(&Ctx<'_>, &State, World, &Rules) -> Result<Vec<Group<Target, Uuid>>>
    + Send
    + 'static,
) -> Result<()> {
    let world = busy.world();
    let state = Arc::clone(state);
    scheduler::run_on(Owner::World(world.0), delay, move |ctx| {
        let settings = state.settings();
        let rules = rules_of(&settings, world);
        let queue = Queue::new(find(ctx, &state, world, &rules)?);
        let job = Job {
            batch: settings.sweep.batch_size,
            state,
            rules,
            world,
            queue,
            tally: Tally::default(),
            finish,
            busy,
            errors: BTreeMap::new(),
            removed_mobs: BTreeMap::new(),
        };
        job.run(ctx)
    })?;
    Ok(())
}

fn crowded(
    ctx: &Ctx<'_>,
    world: World,
    item: Key,
    rules: &Rules,
) -> Result<Vec<Group<Target, Uuid>>> {
    let mut caps: BTreeMap<u32, usize> = BTreeMap::new();
    if rules.items_per_chunk > 0 {
        caps.insert(item.raw(), rules.items_per_chunk);
    }
    for (name, limit) in &rules.mobs {
        // A name the server does not know has no entities.
        if let Ok(kind) = Key::of(name) {
            caps.insert(kind.raw(), *limit);
        }
    }
    if caps.is_empty() {
        return Ok(Vec::new());
    }
    let seen: Vec<(Uuid, u32, Chunk)> = entities(ctx, world, Key::NONE)?
        .iter()
        .map(|e| {
            let chunk = limits::chunk_of(e.pos.x, e.pos.z);
            (e.uuid, e.kind, chunk)
        })
        .collect();
    let crowds = limits::crowds(seen, |kind| caps.get(&kind).copied().unwrap_or(0));
    Ok(crowds
        .into_iter()
        .map(|crowd| Group {
            kind: if crowd.kind == item.raw() {
                Target::Items
            } else {
                Target::Mobs {
                    kind: Key::from_raw(crowd.kind),
                    chunk: crowd.chunk,
                }
            },
            members: crowd.members,
            quota: crowd.excess,
        })
        .collect())
}

/// The entities of a world of one kind ([`Key::NONE`]: all), in one call.
pub fn entities(ctx: &Ctx<'_>, world: World, kind: Key) -> Result<Vec<EntityInfo>> {
    let mut found: Vec<EntityInfo> = Vec::new();
    loop {
        let count = raw::entities::all_into(ctx, world.0, kind.raw(), &mut found)? as usize;
        if count <= found.len() {
            found.truncate(count);
            return Ok(found);
        }
        // Some room to spare, in case the next call finds more.
        found.resize(count + 64, blank());
    }
}

fn blank() -> EntityInfo {
    EntityInfo {
        uuid: Uuid::from_u128(0),
        pos: Vec3 {
            x: 0.0,
            y: 0.0,
            z: 0.0,
        },
        yaw: 0.0,
        pitch: 0.0,
        kind: Key::NONE.raw(),
    }
}
