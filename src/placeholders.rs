//! `%soulsweep_…%`. The server asks on any thread, so the answers come from what the plugin
//! already knows. World names are resolved by the server, which is safe from any thread.

use std::sync::Arc;
use std::sync::atomic::Ordering;

use soulshale_plugin::Result;
use soulshale_plugin::services::{self, ServicePriority};

use crate::logic::text::clock;
use crate::state::{State, find_world};

pub const NAMESPACE: &str = "soulsweep";

pub fn register(state: &Arc<State>) -> Result<()> {
    let state = Arc::clone(state);
    services::register_placeholders(NAMESPACE, ServicePriority::Normal, move |_, params| {
        answer(&state, params)
    })
}

#[derive(Debug, PartialEq, Eq)]
enum Asked<'a> {
    Time {
        formatted: bool,
        world: Option<&'a str>,
    },
    LastItems,
    TotalItems,
    TotalMobs,
}

fn parse(params: &str) -> Option<Asked<'_>> {
    match params {
        "last_items" => return Some(Asked::LastItems),
        "total_items" => return Some(Asked::TotalItems),
        "total_mobs" => return Some(Asked::TotalMobs),
        _ => {}
    }
    let rest = params.strip_prefix("time")?;
    let (formatted, rest) = match rest.strip_prefix("_formatted") {
        Some(rest) => (true, rest),
        None => (false, rest),
    };
    let world = match rest.strip_prefix('_') {
        Some(world) if !world.is_empty() => Some(world),
        _ if rest.is_empty() => None,
        _ => return None,
    };
    Some(Asked::Time { formatted, world })
}

fn answer(state: &State, params: &str) -> Option<String> {
    let total = &state.totals;
    Some(match parse(params)? {
        Asked::LastItems => total.last_items.load(Ordering::Relaxed).to_string(),
        Asked::TotalItems => total.items.load(Ordering::Relaxed).to_string(),
        Asked::TotalMobs => total.mobs.load(Ordering::Relaxed).to_string(),
        Asked::Time { formatted, world } => {
            let left = next_sweep(state, world)?;
            if formatted {
                clock(left)
            } else {
                left.to_string()
            }
        }
    })
}

/// Seconds to the next sweep of a world, or to the first one of any.
fn next_sweep(state: &State, world: Option<&str>) -> Option<u64> {
    let world = match world {
        Some(name) => Some(find_world(name)?),
        None => None,
    };
    state.with_timers(|timers| {
        timers
            .iter()
            .filter(|(w, t)| t.sweeps && world.is_none_or(|asked| asked == **w))
            .map(|(_, t)| t.sweep.remaining())
            .min()
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parameters_are_told_apart() {
        let time = |formatted, world| Some(Asked::Time { formatted, world });
        assert_eq!(parse("time"), time(false, None));
        assert_eq!(parse("time_formatted"), time(true, None));
        assert_eq!(
            parse("time_world_nether"),
            time(false, Some("world_nether"))
        );
        assert_eq!(parse("time_formatted_world"), time(true, Some("world")));
        assert_eq!(parse("total_mobs"), Some(Asked::TotalMobs));
        assert_eq!(parse("times"), None);
        assert_eq!(parse("time_"), None);
        assert_eq!(parse("other"), None);
    }
}
