//! Reads what the rules need out of an entity's saved data.

use soulshale_plugin::nbt::{Compound, Nbt};

use crate::logic::protect::{Item, Mob, spawn_gear};

pub fn item(data: &Compound) -> Option<Item> {
    let stack = data.get("Item")?.as_compound()?;
    let id = stack.get("id")?.as_str()?.to_owned();
    let components = compound(stack, "components");
    let has = |name: &str| components.is_some_and(|c| c.get(name).is_some());
    Some(Item {
        id,
        count: number(stack, "count")
            .and_then(|n| u32::try_from(n).ok())
            .unwrap_or(1),
        age: number(data, "Age").and_then(to_i32).unwrap_or(0),
        pickup_delay: number(data, "PickupDelay").and_then(to_i32).unwrap_or(0),
        // Plugin items often carry their name or their identity in these, and plugins also
        // name or mark the dropped entity itself.
        named: has("minecraft:custom_name")
            || has("minecraft:item_name")
            || has("minecraft:custom_data")
            || data.get("CustomName").is_some()
            || plugin_data(data),
        enchanted: has("minecraft:enchantments") || has("minecraft:stored_enchantments"),
        // What cannot be read counts as filled.
        filled: components
            .and_then(|c| c.get("minecraft:container"))
            .is_some_and(|c| c.as_list().is_none_or(|l| !l.is_empty())),
    })
}

/// Persistent data of another plugin on an entity. SoulSweep's own mark of a death drop has a
/// setting of its own.
fn plugin_data(data: &Compound) -> bool {
    data.get("BukkitValues").is_some_and(|values| {
        values
            .as_compound()
            .is_none_or(|v| v.iter().any(|(key, _)| !key.starts_with("soulsweep:")))
    })
}

/// `mounted` is asked of the server: the saved data does not name what an entity rides, nor
/// the players on it. `kind` is the entity type.
pub fn mob(data: &Compound, kind: &str, mounted: bool) -> Mob {
    let flag = |name: &str| data.get(name).and_then(Nbt::as_bool).unwrap_or(false);
    // A saddle, or armour, a carpet or a harness on the body.
    let geared = compound(data, "equipment")
        .is_some_and(|e| e.get("saddle").is_some() || e.get("body").is_some());
    let filled = |name: &str| {
        data.get(name)
            .and_then(Nbt::as_list)
            .is_some_and(|l| !l.is_empty())
    };
    Mob {
        named: data.get("CustomName").is_some(),
        // Foxes trust, and golems may have been built by a player.
        tamed: flag("Tame")
            || data.get("Owner").is_some()
            || filled("Trusted")
            || flag("PlayerCreated"),
        leashed: data.get("leash").is_some(),
        mounted: mounted || data.get("Passengers").is_some(),
        // A zombie villager that is being cured must not vanish either.
        persistent: flag("PersistenceRequired")
            || flag("FromBucket")
            || number(data, "ConversionTime").is_some_and(|t| t > 0),
        // Chest and hopper minecarts and chest boats hold items or still have their loot, and
        // endermen hold blocks.
        carrying: geared
            || holds_something(data, kind)
            || filled("Inventory")
            || filled("Items")
            || data.get("LootTable").is_some()
            || data.get("carriedBlockState").is_some()
            || flag("ChestedHorse"),
        employed: employed(data),
        staged: flag("NoAI") || flag("Invulnerable"),
    }
}

/// An item in a hand, other than a plain weapon the mob spawned with.
fn holds_something(data: &Compound, kind: &str) -> bool {
    let Some(equipment) = compound(data, "equipment") else {
        return false;
    };
    ["mainhand", "offhand"]
        .iter()
        .filter_map(|hand| compound(equipment, hand))
        .any(|stack| {
            let id = stack.get("id").and_then(Nbt::as_str).unwrap_or_default();
            stack.get("components").is_some() || !spawn_gear(kind, id)
        })
}

fn employed(data: &Compound) -> bool {
    // Zombie villagers, which alone save a conversion time, spawn with a random job.
    let job = data.get("ConversionTime").is_none()
        && compound(data, "VillagerData")
            .and_then(|v| v.get("profession"))
            .and_then(Nbt::as_str)
            .is_some_and(|p| p != "minecraft:none");
    job || number(data, "Xp").is_some_and(|xp| xp > 0)
}

fn compound<'a>(data: &'a Compound, name: &str) -> Option<&'a Compound> {
    data.get(name).and_then(Nbt::as_compound)
}

fn number(data: &Compound, name: &str) -> Option<i64> {
    data.get(name).and_then(Nbt::as_i64)
}

fn to_i32(n: i64) -> Option<i32> {
    i32::try_from(n).ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_an_item() {
        let data = Compound::new()
            .with("Age", Nbt::Short(300))
            .with("PickupDelay", Nbt::Short(10))
            .with(
                "Item",
                Compound::new()
                    .with("id", "minecraft:stick")
                    .with("count", Nbt::Int(7))
                    .with(
                        "components",
                        Compound::new().with("minecraft:custom_name", "x"),
                    ),
            );
        let expected = Item {
            id: "minecraft:stick".to_owned(),
            count: 7,
            age: 300,
            pickup_delay: 10,
            named: true,
            enchanted: false,
            filled: false,
        };
        assert_eq!(item(&data), Some(expected));
        assert_eq!(item(&Compound::new()), None);
    }

    #[test]
    fn reads_what_binds_a_mob_to_a_player() {
        assert_eq!(
            mob(&Compound::new(), "minecraft:cow", false),
            Mob::default()
        );
        let plain = Compound::new()
            .with("PersistenceRequired", false)
            .with("Inventory", Nbt::List(Vec::new()))
            .with(
                "VillagerData",
                Compound::new().with("profession", "minecraft:none"),
            )
            .with("Xp", Nbt::Int(0))
            .with("Trusted", Nbt::List(Vec::new()));
        assert!(!mob(&plain, "minecraft:cow", false).stays());
        let farmer = Compound::new().with("profession", "minecraft:farmer");
        let villager = plain.clone().with("VillagerData", farmer);
        assert!(mob(&villager, "minecraft:villager", false).stays());
        let zombie = villager.with("ConversionTime", Nbt::Int(-1));
        assert!(!mob(&zombie, "minecraft:zombie_villager", false).stays());
        let kept = [
            ("CustomName", Nbt::String("Bob".to_owned())),
            ("Owner", Nbt::IntArray(vec![1, 2, 3, 4])),
            ("Tame", Nbt::Byte(1)),
            ("leash", Nbt::Compound(Compound::new())),
            ("PersistenceRequired", Nbt::Byte(1)),
            ("FromBucket", Nbt::Byte(1)),
            ("ChestedHorse", Nbt::Byte(1)),
            ("Inventory", Nbt::List(vec![Nbt::Byte(1)])),
            ("Xp", Nbt::Int(3)),
            ("NoAI", Nbt::Byte(1)),
            ("Invulnerable", Nbt::Byte(1)),
            ("Trusted", Nbt::List(vec![Nbt::IntArray(vec![1, 2, 3, 4])])),
            ("PlayerCreated", Nbt::Byte(1)),
            ("ConversionTime", Nbt::Int(3600)),
            (
                "equipment",
                Nbt::Compound(Compound::new().with("body", Compound::new())),
            ),
        ];
        for (name, value) in kept {
            assert!(
                mob(&plain.clone().with(name, value), "minecraft:cow", false).stays(),
                "{name}"
            );
        }
        assert!(mob(&plain, "minecraft:cow", true).stays());
    }

    #[test]
    fn carried_things_are_more_than_spawn_weapons() {
        let held = |item: &str| {
            let stack = Compound::new().with("id", item);
            Compound::new().with("equipment", Compound::new().with("mainhand", stack))
        };
        let bow = held("minecraft:bow");
        assert!(!mob(&bow, "minecraft:skeleton", false).stays());
        assert!(mob(&bow, "minecraft:allay", false).stays());
        assert!(mob(&held("minecraft:diamond"), "minecraft:skeleton", false).stays());
        let marked = Compound::new()
            .with("id", "minecraft:bow")
            .with("components", Compound::new());
        let marked = Compound::new().with("equipment", Compound::new().with("offhand", marked));
        assert!(mob(&marked, "minecraft:skeleton", false).stays());
        let cart = Compound::new().with("Items", Nbt::List(vec![Nbt::Byte(1)]));
        assert!(mob(&cart, "minecraft:chest_minecart", false).stays());
        let enderman = Compound::new().with("carriedBlockState", Compound::new());
        assert!(mob(&enderman, "minecraft:enderman", false).stays());
    }

    #[test]
    fn names_and_plugin_data_on_the_entity_count_as_names() {
        let plain = Compound::new().with("Item", Compound::new().with("id", "minecraft:stick"));
        let named =
            |key: &str, value: Nbt| item(&plain.clone().with(key, value)).is_some_and(|i| i.named);
        let values = |key: &str| Nbt::Compound(Compound::new().with(key, Nbt::Int(1)));
        assert!(!item(&plain).is_some_and(|i| i.named));
        assert!(named("CustomName", Nbt::String("Prize".to_owned())));
        assert!(named("BukkitValues", values("other:id")));
        assert!(named("BukkitValues", Nbt::Int(1)));
        assert!(!named("BukkitValues", values("soulsweep:death-drop")));
        assert!(!named("BukkitValues", Nbt::Compound(Compound::new())));
    }

    #[test]
    fn only_a_container_with_something_in_it_is_filled() {
        let filled = |content: Vec<Nbt>| {
            let components = Compound::new().with("minecraft:container", Nbt::List(content));
            let stack = Compound::new()
                .with("id", "minecraft:chest")
                .with("components", components);
            item(&Compound::new().with("Item", stack)).is_some_and(|i| i.filled)
        };
        assert!(filled(vec![Nbt::Compound(Compound::new())]));
        assert!(!filled(Vec::new()));
    }

    #[test]
    fn item_names_and_custom_data_count_as_names() {
        for component in ["minecraft:item_name", "minecraft:custom_data"] {
            let stack = Compound::new()
                .with("id", "minecraft:tripwire_hook")
                .with("components", Compound::new().with(component, "x"));
            let data = Compound::new().with("Item", stack);
            assert!(item(&data).is_some_and(|i| i.named), "{component}");
        }
    }
}
