//! `/soulsweep` and its permissions.

mod help;
mod now;
mod reload;
mod status;

use soulshale_plugin::prelude::*;
use soulshale_plugin::{Concurrent, Sender};

use crate::SoulSweep;
use crate::logic::text::{Arg, world_label};
use crate::messages::{self, Tone};
use crate::state::State;
use crate::sweep::ticker;

pub fn register(load: &mut Load<SoulSweep, Concurrent>) -> Result<()> {
    for (node, default) in [
        ("soulsweep.command.now", PermissionDefault::Op),
        ("soulsweep.command.limits", PermissionDefault::Op),
        ("soulsweep.command.reload", PermissionDefault::Op),
        ("soulsweep.command.status", PermissionDefault::True),
    ] {
        load.permission(node, default)?;
    }
    load.command(
        Command::literal("soulsweep")
            .executes(|this: &SoulSweep, _, inv| help::help(this, inv))
            .then(
                Command::literal("help").executes(|this: &SoulSweep, _, inv| help::help(this, inv)),
            )
            .then(
                Command::literal("now")
                    .requires("soulsweep.command.now")
                    .executes(|this: &SoulSweep, ctx, inv| now::sweep(this, ctx, inv)),
            )
            .then(
                Command::literal("limits")
                    .requires("soulsweep.command.limits")
                    .executes(|this: &SoulSweep, ctx, inv| now::limits(this, ctx, inv)),
            )
            .then(
                Command::literal("status")
                    .requires("soulsweep.command.status")
                    .executes(|this: &SoulSweep, _, inv| status::status(this, inv)),
            )
            .then(
                Command::literal("reload")
                    .requires("soulsweep.command.reload")
                    .executes(|this: &SoulSweep, _, inv| reload::reload(this, inv)),
            ),
    )
}

/// Who asked, for answers that come later. `None`: the console or a command block.
fn asker(inv: &soulshale_plugin::Invocation<'_>) -> Option<Uuid> {
    match inv.sender() {
        Sender::Player(uuid) => Some(uuid),
        _ => None,
    }
}

fn send(player: Uuid, line: Component) {
    // The player may have left meanwhile.
    if let Err(e) = Player::new(player).send(line) {
        soulshale_plugin::debug!("could not answer {player:?}: {e}");
    }
}

/// A translated line behind the prefix; the console reads the English words in its log.
fn answer(state: &State, asker: Option<Uuid>, key: &str, args: &[Arg], tone: Tone) {
    let Some(player) = asker else {
        soulshale_plugin::info!("{}", messages::english(key, args));
        return;
    };
    let settings = state.settings();
    let style = &settings.style;
    let color = match tone {
        Tone::Normal => &style.text,
        Tone::Error => &style.error,
    };
    let line = messages::translated(style, key, args, color);
    send(player, messages::prefixed(style, line));
}

/// An indented line below a headline.
fn detail(state: &State, asker: Option<Uuid>, key: &str, args: &[Arg]) {
    let Some(player) = asker else {
        soulshale_plugin::info!("  {}", messages::english(key, args));
        return;
    };
    let settings = state.settings();
    let style = &settings.style;
    let line = messages::translated(style, key, args, &style.text);
    send(player, Component::text("  ").append(line));
}

/// The world as a message names it.
fn label(world: World) -> Arg {
    world_label(&ticker::name(world))
}
