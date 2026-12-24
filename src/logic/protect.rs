//! What a player would miss, and is therefore never removed.

use super::pattern;

const TICKS_PER_SECOND: i32 = 20;
/// The age of an item that never despawns, and the pickup delay of one nobody can pick up:
/// both mark items other plugins and map makers use as decoration.
const ENDLESS_AGE: i32 = -32768;
const NEVER_PICKUP: i32 = 32767;

/// A dropped item as far as the rules look at it.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Item {
    pub id: String,
    pub count: u32,
    /// Ticks towards despawning.
    pub age: i32,
    pub pickup_delay: i32,
    pub named: bool,
    pub enchanted: bool,
}

pub struct ItemRules<'a> {
    pub min_age_seconds: u32,
    pub keep_named: bool,
    pub keep_enchanted: bool,
    pub keep: &'a [String],
}

impl Item {
    pub fn stays(&self, rules: &ItemRules<'_>) -> bool {
        let min_age = i64::from(rules.min_age_seconds) * i64::from(TICKS_PER_SECOND);
        self.age == ENDLESS_AGE
            || self.pickup_delay == NEVER_PICKUP
            || i64::from(self.age) < min_age
            || (rules.keep_named && self.named)
            || (rules.keep_enchanted && self.enchanted)
            || rules.keep.iter().any(|p| pattern::matches(p, &self.id))
    }
}

/// A mob as far as the rules look at it.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Mob {
    pub named: bool,
    pub tamed: bool,
    pub leashed: bool,
    /// It rides something or something rides it.
    pub mounted: bool,
    /// Set never to despawn: it picked something up, came out of a bucket, or was kept by a
    /// command or plugin.
    pub persistent: bool,
    /// Wears a saddle or a chest, or carries something in an inventory of its own.
    pub carrying: bool,
    /// A villager with a job or trading experience.
    pub employed: bool,
    /// Without AI or invulnerable, as the characters of server plugins and maps are.
    pub staged: bool,
}

impl Mob {
    pub fn stays(&self) -> bool {
        self.named
            || self.tamed
            || self.leashed
            || self.mounted
            || self.persistent
            || self.carrying
            || self.employed
            || self.staged
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn item() -> Item {
        Item {
            id: "minecraft:cobblestone".to_owned(),
            count: 1,
            age: 400,
            ..Item::default()
        }
    }

    #[test]
    fn only_ordinary_old_items_go() {
        let keep = ["*shulker_box".to_owned()];
        let rules = ItemRules {
            min_age_seconds: 10,
            keep_named: true,
            keep_enchanted: true,
            keep: &keep,
        };
        assert!(!item().stays(&rules));
        assert!(Item { age: 199, ..item() }.stays(&rules));
        assert!(!Item { age: 200, ..item() }.stays(&rules));
        assert!(
            Item {
                age: ENDLESS_AGE,
                ..item()
            }
            .stays(&rules)
        );
        assert!(
            Item {
                pickup_delay: NEVER_PICKUP,
                ..item()
            }
            .stays(&rules)
        );
        assert!(
            Item {
                named: true,
                ..item()
            }
            .stays(&rules)
        );
        assert!(
            Item {
                enchanted: true,
                ..item()
            }
            .stays(&rules)
        );
        let boxed = Item {
            id: "minecraft:blue_shulker_box".to_owned(),
            ..item()
        };
        assert!(boxed.stays(&rules));
        let lax = ItemRules {
            keep_named: false,
            keep_enchanted: false,
            ..rules
        };
        assert!(
            !Item {
                named: true,
                enchanted: true,
                ..item()
            }
            .stays(&lax)
        );
    }

    #[test]
    fn every_bond_to_a_player_spares_a_mob() {
        assert!(!Mob::default().stays());
        let d = Mob::default();
        for mob in [
            Mob { named: true, ..d },
            Mob { tamed: true, ..d },
            Mob { leashed: true, ..d },
            Mob { mounted: true, ..d },
            Mob {
                persistent: true,
                ..d
            },
            Mob {
                carrying: true,
                ..d
            },
            Mob {
                employed: true,
                ..d
            },
            Mob { staged: true, ..d },
        ] {
            assert!(mob.stays(), "{mob:?}");
        }
    }
}
