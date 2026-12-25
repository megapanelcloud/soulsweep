//! SoulSweep: removes dropped items on a timer and limits crowded mobs.
//!
//! * [`tools`] offers the same to AI agents,
//! * [`logic`] holds the rules without server calls, [`config`] the settings and [`facts`]
//!   reads entity data for the rules;
//! * [`sweep`] counts down, removes and tells players, [`events`] marks death drops,
//!   [`commands`] is `/soulsweep`, [`messages`] words and colours what players read, [`placeholders`] answers `%soulsweep_…%`.
//!
//! Every entity is handled on the thread of its world. No lock is held during a call into the
//! server.

mod commands;
mod config;
mod events;
mod facts;
mod lang;
mod logic;
mod messages;
mod placeholders;
mod state;
mod storage;
mod sweep;
mod tools;

use std::collections::HashMap;
use std::sync::Arc;

use soulshale_plugin::prelude::*;
use soulshale_plugin::{Concurrent, ConcurrentPlugin};

use crate::config::Settings;
use crate::state::{State, check_names, find_world};

pub struct SoulSweep {
    state: Arc<State>,
}

impl ConcurrentPlugin for SoulSweep {
    fn load(load: &mut Load<Self, Concurrent>) -> Result<Self> {
        // Writes the default file on the first start. A file the server cannot parse must not
        // keep the plugin from loading, or `/soulsweep reload` could not read the fixed one.
        if let Err(e) = load.config(config::DEFAULTS) {
            soulshale_plugin::debug!("config: {e}");
        }
        let settings = storage::read_config().unwrap_or_else(|problem| rejected(&problem));
        events::register(load)?;
        commands::register(load)?;
        tools::register(load)?;
        let state = Arc::new(State::new(settings)?);
        Ok(SoulSweep { state })
    }

    fn enable(&self, _: &Ctx<'_>) -> Result<()> {
        lang::fill_missing()?;
        if let Err(problem) = check_names(&self.state.settings()) {
            self.state.set_settings(rejected(&problem));
        }
        warn_about(&self.state.settings());
        placeholders::register(&self.state)?;
        sweep::ticker::start(&self.state)
    }
}

/// Says what is wrong and stands in with settings that remove nothing.
fn rejected(problem: &str) -> Settings {
    soulshale_plugin::error!(
        "config.toml is rejected, nothing is removed until it is fixed and /soulsweep reload \
         is run: {problem}"
    );
    Settings::disabled()
}

/// Parts of a readable config that have no effect.
fn warn_about(settings: &Settings) {
    let mut tables = HashMap::new();
    for name in settings.worlds.keys() {
        let Some(world) = find_world(name) else {
            soulshale_plugin::warn!("config.toml: no loaded world is called `{name}`");
            continue;
        };
        if let Some(first) = tables.insert(world, name) {
            soulshale_plugin::warn!(
                "config.toml: `{first}` and `{name}` are the same world. Both tables apply, \
                 and where they differ the value that removes less wins"
            );
        }
    }
    let ignored = settings.ignored_types();
    if !ignored.is_empty() {
        soulshale_plugin::warn!(
            "config.toml: these are never limited: {}",
            ignored.join(", ")
        );
    }
}

soulshale_plugin::export_plugin!(concurrent SoulSweep);
