//! Marks what a player dropped when they died, so that no sweep takes it before they are back.
//! The mark is saved with the item; Vanilla still despawns it after five minutes of ticking.

use soulshale_plugin::Aabb;
use soulshale_plugin::nbt::{Compound, Nbt};
use soulshale_plugin::prelude::*;
use soulshale_plugin::{Concurrent, raw};

use crate::SoulSweep;
use crate::sweep::job::DEATH_DROP;

/// How far from the player the drops are looked for, one tick after the death.
const REACH: f64 = 8.0;
/// Ticks an item may have lain to count as one of these drops.
const FRESH: i64 = 5;

pub fn register(load: &mut Load<SoulSweep, Concurrent>) -> Result<()> {
    load.on::<event::PlayerDeath>().handle(|this, ctx, e| {
        if !this.state.settings().sweep.keep_death_drops {
            return Ok(());
        }
        let world = e.world();
        let at = ctx.entity(e.player()).location()?.pos;
        let item = this.state.item_kind;
        scheduler::run_on(Owner::World(world), 1, move |ctx| {
            mark(ctx, World(world), at, item)
        })?;
        Ok(())
    })?;
    // Two stacks that merge are one entity afterwards: it keeps the mark of either.
    load.on::<event::EntityMerge>().handle(|this, ctx, e| {
        if Key::from_raw(e.kind()) != this.state.item_kind {
            return Ok(());
        }
        if ctx.entity(e.entity()).data_int(DEATH_DROP)?.is_some() {
            ctx.entity(e.target()).set_data_int(DEATH_DROP, 1)?;
        }
        Ok(())
    })?;
    Ok(())
}

fn mark(ctx: &Ctx<'_>, world: World, at: Vec3, item: Key) -> Result<()> {
    let area = Aabb {
        min: Vec3 {
            x: at.x - REACH,
            y: at.y - REACH,
            z: at.z - REACH,
        },
        max: Vec3 {
            x: at.x + REACH,
            y: at.y + REACH,
            z: at.z + REACH,
        },
    };
    for found in ctx.world(world.0).entities_in(area, item)? {
        let data = Compound::from_bytes(&raw::entities::nbt_bytes(ctx, found.uuid)?)?;
        if data
            .get("Age")
            .and_then(Nbt::as_i64)
            .is_some_and(|a| a <= FRESH)
        {
            ctx.entity(found.uuid).set_data_int(DEATH_DROP, 1)?;
        }
    }
    Ok(())
}
