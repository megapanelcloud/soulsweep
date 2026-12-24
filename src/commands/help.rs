//! `/soulsweep help`: the commands the sender may use; a click types one into the chat.

use soulshale_plugin::prelude::*;
use soulshale_plugin::{ClickEvent, HoverEvent, Invocation, TextColor};

use super::{asker, send};
use crate::SoulSweep;
use crate::logic::text::Arg;
use crate::messages::{self, color, english};

/// The subcommand, its translation and its permission.
pub const COMMANDS: [(&str, &str, &str); 4] = [
    (
        "status",
        "soulsweep.help.status",
        "soulsweep.command.status",
    ),
    ("now", "soulsweep.help.now", "soulsweep.command.now"),
    (
        "limits",
        "soulsweep.help.limits",
        "soulsweep.command.limits",
    ),
    (
        "reload",
        "soulsweep.help.reload",
        "soulsweep.command.reload",
    ),
];

pub fn help(plugin: &SoulSweep, inv: &Invocation<'_>) -> Result<i32> {
    let asker = asker(inv);
    let settings = plugin.state.settings();
    let style = &settings.style;
    let title = "soulsweep.help.title";
    let version = [Arg::Value(env!("CARGO_PKG_VERSION").to_owned())];
    let Some(player) = asker else {
        soulshale_plugin::info!("{}", english(title, &version));
        for (name, about, _) in COMMANDS {
            soulshale_plugin::info!("/soulsweep {name}: {}", english(about, &[]));
        }
        return Ok(1);
    };
    let title = messages::translated(style, title, &version, &style.text);
    send(player, messages::prefixed(style, title));
    let allowed = |node| Player::new(player).has_permission(node).unwrap_or(false);
    for (name, about, _) in COMMANDS.iter().filter(|(_, _, node)| allowed(node)) {
        let command = format!("/soulsweep {name}");
        let hover = Component::translatable("soulsweep.help.click").color(TextColor::GRAY);
        let line = Component::text("  ")
            .append(Component::text(command.clone()).color(color(&style.accent)))
            .append(Component::text("  "))
            .append(Component::translatable(*about).color(color(&style.text)))
            .click(ClickEvent::SuggestCommand(command))
            .hover(HoverEvent::text(hover));
        send(player, line);
    }
    Ok(1)
}
