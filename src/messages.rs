//! Texts of `lang/`, sent in each player's language with the plugin's look; the console reads
//! English.

use soulshale_plugin::prelude::*;
use soulshale_plugin::{TextColor, translations};

use crate::config::Style;
use crate::logic::text::{Arg, fill_in_order};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tone {
    Normal,
    Error,
}

/// A configured colour; the config has checked that it is one.
pub fn color(name: &str) -> TextColor {
    TextColor::parse(name).unwrap_or(TextColor::GRAY)
}

/// A translation with its arguments picked out in the value colour.
pub fn translated(style: &Style, key: &str, args: &[Arg], color_name: &str) -> Component {
    let value = color(&style.value);
    let args = args.iter().map(|arg| {
        match arg {
            Arg::Value(text) => Component::text(text.clone()),
            Arg::Key(key) => Component::translatable(*key),
        }
        .color(value)
    });
    Component::translatable(key)
        .args(args.collect::<Vec<_>>())
        .color(color(color_name))
}

/// A chat line behind the plugin's prefix.
pub fn prefixed(style: &Style, line: Component) -> Component {
    let mut whole = Component::empty();
    if !style.prefix.is_empty() {
        whole = whole
            .append(Component::text(style.prefix.clone()).color(color(&style.accent)))
            .append(Component::text(" \u{bb} ").color(TextColor::DARK_GRAY));
    }
    whole.append(line)
}

/// The English words of a translation, for the console.
pub fn english(key: &str, args: &[Arg]) -> String {
    let pattern =
        |key: &str| translations::pattern(key, "en_us").unwrap_or_else(|_| key.to_owned());
    let args: Vec<String> = args
        .iter()
        .map(|arg| match arg {
            Arg::Value(text) => text.clone(),
            Arg::Key(key) => pattern(key),
        })
        .collect();
    fill_in_order(&pattern(key), &args)
}
