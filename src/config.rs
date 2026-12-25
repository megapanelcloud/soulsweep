//! The plugin's `config.toml` and what it means for one world.

use std::collections::BTreeMap;

use serde::Deserialize;

use soulshale_plugin::TextColor;

use crate::logic::pattern;
use crate::logic::warning::Display;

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
    pub style: Style,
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
    pub warning_display: Display,
    pub announce_result: bool,
    pub min_age_seconds: u32,
    pub keep_death_drops: bool,
    pub keep_named_items: bool,
    pub keep_enchanted_items: bool,
    pub keep_filled_containers: bool,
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

/// The look of what players read.
#[derive(Clone, Debug, PartialEq, Deserialize)]
#[serde(default, rename_all = "kebab-case", deny_unknown_fields)]
pub struct Style {
    /// The name before chat lines; empty for none.
    pub prefix: String,
    pub accent: String,
    pub text: String,
    pub value: String,
    pub error: String,
}

impl Default for Style {
    fn default() -> Style {
        Style {
            prefix: "Sweep".to_owned(),
            accent: "#5fd38d".to_owned(),
            text: "gray".to_owned(),
            value: "white".to_owned(),
            error: "#ff6b6b".to_owned(),
        }
    }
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

impl Rules {
    /// Whether a limit check would look for anything here.
    pub fn has_limits(&self) -> bool {
        self.may_limit && (self.items_per_chunk > 0 || !self.mobs.is_empty())
    }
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
            "minecraft:player_head",
            "minecraft:totem_of_undying",
            "minecraft:trident",
            "minecraft:writable_book",
            "minecraft:written_book",
            "*bundle",
            "*shulker_box",
        ];
        Sweep {
            enabled: true,
            interval_seconds: 600,
            warning_seconds: vec![60, 30, 10, 5, 4, 3, 2, 1],
            warning_display: Display::default(),
            announce_result: true,
            min_age_seconds: 10,
            keep_death_drops: true,
            keep_named_items: true,
            keep_enchanted_items: true,
            keep_filled_containers: true,
            keep_items: keep.map(String::from).to_vec(),
            batch_size: 200,
        }
    }
}

impl Default for Limits {
    fn default() -> Limits {
        // No limits: they remove without a warning, and mob limits also remove bred animals and
        // what farms collect.
        Limits {
            enabled: true,
            interval_seconds: 30,
            items_per_chunk: 0,
            mobs: BTreeMap::new(),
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
            style: Style::default(),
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
        let style = &self.style;
        let colors = [&style.accent, &style.text, &style.value, &style.error];
        if let Some(name) = colors.iter().find(|name| TextColor::parse(name).is_none()) {
            return Err(format!("style: `{name}` is not a colour"));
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

    /// Every item pattern and mob name has to mean something on this server: a typo would
    /// otherwise remove what the admin meant to keep.
    pub fn check_names(&self, items: &[String], entities: &[String]) -> Result<(), String> {
        let own_keep = self.worlds.values().flat_map(|w| &w.keep_items);
        let mut problems: Vec<String> = self
            .sweep
            .keep_items
            .iter()
            .chain(own_keep)
            .filter(|name| {
                let pattern = pattern::qualified(name);
                !items.iter().any(|item| pattern::matches(&pattern, item))
            })
            .map(|name| format!("keep-items: no item matches `{name}`"))
            .collect();
        let own_mobs = self.worlds.values().flat_map(|w| w.mobs.keys());
        let unknown = self
            .limits
            .mobs
            .keys()
            .chain(own_mobs)
            .filter(|name| !entities.contains(&pattern::qualified(name)))
            .map(|name| format!("mobs: no entity type is called `{name}`"));
        problems.extend(unknown);
        if problems.is_empty() {
            Ok(())
        } else {
            Err(problems.join("; "))
        }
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

impl WorldSettings {
    /// Several tables of one world as one. Where they differ, the value that removes less wins.
    pub fn combine<'a>(tables: impl IntoIterator<Item = &'a WorldSettings>) -> WorldSettings {
        let mut all = WorldSettings::default();
        for table in tables {
            all.sweep = forbidding(all.sweep, table.sweep);
            all.limits = forbidding(all.limits, table.limits);
            all.interval_seconds = all.interval_seconds.max(table.interval_seconds);
            if let Some(warnings) = &table.warning_seconds {
                let merged = all.warning_seconds.get_or_insert_default();
                merged.extend(warnings);
                merged.sort_unstable_by(|a, b| b.cmp(a));
                merged.dedup();
            }
            all.keep_items.extend(table.keep_items.iter().cloned());
            if let Some(limit) = table.items_per_chunk {
                let other = all.items_per_chunk.unwrap_or(limit);
                all.items_per_chunk = Some(higher(other, limit));
            }
            for (name, &limit) in &table.mobs {
                let entry = all.mobs.entry(pattern::qualified(name)).or_insert(limit);
                *entry = higher(*entry, limit);
            }
        }
        all
    }
}

/// `false` of either wins.
fn forbidding(a: Option<bool>, b: Option<bool>) -> Option<bool> {
    match (a, b) {
        (Some(a), Some(b)) => Some(a && b),
        _ => a.or(b),
    }
}

/// The more lenient of two limits, where 0 is no limit at all.
fn higher(a: usize, b: usize) -> usize {
    if a == 0 || b == 0 { 0 } else { a.max(b) }
}

/// Players are no mobs and items have a limit of their own. Decorations, stands and thrown
/// tridents hold players' things, bosses and special minecarts are not to be lost. Players build
/// snow and copper golems, and nothing saved tells those from others.
fn can_limit(name: &str) -> bool {
    let name = name.strip_prefix("minecraft:").unwrap_or(name);
    !matches!(
        name,
        "player"
            | "item"
            | "armor_stand"
            | "item_frame"
            | "glow_item_frame"
            | "painting"
            | "leash_knot"
            | "item_display"
            | "block_display"
            | "text_display"
            | "interaction"
            | "marker"
            | "mannequin"
            | "snow_golem"
            | "copper_golem"
            | "wither"
            | "ender_dragon"
            | "elder_guardian"
            | "warden"
            | "trident"
            | "command_block_minecart"
            | "spawner_minecart"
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
    }

    #[test]
    fn built_golems_without_a_mark_are_never_limited() {
        let settings =
            Settings::parse("[limits.mobs]\nsnow_golem = 1\ncopper_golem = 1\niron_golem = 1")
                .unwrap();
        let mobs = settings.rules(None).mobs;
        assert_eq!(mobs.keys().collect::<Vec<_>>(), ["minecraft:iron_golem"]);
    }

    #[test]
    fn limits_are_only_on_when_asked_for() {
        assert!(Settings::default().rules(None).mobs.is_empty());
        assert_eq!(Settings::default().rules(None).items_per_chunk, 0);
        let kept = Settings::parse("[limits]\nitems-per-chunk = 200").unwrap();
        assert_eq!(kept.rules(None).items_per_chunk, 200);
        // A file written by 0.1.0 keeps the limits it lists, without what is never limited now.
        let settings = Settings::parse(
            "[limits.mobs]\n\"minecraft:cow\" = 50\n\"painting\" = 1\n\"wither\" = 1",
        )
        .unwrap();
        let mobs = settings.rules(None).mobs;
        assert_eq!(mobs.keys().collect::<Vec<_>>(), ["minecraft:cow"]);
        assert_eq!(
            settings.ignored_types(),
            ["minecraft:painting", "minecraft:wither"]
        );
    }

    #[test]
    fn unknown_names_are_errors() {
        let items = ["minecraft:diamond_axe".to_owned()];
        let entities = ["minecraft:sheep".to_owned()];
        let check = |text: &str| {
            let mut settings = Settings::parse(text).unwrap();
            if !text.contains("keep-items") {
                settings.sweep.keep_items.clear();
            }
            settings.check_names(&items, &entities)
        };
        assert_eq!(
            check("[sweep]\nkeep-items = [\"Diamond_Axe\", \"*_axe\"]"),
            Ok(())
        );
        assert_eq!(check("[limits.mobs]\nsheep = 0"), Ok(()));
        for (text, wrong) in [
            ("[sweep]\nkeep-items = [\"diamond_ax\"]", "diamond_ax"),
            ("[sweep]\nkeep-items = [\"*_sword\"]", "*_sword"),
            ("[worlds.w]\nkeep-items = [\"stik\"]", "stik"),
            ("[limits.mobs]\n\"minecraft:cheep\" = 3", "minecraft:cheep"),
            ("[worlds.w]\nmobs = { cheap = 3 }", "cheap"),
        ] {
            let problem = check(text).unwrap_err();
            assert!(problem.contains(&format!("`{wrong}`")), "{problem}");
        }
    }

    #[test]
    fn two_tables_of_a_world_take_the_careful_values() {
        let settings = Settings::parse(
            "[worlds.a]\nsweep = true\ninterval-seconds = 900\nkeep-items = [\"stick\"]\n\
             items-per-chunk = 5\nmobs = { cow = 3, pig = 2 }\n\
             [worlds.b]\nsweep = false\nlimits = false\ninterval-seconds = 60\n\
             items-per-chunk = 0\nmobs = { \"minecraft:cow\" = 9, pig = 0 }",
        )
        .unwrap();
        let both = WorldSettings::combine(settings.worlds.values());
        assert_eq!((both.sweep, both.limits), (Some(false), Some(false)));
        assert_eq!(both.interval_seconds, Some(900));
        assert_eq!(both.keep_items, ["stick"]);
        assert_eq!(both.items_per_chunk, Some(0));
        assert_eq!(both.mobs.get("minecraft:cow"), Some(&9));
        assert_eq!(both.mobs.get("minecraft:pig"), Some(&0));
        assert_eq!(WorldSettings::combine([]), WorldSettings::default());
    }
}
