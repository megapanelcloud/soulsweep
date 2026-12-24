//! Tells the players of a world.

use std::sync::Arc;

use soulshale_plugin::prelude::*;
use soulshale_plugin::{Component, TextColor, services};

use super::plan::entities;
use crate::logic::text;
use crate::state::State;

#[derive(Clone, Copy, Debug)]
pub enum Notice {
    Warning(u64),
    Result(u64),
}

/// Sends a notice to every player of a world. Run it on the world's owner.
pub fn world(ctx: &Ctx<'_>, state: &Arc<State>, world: World, notice: Notice) -> Result<()> {
    let player = Key::of("minecraft:player")?;
    for found in entities(ctx, world, player)? {
        // A player who leaves meanwhile must not keep the others from hearing it.
        if let Err(e) = Player::new(found.uuid).send(compose(state, found.uuid, notice)) {
            soulshale_plugin::debug!("could not tell {:?}: {e}", found.uuid);
        }
    }
    Ok(())
}

/// The config's own text if it has one, else the translated one.
pub fn compose(state: &State, player: Uuid, notice: Notice) -> Text {
    let settings = state.settings();
    let (own, key, name, value, color) = match notice {
        Notice::Warning(seconds) => (
            &settings.messages.warning,
            "soulsweep.warning",
            "seconds",
            seconds,
            TextColor::YELLOW,
        ),
        Notice::Result(items) => (
            &settings.messages.result,
            "soulsweep.result",
            "items",
            items,
            TextColor::GREEN,
        ),
    };
    if own.is_empty() {
        let message = if value == 1 {
            Component::translatable(format!("{key}_one"))
        } else {
            Component::translatable(key).args([value.to_string()])
        };
        return message.color(color).into();
    }
    let filled = text::fill(own, &[(name, value)]);
    // Without soulshale-placeholders the placeholders stay as they are written.
    let resolved = services::resolve_placeholders(Some(player), &filled).unwrap_or(filled);
    Text::mini(&resolved)
}
