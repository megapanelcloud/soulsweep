//! `/soulsweep reload`.

use std::sync::Arc;

use soulshale_plugin::Invocation;
use soulshale_plugin::prelude::*;

use super::{answer, asker};
use crate::SoulSweep;
use crate::logic::text::{Arg, summary};
use crate::messages::Tone;

/// Reads a file, so it runs in the background.
pub fn reload(plugin: &SoulSweep, inv: &Invocation<'_>) -> Result<i32> {
    let state = Arc::clone(&plugin.state);
    let asker = asker(inv);
    scheduler::run_async(move || match state.reload() {
        Ok(()) => answer(&state, asker, "soulsweep.reload.done", &[], Tone::Normal),
        Err(problem) => {
            let args = [Arg::Value(summary(&problem))];
            answer(&state, asker, "soulsweep.reload.failed", &args, Tone::Error);
        }
    })?;
    Ok(1)
}
