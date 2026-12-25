//! What every part of the plugin shares.

use std::collections::{HashMap, HashSet};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError, RwLock};

use soulshale_plugin::bossbar::BossBar;
use soulshale_plugin::{Key, Result, World, registry_entries};

use crate::config::{Rules, Settings, WorldSettings};
use crate::logic::timer::Countdown;
use crate::logic::worlds::bukkit_dimension;
use crate::storage;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Work {
    Sweep,
    Limits,
}

/// The countdowns of one world.
pub struct Timers {
    /// Whether the world has timed sweeps, as of the last second.
    pub sweeps: bool,
    pub sweep: Countdown,
    pub limits: Countdown,
}

/// What has been removed since the server started.
#[derive(Default)]
pub struct Totals {
    pub items: AtomicU64,
    pub mobs: AtomicU64,
    /// Items the last finished sweep removed.
    pub last_items: AtomicU64,
}

pub struct State {
    settings: RwLock<Arc<Settings>>,
    pub item_kind: Key,
    timers: Mutex<HashMap<World, Timers>>,
    busy: Mutex<HashSet<(World, Work)>>,
    /// The countdown bars of each world's players.
    bars: Mutex<HashMap<World, HashMap<u128, BossBar>>>,
    pub totals: Totals,
}

/// Held while a world is being worked on; dropping it, also with a task that never ran, frees
/// the world again.
pub struct Busy {
    state: Arc<State>,
    what: (World, Work),
}

impl Busy {
    pub fn world(&self) -> World {
        self.what.0
    }
}

impl Drop for Busy {
    fn drop(&mut self) {
        lock(&self.state.busy).remove(&self.what);
    }
}

/// A poisoned lock still holds usable data: nothing here is left half written.
pub fn lock<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(PoisonError::into_inner)
}

impl State {
    pub fn new(settings: Settings) -> Result<State> {
        Ok(State {
            settings: RwLock::new(Arc::new(settings)),
            item_kind: Key::of("minecraft:item")?,
            timers: Mutex::default(),
            busy: Mutex::default(),
            bars: Mutex::default(),
            totals: Totals::default(),
        })
    }

    pub fn settings(&self) -> Arc<Settings> {
        Arc::clone(&self.settings.read().unwrap_or_else(PoisonError::into_inner))
    }

    pub fn set_settings(&self, settings: Settings) {
        *self
            .settings
            .write()
            .unwrap_or_else(PoisonError::into_inner) = Arc::new(settings);
    }

    /// Reads `config.toml` again; a file with a problem stops all removing. Reads a file, so
    /// call it off the game.
    pub fn reload(&self) -> std::result::Result<(), String> {
        match storage::read_config().and_then(|s| check_names(&s).map(|()| s)) {
            Ok(settings) => {
                crate::warn_about(&settings);
                self.set_settings(settings);
                Ok(())
            }
            Err(problem) => {
                soulshale_plugin::warn!(
                    "config.toml is rejected, nothing is removed until it is fixed: {problem}"
                );
                self.set_settings(Settings::disabled());
                Err(problem)
            }
        }
    }

    /// Seconds to the next timed sweep of a world; `None` without one.
    pub fn next_sweep(&self, world: World, rules: &Rules) -> Option<u64> {
        let left = self.with_timers(|timers| timers.get(&world).map(|t| t.sweep.remaining()));
        left.filter(|_| rules.sweep)
    }

    /// Runs `f` on the countdowns. Make no call into the server inside it.
    pub fn with_timers<R>(&self, f: impl FnOnce(&mut HashMap<World, Timers>) -> R) -> R {
        f(&mut lock(&self.timers))
    }

    /// `None` while the world already has this work going on.
    pub fn claim(self: &Arc<Self>, world: World, work: Work) -> Option<Busy> {
        lock(&self.busy).insert((world, work)).then(|| Busy {
            state: Arc::clone(self),
            what: (world, work),
        })
    }

    /// Hands out a world's bars. Dropping them takes them from the players; that is a call
    /// into the server, so it happens after the lock.
    pub fn take_bars(&self, world: World) -> HashMap<u128, BossBar> {
        lock(&self.bars).remove(&world).unwrap_or_default()
    }

    /// The bars of the worlds that are not `loaded` any more.
    pub fn take_bars_of_other(
        &self,
        loaded: impl Fn(World) -> bool,
    ) -> Vec<HashMap<u128, BossBar>> {
        let mut bars = lock(&self.bars);
        let gone: Vec<World> = bars.keys().copied().filter(|&w| !loaded(w)).collect();
        gone.iter().filter_map(|w| bars.remove(w)).collect()
    }

    pub fn put_bars(&self, world: World, bars: HashMap<u128, BossBar>) {
        // Dropped after the lock, should another call have stored some meanwhile.
        let replaced = lock(&self.bars).insert(world, bars);
        drop(replaced);
    }

    pub fn count(&self, items: u64, mobs: u64) {
        self.totals.items.fetch_add(items, Ordering::Relaxed);
        self.totals.mobs.fetch_add(mobs, Ordering::Relaxed);
    }
}

/// The loaded world of a name. The server's lookup does not know `world_nether` and
/// `world_the_end` for the default world, so those are answered here.
pub fn find_world(name: &str) -> Option<World> {
    World::find(name).ok().or_else(|| {
        let (level, dimension) = bukkit_dimension(name)?;
        let default = World::find(level).ok()? == World::find("minecraft:overworld").ok()?;
        default.then(|| World::find(dimension).ok())?
    })
}

/// The rules of a world: its own tables are found by any name the server knows it by.
pub fn rules_of(settings: &Settings, world: World) -> Rules {
    let own = settings
        .worlds
        .iter()
        .filter(|(name, _)| find_world(name) == Some(world))
        .map(|(_, own)| own);
    settings.rules(Some(&WorldSettings::combine(own)))
}

/// Checks the item and mob names against the server's registries, which answer only once the
/// plugin is being enabled.
pub fn check_names(settings: &Settings) -> std::result::Result<(), String> {
    let entries = |registry: &str| {
        registry_entries(registry).map_err(|e| format!("could not list {registry}: {e}"))
    };
    settings.check_names(
        &entries("minecraft:item")?,
        &entries("minecraft:entity_type")?,
    )
}
