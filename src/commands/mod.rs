//! `/soulsweep` and its permissions.

mod now;
mod reload;
mod status;

use soulshale_plugin::prelude::*;
use soulshale_plugin::{Concurrent, Sender, TextColor};

use crate::SoulSweep;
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

/// A translated answer; the console reads the English words in its log.
fn answer(asker: Option<Uuid>, key: &str, english: &str, args: &[String], color: TextColor) {
    let Some(player) = asker else {
        let english = args
            .iter()
            .fold(english.to_owned(), |text, arg| text.replacen("%s", arg, 1));
        soulshale_plugin::info!("{english}");
        return;
    };
    let message = Component::translatable(key)
        .args(args.to_vec())
        .color(color);
    if let Err(e) = Player::new(player).send(message) {
        soulshale_plugin::debug!("could not answer {player:?}: {e}");
    }
}

/// The world's name for a message.
fn world_name(world: World) -> String {
    ticker::name(world)
}
