//! `status`: what `/soulsweep status` tells, for every world.

use std::sync::atomic::Ordering;

use soulshale_plugin::calls::Data;
use soulshale_plugin::{World, data};

use super::{Done, count};
use crate::logic::tools::page;
use crate::state::{State, rules_of};
use crate::sweep::ticker;

pub(super) fn status(state: &State, request: &Data) -> Done {
    let settings = state.settings();
    let worlds = World::all()?;
    let asked = page(worlds.len(), request.get("from")?, request.get("limit")?);
    let listed: Vec<Data> = worlds
        .get(asked)
        .unwrap_or_default()
        .iter()
        .map(|&world| {
            let rules = rules_of(&settings, world);
            let next = state.next_sweep(world, &rules).map(count);
            data!({
                "world": ticker::name(world),
                "next_sweep_seconds": next,
                "sweep": rules.may_sweep,
                "limits": rules.has_limits(),
            })
        })
        .collect();
    let config = if settings.unreadable {
        "rejected"
    } else {
        "ok"
    };
    let total = &state.totals;
    Ok(data!({
        "worlds": listed,
        "total": count(worlds.len()),
        "config": config,
        "removed_items": count(total.items.load(Ordering::Relaxed)),
        "removed_mobs": count(total.mobs.load(Ordering::Relaxed)),
        "last_sweep_items": count(total.last_items.load(Ordering::Relaxed)),
    }))
}
