//! The functions SoulSweep offers to AI agents, as `soulsweep:tools` of
//! [SoulKit's agreement](https://github.com/hthoene/SoulKit/blob/main/docs/tools.md): what each
//! one is called, does and takes. `crate::tools` answers the calls.

use std::ops::Range;

/// Which function is called.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Id {
    Status,
    Sweep,
    Limits,
    Reload,
}

/// What a function does to the server.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Class {
    /// Changes nothing.
    Read,
    /// Removes entities for good, or may change what is removed.
    Danger,
}

impl Class {
    pub fn word(self) -> &'static str {
        match self {
            Class::Read => "read",
            Class::Danger => "danger",
        }
    }
}

/// What an input may be.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Kind {
    /// A world, so that a reader can keep an agent out of some.
    World,
    Whole(u32, u32),
}

#[derive(Clone, Copy, Debug)]
pub struct Input {
    pub name: &'static str,
    pub kind: Kind,
    pub required: bool,
    pub text: &'static str,
}

#[derive(Clone, Copy, Debug)]
pub struct Tool {
    pub id: Id,
    pub name: &'static str,
    pub class: Class,
    pub text: &'static str,
    pub input: &'static [Input],
}

/// How the functions work together.
pub const GUIDE: &str = "SoulSweep removes dropped items on a timer and can limit crowded mobs. \
    status tells what happens next in each world and what was removed. sweep and limits act on \
    one world and remove for good. They answer when they are done; after a call without an \
    answer, look at status instead of repeating it.";

/// The most worlds in one answer.
pub const PAGE: u32 = 100;

const FROM: Input = Input {
    name: "from",
    kind: Kind::Whole(0, u32::MAX),
    required: false,
    text: "How many worlds to skip; 0 if missing.",
};
const LIMIT: Input = Input {
    name: "limit",
    kind: Kind::Whole(1, PAGE),
    required: false,
    text: "How many worlds at most; 100 if missing.",
};
const WORLD: Input = Input {
    name: "world",
    kind: Kind::World,
    required: true,
    text: "The world, for example minecraft:overworld.",
};

pub const TOOLS: &[Tool] = &[
    Tool {
        id: Id::Status,
        name: "status",
        class: Class::Read,
        text: "Tells for each world when it is swept next, whether sweep and limits can remove \
               anything there, and what was removed since the server started.",
        input: &[FROM, LIMIT],
    },
    Tool {
        id: Id::Sweep,
        name: "sweep",
        class: Class::Danger,
        text: "Removes the dropped items of one world at once, as /soulsweep now does there, and \
               starts its countdown over. What the config keeps stays. Removed items are gone for \
               good. Answers with the numbers when done.",
        input: &[WORLD],
    },
    Tool {
        id: Id::Limits,
        name: "limits",
        class: Class::Danger,
        text: "Removes the mobs and items above the configured limits per chunk in one world, as \
               /soulsweep limits does there. What is removed is gone for good, without drops. \
               Answers with the numbers when done.",
        input: &[WORLD],
    },
    Tool {
        id: Id::Reload,
        name: "reload",
        class: Class::Danger,
        text: "Reads config.toml again, as /soulsweep reload. A changed file may remove more from \
               then on; a rejected one stops all removing until it is fixed.",
        input: &[],
    },
];

/// The entries of a list of `total` that one answer holds.
pub fn page(total: usize, from: Option<u32>, limit: Option<u32>) -> Range<usize> {
    let index = |n: u32| usize::try_from(n).unwrap_or(usize::MAX);
    let start = index(from.unwrap_or(0)).min(total);
    let length = index(limit.unwrap_or(PAGE).clamp(1, PAGE));
    start..start.saturating_add(length).min(total)
}

/// An agent's name for the log. Any plugin can send one, so it is cut and made harmless.
pub fn spoken(agent: &str) -> String {
    agent
        .chars()
        .filter(|c| c.is_alphanumeric() || " ._-".contains(*c))
        .take(32)
        .collect()
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeSet;

    use super::*;

    /// The rules of the agreement a reader leaves a function out for.
    #[test]
    fn every_function_follows_the_agreement() {
        let mut names = BTreeSet::new();
        for tool in TOOLS {
            let name = tool.name;
            assert!(name.starts_with(|c: char| c.is_ascii_lowercase()), "{name}");
            let letters = |c: char| c.is_ascii_lowercase() || "._-".contains(c);
            assert!(name.len() <= 40 && name.chars().all(letters), "{name}");
            assert!(!["describe", "order"].contains(&name));
            assert!(names.insert(name.replace(['.', '-'], "_")), "{name} twice");
            assert!((1..=600).contains(&tool.text.chars().count()), "{name}");
            for input in tool.input {
                assert!(!input.name.starts_with('_'), "{name}");
                assert!(!input.text.is_empty(), "{name}");
            }
        }
        assert!(GUIDE.chars().count() <= 4000);
    }

    #[test]
    fn only_looking_is_not_dangerous() {
        for tool in TOOLS {
            assert_eq!(
                tool.class == Class::Read,
                tool.id == Id::Status,
                "{}",
                tool.name
            );
        }
    }

    #[test]
    fn what_removes_in_a_world_has_to_name_it() {
        for tool in TOOLS
            .iter()
            .filter(|t| [Id::Sweep, Id::Limits].contains(&t.id))
        {
            let named = tool
                .input
                .iter()
                .any(|i| i.name == "world" && i.kind == Kind::World && i.required);
            assert!(named, "{}", tool.name);
        }
    }

    #[test]
    fn worlds_come_in_pages() {
        assert_eq!(page(3, None, None), 0..3);
        assert_eq!(page(500, None, Some(u32::MAX)), 0..100);
        assert_eq!(page(5, Some(9), None), 5..5);
        assert_eq!(page(5, None, Some(0)), 0..1);
    }

    #[test]
    fn an_agent_cannot_write_lines_into_the_log() {
        assert_eq!(spoken("helper-2"), "helper-2");
        assert_eq!(spoken("a\n[WARN] b§c"), "aWARN bc");
        assert_eq!(spoken(&"x".repeat(99)).len(), 32);
    }
}
