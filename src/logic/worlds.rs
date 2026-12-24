//! Bukkit's names for the other dimensions of the default world.

/// `world_nether` as the level `world` and the dimension it means, likewise `world_the_end`.
pub fn bukkit_dimension(name: &str) -> Option<(&str, &str)> {
    [
        ("_nether", "minecraft:the_nether"),
        ("_the_end", "minecraft:the_end"),
    ]
    .into_iter()
    .find_map(|(suffix, dimension)| Some((name.strip_suffix(suffix)?, dimension)))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bukkit_names_point_at_dimensions() {
        assert_eq!(
            bukkit_dimension("world_nether"),
            Some(("world", "minecraft:the_nether"))
        );
        assert_eq!(
            bukkit_dimension("my_map_the_end"),
            Some(("my_map", "minecraft:the_end"))
        );
        assert_eq!(bukkit_dimension("world"), None);
    }
}
