//! `/soulsweep reload`.

use std::sync::Arc;

use soulshale_plugin::prelude::*;
use soulshale_plugin::{Invocation, TextColor};

use super::{answer, asker};
use crate::SoulSweep;
use crate::config::Settings;
use crate::state::check_names;
use crate::storage;

/// Reads a file, so it runs in the background. A config with a problem stops all removing.
pub fn reload(plugin: &SoulSweep, inv: &Invocation<'_>) -> Result<i32> {
    let state = Arc::clone(&plugin.state);
    let asker = asker(inv);
    let read = || storage::read_config().and_then(|s| check_names(&s).map(|()| s));
    scheduler::run_async(move || match read() {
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
            soulshale_plugin::warn!(
                "config.toml is rejected, nothing is removed until it is fixed: {problem}"
            );
            state.set_settings(Settings::disabled());
            answer(
                asker,
                "soulsweep.reload.failed",
                "config.toml was not loaded, nothing is removed until it is fixed: %s",
                &[problem],
                TextColor::RED,
            );
        }
    })?;
    Ok(1)
}
