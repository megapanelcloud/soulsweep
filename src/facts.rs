//! Reads what the rules need out of an entity's saved data.

use soulshale_plugin::nbt::{Compound, Nbt};

use crate::logic::protect::{Item, Mob};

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
        named: has("minecraft:custom_name"),
        enchanted: has("minecraft:enchantments") || has("minecraft:stored_enchantments"),
    })
}

/// `mounted` is asked of the server: the saved data does not name what an entity rides.
pub fn mob(data: &Compound, mounted: bool) -> Mob {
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
        carrying: geared || filled("Inventory") || flag("ChestedHorse"),
        employed: employed(data),
        staged: flag("NoAI") || flag("Invulnerable"),
    }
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
        };
        assert_eq!(item(&data), Some(expected));
        assert_eq!(item(&Compound::new()), None);
    }

    #[test]
    fn reads_what_binds_a_mob_to_a_player() {
        assert_eq!(mob(&Compound::new(), false), Mob::default());
        let plain = Compound::new()
            .with("PersistenceRequired", false)
            .with("Inventory", Nbt::List(Vec::new()))
            .with(
                "VillagerData",
                Compound::new().with("profession", "minecraft:none"),
            )
            .with("Xp", Nbt::Int(0))
            .with("Trusted", Nbt::List(Vec::new()));
        assert!(!mob(&plain, false).stays());
        let farmer = Compound::new().with("profession", "minecraft:farmer");
        let villager = plain.clone().with("VillagerData", farmer);
        assert!(mob(&villager, false).stays());
        let zombie = villager.with("ConversionTime", Nbt::Int(-1));
        assert!(!mob(&zombie, false).stays());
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
                mob(&plain.clone().with(name, value), false).stays(),
                "{name}"
            );
        }
        assert!(mob(&plain, true).stays());
    }
}
