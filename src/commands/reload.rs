//! `/soulsweep reload`.

use std::sync::Arc;

use soulshale_plugin::prelude::*;
use soulshale_plugin::{Invocation, TextColor};

use super::{answer, asker};
use crate::SoulSweep;
use crate::storage;

/// Reads a file, so it runs in the background. A config with a problem changes nothing.
pub fn reload(plugin: &SoulSweep, inv: &Invocation<'_>) -> Result<i32> {
    let state = Arc::clone(&plugin.state);
    let asker = asker(inv);
    scheduler::run_async(move || match storage::read_config() {
        Ok(settings) => {
            crate::warn_about(&settings);
            state.set_settings(settings);
            answer(
                asker,
                "soulsweep.reload.done",
                "config.toml loaded",
                &[],
                TextColor::GREEN,
            );
        }
        Err(problem) => {
            soulshale_plugin::warn!("config.toml was not loaded: {problem}");
            answer(
                asker,
                "soulsweep.reload.failed",
                "config.toml was not loaded, the settings stay: %s",
                &[problem],
                TextColor::RED,
            );
        }
    })?;
    Ok(1)
}
