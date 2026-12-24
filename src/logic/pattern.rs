//! Names of items and mobs, with `*` for any text.

/// The name with its namespace; a pattern that starts with `*` already covers every namespace.
pub fn qualified(name: &str) -> String {
    let name = name.trim().to_ascii_lowercase();
    if name.contains(':') || name.starts_with('*') {
        name
    } else {
        format!("minecraft:{name}")
    }
}

pub fn matches(pattern: &str, name: &str) -> bool {
    let mut parts = pattern.split('*');
    let Some(mut rest) = parts.next().and_then(|first| name.strip_prefix(first)) else {
        return false;
    };
    let mut parts = parts.peekable();
    // Without a `*` the whole name has to be used up.
    if parts.peek().is_none() {
        return rest.is_empty();
    }
    while let Some(part) = parts.next() {
        if parts.peek().is_none() {
            return rest.ends_with(part);
        }
        match rest.split_once(part) {
            Some((_, after)) => rest = after,
            None => return false,
        }
    }
    true
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stars_stand_for_any_text() {
        assert!(matches("minecraft:elytra", "minecraft:elytra"));
        assert!(!matches("minecraft:elytra", "minecraft:elytra_x"));
        assert!(matches("*shulker_box", "minecraft:red_shulker_box"));
        assert!(matches("*shulker_box", "minecraft:shulker_box"));
        assert!(!matches("*shulker_box", "minecraft:shulker_shell"));
        assert!(matches(
            "minecraft:netherite_*",
            "minecraft:netherite_sword"
        ));
        assert!(matches("*:*_ore*", "minecraft:iron_ore"));
        assert!(!matches("*:*_ore", "minecraft:ore_iron"));
    }

    #[test]
    fn names_get_the_vanilla_namespace() {
        assert_eq!(qualified(" Cow "), "minecraft:cow");
        assert_eq!(qualified("mod:cow"), "mod:cow");
        assert_eq!(qualified("*bundle"), "*bundle");
    }
}
