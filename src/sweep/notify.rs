//! Tells the players of a world.

use std::sync::Arc;

use soulshale_plugin::prelude::*;
use soulshale_plugin::{Component, services};

use super::plan::entities;
use crate::logic::text::{self, Arg};
use crate::messages;
use crate::state::State;

#[derive(Clone, Copy, Debug)]
pub enum Notice {
    Warning(u64),
    Result(u64),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Place {
    Chat,
    Actionbar,
}

/// The players of a world. Run it on the world's owner.
pub fn players(ctx: &Ctx<'_>, world: World) -> Result<Vec<Uuid>> {
    let player = Key::of("minecraft:player")?;
    let found = entities(ctx, world, player)?;
    Ok(found.into_iter().map(|e| e.uuid).collect())
}

/// Sends a notice to every player of a world but `skip`. Run it on the world's owner.
pub fn world(
    ctx: &Ctx<'_>,
    state: &Arc<State>,
    world: World,
    notice: Notice,
    place: Place,
    skip: Option<Uuid>,
) -> Result<()> {
    for uuid in players(ctx, world)? {
        if skip.is_some_and(|s| s.to_u128() == uuid.to_u128()) {
            continue;
        }
        let player = Player::new(uuid);
        let message = compose(state, uuid, notice);
        let sent = match place {
            Place::Actionbar => player.action_bar(message.bare()),
            Place::Chat => player.send(message.chat(state)),
        };
        // A player who leaves meanwhile must not keep the others from hearing it.
        if let Err(e) = sent {
            soulshale_plugin::debug!("could not tell {uuid:?}: {e}");
        }
    }
    Ok(())
}

pub enum Message {
    /// The config's own text, shown as written.
    Own(Text),
    Translated(Box<Component>),
}

impl Message {
    /// Without the prefix, for the bars.
    pub fn bare(self) -> Text {
        match self {
            Message::Own(text) => text,
            Message::Translated(line) => (*line).into(),
        }
    }

    fn chat(self, state: &State) -> Text {
        match self {
            Message::Own(text) => text,
            Message::Translated(line) => messages::prefixed(&state.settings().style, *line).into(),
        }
    }
}

/// Placeholders of other plugins filled in, each value as plain text.
fn shown(player: Uuid, markup: String) -> String {
    if !markup.contains('%') {
        return markup;
    }
    // Without soulshale-placeholders the placeholders stay as they are written.
    text::foreign(&markup, |written| {
        services::resolve_placeholders(Some(player), written)
            .ok()
            .filter(|value| value != written)
    })
}

/// The config's own text if it has one, else the translated one.
pub fn compose(state: &State, player: Uuid, notice: Notice) -> Message {
    let settings = state.settings();
    let style = &settings.style;
    let (own, name, value) = match notice {
        Notice::Warning(seconds) => (&settings.messages.warning, "seconds", seconds),
        Notice::Result(items) => (&settings.messages.result, "items", items),
    };
    if own.is_empty() {
        let (key, number) = match notice {
            Notice::Warning(seconds) => text::warning_words(seconds),
            Notice::Result(1) => ("soulsweep.result_one", 1),
            Notice::Result(items) => ("soulsweep.result", items),
        };
        let args = [Arg::Value(number.to_string())];
        let line = messages::translated(style, key, &args, &style.text);
        return Message::Translated(Box::new(line));
    }
    let filled = text::fill(own, &[(name, value)]);
    Message::Own(Text::mini(&shown(player, filled)))
}
