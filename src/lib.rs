//! SoulSweep: removes dropped items on a timer and limits crowded mobs.
//!
//! * [`logic`] holds the rules without server calls, [`config`] the settings and [`facts`]
//!   reads entity data for the rules;
//! * [`sweep`] counts down, removes and tells players, [`events`] marks death drops,
//!   [`commands`] is `/soulsweep`, [`placeholders`] answers `%soulsweep_…%`.
//!
//! Every entity is handled on the thread of its world. No lock is held during a call into the
//! server.

mod commands;
mod config;
mod events;
mod facts;
mod logic;
mod placeholders;
mod state;
mod storage;
mod sweep;

use std::sync::Arc;

use soulshale_plugin::prelude::*;
use soulshale_plugin::{Concurrent, ConcurrentPlugin};

use crate::config::Settings;
use crate::state::{State, find_world};

pub struct SoulSweep {
    state: Arc<State>,
}

impl ConcurrentPlugin for SoulSweep {
    fn load(load: &mut Load<Self, Concurrent>) -> Result<Self> {
        // Writes the default file on the first start.
        load.config(config::DEFAULTS)?;
        let settings = storage::read_config().unwrap_or_else(|problem| {
            soulshale_plugin::error!(
                "config.toml cannot be read, nothing is removed until it is fixed and \
                 /soulsweep reload is run: {problem}"
            );
            Settings::disabled()
        });
        events::register(load)?;
        commands::register(load)?;
        let state = Arc::new(State::new(settings)?);
        Ok(SoulSweep { state })
    }

    fn enable(&self, _: &Ctx<'_>) -> Result<()> {
        warn_about(&self.state.settings());
        placeholders::register(&self.state)?;
        sweep::ticker::start(&self.state)
    }
}

/// Parts of a readable config that have no effect.
fn warn_about(settings: &Settings) {
    for name in settings.worlds.keys() {
        if find_world(name).is_none() {
            soulshale_plugin::warn!("config.toml: no loaded world is called `{name}`");
        }
    }
    let ignored = settings.ignored_types();
    if !ignored.is_empty() {
        soulshale_plugin::warn!(
            "config.toml: these have no mob limit and are left alone: {}",
            ignored.join(", ")
        );
    }
}

soulshale_plugin::export_plugin!(concurrent SoulSweep);
