//! The plugin's `config.toml` and what it means for one world.

use std::collections::BTreeMap;

use serde::Deserialize;

use crate::logic::pattern;

pub const DEFAULTS: &str = include_str!("../config.toml");

const VERSION: u32 = 1;
/// The shortest times a config can set, so that a typo does not sweep every tick.
const MIN_INTERVAL: u64 = 10;
const MIN_LIMIT_INTERVAL: u64 = 5;
const MAX_BATCH: usize = 5000;

#[derive(Clone, Debug, PartialEq, Deserialize)]
#[serde(default, rename_all = "kebab-case", deny_unknown_fields)]
pub struct Settings {
    pub config_version: u32,
    pub sweep: Sweep,
    pub limits: Limits,
    pub messages: Messages,
    pub worlds: BTreeMap<String, WorldSettings>,
    /// The config could not be read: nothing is removed, not even by command.
    #[serde(skip)]
    pub unreadable: bool,
}

#[derive(Clone, Debug, PartialEq, Deserialize)]
#[serde(default, rename_all = "kebab-case", deny_unknown_fields)]
pub struct Sweep {
    pub enabled: bool,
    pub interval_seconds: u64,
    pub warning_seconds: Vec<u64>,
    pub announce_result: bool,
    pub min_age_seconds: u32,
    pub keep_death_drops: bool,
    pub keep_named_items: bool,
    pub keep_enchanted_items: bool,
    pub keep_items: Vec<String>,
    pub batch_size: usize,
}

#[derive(Clone, Debug, PartialEq, Deserialize)]
#[serde(default, rename_all = "kebab-case", deny_unknown_fields)]
pub struct Limits {
    pub enabled: bool,
    pub interval_seconds: u64,
    pub items_per_chunk: usize,
    pub mobs: BTreeMap<String, usize>,
}

#[derive(Clone, Debug, Default, PartialEq, Deserialize)]
#[serde(default, rename_all = "kebab-case", deny_unknown_fields)]
pub struct Messages {
    pub warning: String,
    pub result: String,
}

/// What a `[worlds.<name>]` table can change.
#[derive(Clone, Debug, Default, PartialEq, Deserialize)]
#[serde(default, rename_all = "kebab-case", deny_unknown_fields)]
pub struct WorldSettings {
    pub sweep: Option<bool>,
    pub limits: Option<bool>,
    pub interval_seconds: Option<u64>,
    pub warning_seconds: Option<Vec<u64>>,
    pub keep_items: Vec<String>,
    pub items_per_chunk: Option<usize>,
    pub mobs: BTreeMap<String, usize>,
}

/// The rules of one world: the general settings with the world's own on top.
#[derive(Clone, Debug, PartialEq)]
pub struct Rules {
    /// Sweeps and limit checks run by themselves.
    pub sweep: bool,
    pub limits: bool,
    /// The commands may remove here: not in a world whose own table says no.
    pub may_sweep: bool,
    pub may_limit: bool,
    pub interval: u64,
    pub warnings: Vec<u64>,
    pub keep_items: Vec<String>,
    pub items_per_chunk: usize,
    /// Only types with a limit.
    pub mobs: BTreeMap<String, usize>,
}

impl Default for Sweep {
    fn default() -> Sweep {
        let keep = [
            "minecraft:beacon",
            "minecraft:dragon_egg",
            "minecraft:elytra",
            "minecraft:enchanted_golden_apple",
            "minecraft:filled_map",
            "minecraft:heavy_core",
            "minecraft:mace",
            "minecraft:nether_star",
            "minecraft:netherite_*",
            "minecraft:totem_of_undying",
            "minecraft:trident",
            "minecraft:written_book",
            "*bundle",
            "*shulker_box",
        ];
        Sweep {
            enabled: true,
            interval_seconds: 600,
            warning_seconds: vec![60, 30, 10, 5, 4, 3, 2, 1],
            announce_result: true,
            min_age_seconds: 10,
            keep_death_drops: true,
            keep_named_items: true,
            keep_enchanted_items: true,
            keep_items: keep.map(String::from).to_vec(),
            batch_size: 200,
        }
    }
}

impl Default for Limits {
    fn default() -> Limits {
        let groups: [(usize, &[&str]); 3] = [
            (
                50,
                &["chicken", "cow", "mooshroom", "pig", "rabbit", "sheep"],
            ),
            (30, &["squid", "glow_squid", "bat"]),
            (
                40,
                &[
                    "creeper",
                    "drowned",
                    "enderman",
                    "skeleton",
                    "slime",
                    "magma_cube",
                    "spider",
                    "zombie",
                    "zombified_piglin",
                ],
            ),
        ];
        let mobs = groups
            .iter()
            .flat_map(|(limit, names)| names.iter().map(|n| (pattern::qualified(n), *limit)))
            .collect();
        Limits {
            enabled: true,
            interval_seconds: 30,
            items_per_chunk: 200,
            mobs,
        }
    }
}

impl Default for Settings {
    fn default() -> Settings {
        Settings {
            config_version: VERSION,
            sweep: Sweep::default(),
            limits: Limits::default(),
            messages: Messages::default(),
            worlds: BTreeMap::new(),
            unreadable: false,
        }
    }
}

impl Settings {
    /// Reads a config. Anything unknown or out of range is an error: guessing could remove what
    /// the admin meant to keep.
    pub fn parse(text: &str) -> Result<Settings, String> {
        let settings: Settings = toml::from_str(text).map_err(|e| e.to_string())?;
        settings.check()?;
        Ok(settings)
    }

    /// Nothing is removed at all: the stand-in while the config cannot be read.
    pub fn disabled() -> Settings {
        Settings {
            unreadable: true,
            ..Settings::default()
        }
    }

    fn check(&self) -> Result<(), String> {
        if self.config_version != VERSION {
            return Err(format!("config-version must be {VERSION}"));
        }
        if !(1..=MAX_BATCH).contains(&self.sweep.batch_size) {
            return Err(format!("sweep.batch-size must be 1 to {MAX_BATCH}"));
        }
        let intervals = self.worlds.values().filter_map(|w| w.interval_seconds);
        for interval in intervals.chain([self.sweep.interval_seconds]) {
            if interval < MIN_INTERVAL {
                return Err(format!("interval-seconds must be {MIN_INTERVAL} or more"));
            }
        }
        if self.limits.interval_seconds < MIN_LIMIT_INTERVAL {
            return Err(format!(
                "limits.interval-seconds must be {MIN_LIMIT_INTERVAL} or more"
            ));
        }
        Ok(())
    }

    /// The rules of a world with these own settings (`None`: it has none).
    pub fn rules(&self, world: Option<&WorldSettings>) -> Rules {
        let none = WorldSettings::default();
        let world = world.unwrap_or(&none);
        let interval = world
            .interval_seconds
            .unwrap_or(self.sweep.interval_seconds);
        let mut warnings = world
            .warning_seconds
            .clone()
            .unwrap_or_else(|| self.sweep.warning_seconds.clone());
        warnings.retain(|&w| w > 0 && w < interval);
        let keep_items = self
            .sweep
            .keep_items
            .iter()
            .chain(&world.keep_items)
            .map(|p| pattern::qualified(p))
            .collect();
        let mut mobs = BTreeMap::new();
        for (name, limit) in self.limits.mobs.iter().chain(&world.mobs) {
            mobs.insert(pattern::qualified(name), *limit);
        }
        mobs.retain(|name, limit| *limit > 0 && can_limit(name));
        let may_sweep = !self.unreadable && world.sweep != Some(false);
        let may_limit = !self.unreadable && world.limits != Some(false);
        Rules {
            sweep: may_sweep && world.sweep.unwrap_or(self.sweep.enabled),
            limits: may_limit && world.limits.unwrap_or(self.limits.enabled),
            may_sweep,
            may_limit,
            interval,
            warnings,
            keep_items,
            items_per_chunk: world.items_per_chunk.unwrap_or(self.limits.items_per_chunk),
            mobs,
        }
    }

    /// Listed mob types that are never limited, for a warning.
    pub fn ignored_types(&self) -> Vec<String> {
        let own = self.worlds.values().flat_map(|w| w.mobs.keys());
        let mut ignored: Vec<String> = self
            .limits
            .mobs
            .keys()
            .chain(own)
            .map(|name| pattern::qualified(name))
            .filter(|name| !can_limit(name))
            .collect();
        ignored.sort();
        ignored.dedup();
        ignored
    }
}

/// Players are no mobs, armour stands hold players' things, items have a limit of their own.
fn can_limit(name: &str) -> bool {
    !matches!(
        name,
        "minecraft:player" | "minecraft:armor_stand" | "minecraft:item"
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn shipped_config_is_the_default() {
        assert_eq!(Settings::parse(DEFAULTS), Ok(Settings::default()));
        assert_eq!(Settings::parse(""), Ok(Settings::default()));
    }

    #[test]
    fn typos_and_nonsense_are_errors() {
        for text in [
            "[sweep]\nkeep-item = []",
            "[sweep]\ninterval-seconds = 1",
            "[sweep]\nbatch-size = 0",
            "[limits]\ninterval-seconds = 1",
            "[worlds.world]\ninterval-seconds = 0",
            "config-version = 2",
        ] {
            assert!(Settings::parse(text).is_err(), "{text}");
        }
        let broken = Settings::disabled().rules(None);
        assert!(!broken.sweep && !broken.limits && !broken.may_sweep && !broken.may_limit);
    }

    #[test]
    fn commands_work_without_timers_but_not_in_a_world_that_opted_out() {
        let settings = Settings::parse(
            "[sweep]\nenabled = false\n[limits]\nenabled = false\n\
             [worlds.a]\nsweep = false\nlimits = false\n[worlds.b]\nsweep = true",
        )
        .unwrap();
        let general = settings.rules(None);
        assert!(!general.sweep && general.may_sweep && !general.limits && general.may_limit);
        let a = settings.rules(settings.worlds.get("a"));
        assert!(!a.may_sweep && !a.may_limit);
        assert!(settings.rules(settings.worlds.get("b")).sweep);
    }

    #[test]
    fn a_world_overrides_and_adds() {
        let settings = Settings::parse(
            "[worlds.world_nether]\nsweep = false\ninterval-seconds = 20\n\
             keep-items = [\"blaze_rod\"]\n\
             mobs = { \"cow\" = 0, \"minecraft:blaze\" = 3, \"armor_stand\" = 1 }",
        )
        .unwrap();
        let rules = settings.rules(settings.worlds.get("world_nether"));
        assert!(!rules.sweep && !rules.may_sweep && rules.limits);
        assert_eq!(rules.interval, 20);
        // Warnings that would come at or before the last sweep are left out.
        assert_eq!(rules.warnings, [10, 5, 4, 3, 2, 1]);
        assert!(rules.keep_items.contains(&"minecraft:blaze_rod".to_owned()));
        assert!(rules.keep_items.contains(&"*shulker_box".to_owned()));
        assert_eq!(rules.mobs.get("minecraft:blaze"), Some(&3));
        assert_eq!(rules.mobs.get("minecraft:cow"), None);
        assert_eq!(rules.mobs.get("minecraft:armor_stand"), None);
        assert_eq!(settings.ignored_types(), ["minecraft:armor_stand"]);
        assert_eq!(settings.rules(None).mobs.get("minecraft:cow"), Some(&50));
    }
}
