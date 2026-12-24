//! The boss bar that runs down to a sweep: one for each player of the world, as the config's
//! own text can hold placeholders of that player. Dropping a bar takes it from its player.

use std::collections::HashMap;
use std::sync::Arc;

use soulshale_plugin::bossbar::{BarColor, BarStyle, BossBar};
use soulshale_plugin::prelude::*;

use super::notify::{self, Notice};
use crate::state::State;

/// The seconds in which the bar turns red.
const LAST_SECONDS: u64 = 10;

/// By player.
pub type Bars = HashMap<u128, BossBar>;

/// Shows `left` of `window` seconds to the players of a world. Run it on the world's owner.
pub fn update(
    ctx: &Ctx<'_>,
    state: &Arc<State>,
    world: World,
    left: u64,
    window: u64,
) -> Result<()> {
    let players = notify::players(ctx, world)?;
    // Out of the state while the server is called.
    let mut old = state.take_bars(world);
    let mut bars = Bars::new();
    let progress = fraction(left, window);
    let color = if left <= LAST_SECONDS {
        BarColor::Red
    } else {
        BarColor::Green
    };
    for uuid in players {
        let name = notify::compose(state, uuid, Notice::Warning(left)).bare();
        let shown = match old.remove(&uuid.to_u128()) {
            Some(mut bar) => bar
                .set_name(name)
                .and_then(|()| bar.set_progress(progress))
                .and_then(|()| bar.set_color(color))
                .map(|()| bar),
            None => BossBar::new(name, progress, color, BarStyle::Progress)
                .and_then(|bar| bar.show(&[uuid]).map(|()| bar)),
        };
        match shown {
            Ok(bar) => {
                bars.insert(uuid.to_u128(), bar);
            }
            Err(e) => soulshale_plugin::debug!("no boss bar for {uuid:?}: {e}"),
        }
    }
    state.put_bars(world, bars);
    Ok(())
}

/// Both are at most a minute, so nothing is lost.
fn fraction(left: u64, window: u64) -> f32 {
    let part = |seconds: u64| f32::from(u16::try_from(seconds).unwrap_or(u16::MAX));
    part(left) / part(window.max(1))
}
