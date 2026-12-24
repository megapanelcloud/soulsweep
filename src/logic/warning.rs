//! How the players of a world learn about the sweep that is coming.

use serde::Deserialize;

/// The longest countdown a boss bar shows. Warnings further ahead are told in chat.
pub const BAR_SECONDS: u64 = 60;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Display {
    /// A bar at the top of the screen that runs down.
    #[default]
    Bossbar,
    Actionbar,
    Chat,
    Off,
}

/// What a world's players see in one second of the countdown.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Show {
    Nothing,
    /// The bar with `left` of `window` seconds.
    Bar {
        left: u64,
        window: u64,
    },
    Actionbar(u64),
    Chat(u64),
}

/// `warnings` are the configured seconds before a sweep, `left` the seconds to the next one.
pub fn show(display: Display, warnings: &[u64], left: u64) -> Show {
    let warned = warnings.contains(&left);
    match display {
        Display::Bossbar => {
            let longest = warnings.iter().copied().max().unwrap_or(0);
            let window = longest.min(BAR_SECONDS);
            if left > 0 && left <= window {
                Show::Bar { left, window }
            } else if warned {
                Show::Chat(left)
            } else {
                Show::Nothing
            }
        }
        Display::Actionbar if warned => Show::Actionbar(left),
        Display::Chat if warned => Show::Chat(left),
        _ => Show::Nothing,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const WARNINGS: [u64; 4] = [300, 30, 5, 1];

    #[test]
    fn the_bar_runs_down_the_last_minute_at_most() {
        let bar = |left, window| Show::Bar { left, window };
        assert_eq!(show(Display::Bossbar, &WARNINGS, 61), Show::Nothing);
        assert_eq!(show(Display::Bossbar, &WARNINGS, 300), Show::Chat(300));
        assert_eq!(show(Display::Bossbar, &WARNINGS, 60), bar(60, 60));
        assert_eq!(show(Display::Bossbar, &WARNINGS, 17), bar(17, 60));
        assert_eq!(show(Display::Bossbar, &[10, 5], 11), Show::Nothing);
        assert_eq!(show(Display::Bossbar, &[10, 5], 8), bar(8, 10));
        assert_eq!(show(Display::Bossbar, &[], 3), Show::Nothing);
    }

    #[test]
    fn the_other_displays_speak_at_the_warnings_only() {
        assert_eq!(show(Display::Chat, &WARNINGS, 30), Show::Chat(30));
        assert_eq!(show(Display::Chat, &WARNINGS, 29), Show::Nothing);
        assert_eq!(show(Display::Actionbar, &WARNINGS, 5), Show::Actionbar(5));
        assert_eq!(show(Display::Off, &WARNINGS, 5), Show::Nothing);
    }
}
