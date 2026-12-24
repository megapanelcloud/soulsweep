//! Removes entities of one world a few per tick. Every entity is read and removed in the same
//! call on the world's own thread, so nobody can pick it up in between: it is either still
//! lying there or already gone, never both.

use std::collections::BTreeMap;
use std::sync::Arc;

use soulshale_plugin::nbt::Compound;
use soulshale_plugin::prelude::*;
use soulshale_plugin::{ErrorCode, raw};

use super::ticker;
use crate::config::Rules;
use crate::facts;
use crate::logic::limits::Chunk;
use crate::logic::protect::ItemRules;
use crate::logic::queue::Queue;
use crate::state::{Busy, State};

/// The mark of the items a player dropped when they died.
pub const DEATH_DROP: &str = "death-drop";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Target {
    Items,
    /// Mobs of one type that crowd one chunk.
    Mobs {
        kind: Key,
        chunk: Chunk,
    },
}

/// What a job removed.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Tally {
    pub stacks: u64,
    pub items: u64,
    pub mobs: u64,
}

pub type Finish = Box<dyn FnOnce(&Ctx<'_>, World, Tally) -> Result<()> + Send>;

pub struct Job {
    pub state: Arc<State>,
    pub rules: Rules,
    pub world: World,
    pub queue: Queue<Target, Uuid>,
    pub tally: Tally,
    pub batch: usize,
    pub finish: Finish,
    pub busy: Busy,
    /// Failures of one kind are logged once per job.
    pub errors: BTreeMap<&'static str, String>,
    /// How many mobs of a type went in a chunk, for the log.
    pub removed_mobs: BTreeMap<(Chunk, Key), u64>,
}

impl Job {
    /// Works off one batch now and the next one in the following tick.
    pub fn run(mut self, ctx: &Ctx<'_>) -> Result<()> {
        let settings = self.state.settings();
        let sweep = &settings.sweep;
        let rules = ItemRules {
            min_age_seconds: sweep.min_age_seconds,
            keep_named: sweep.keep_named_items,
            keep_enchanted: sweep.keep_enchanted_items,
            keep_filled: sweep.keep_filled_containers,
            keep: &self.rules.keep_items,
        };
        let (tally, errors) = (&mut self.tally, &mut self.errors);
        let keep_deaths = sweep.keep_death_drops;
        let removed_mobs = &mut self.removed_mobs;
        // A reload that rejected the config stops a running job too.
        let more = !settings.unreadable
            && self.queue.step(self.batch, |target, id| {
                let removed = match target {
                    Target::Items => remove_item(ctx, id, &rules, keep_deaths, tally),
                    Target::Mobs { kind, chunk } => {
                        remove_mob(ctx, id, kind, tally).inspect(|&gone| {
                            if gone {
                                *removed_mobs.entry((chunk, kind)).or_default() += 1;
                            }
                        })
                    }
                };
                removed.unwrap_or_else(|e| {
                    // Gone already: picked up, despawned or killed meanwhile.
                    if e.code() != ErrorCode::NotFound {
                        errors.insert("remove", e.to_string());
                    }
                    false
                })
            });
        if more {
            let world = self.world;
            scheduler::run_on(Owner::World(world.0), 1, move |ctx| self.run(ctx))?;
            return Ok(());
        }
        self.end(ctx)
    }

    fn end(self, ctx: &Ctx<'_>) -> Result<()> {
        for error in self.errors.values() {
            soulshale_plugin::warn!("some entities could not be removed: {error}");
        }
        for (&((x, z), kind), count) in &self.removed_mobs {
            soulshale_plugin::info!(
                "limits in {}: removed {count} {} in chunk {x} {z}",
                ticker::name(self.world),
                kind.name()?
            );
        }
        self.state.count(self.tally.items, self.tally.mobs);
        drop(self.busy);
        (self.finish)(ctx, self.world, self.tally)
    }
}

fn data(ctx: &Ctx<'_>, id: Uuid) -> Result<Compound> {
    Compound::from_bytes(&raw::entities::nbt_bytes(ctx, id)?)
}

fn remove_item(
    ctx: &Ctx<'_>,
    id: Uuid,
    rules: &ItemRules<'_>,
    keep_deaths: bool,
    tally: &mut Tally,
) -> Result<bool> {
    let entity = ctx.entity(id);
    let Some(item) = facts::item(&data(ctx, id)?) else {
        return Ok(false);
    };
    if item.stays(rules) || (keep_deaths && entity.data_int(DEATH_DROP)?.is_some()) {
        return Ok(false);
    }
    entity.remove()?;
    tally.stacks += 1;
    tally.items += u64::from(item.count);
    Ok(true)
}

fn remove_mob(ctx: &Ctx<'_>, id: Uuid, kind: Key, tally: &mut Tally) -> Result<bool> {
    let entity = ctx.entity(id);
    // The saved data leaves players out of the passengers, so the server is asked.
    let mounted = entity.vehicle()?.is_some() || !entity.passengers()?.is_empty();
    if facts::mob(&data(ctx, id)?, &kind.name()?, mounted).stays() {
        return Ok(false);
    }
    entity.remove()?;
    tally.mobs += 1;
    Ok(true)
}
