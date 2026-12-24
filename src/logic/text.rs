//! Times, names and texts with gaps.

/// An argument of a translated message.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Arg {
    /// Shown as it is.
    Value(String),
    /// A translation key.
    Key(&'static str),
}

/// A world as players call it: the three of Vanilla translated, others by their name.
pub fn world_label(dimension: &str) -> Arg {
    match dimension {
        "minecraft:overworld" => Arg::Key("soulsweep.world.overworld"),
        "minecraft:the_nether" => Arg::Key("soulsweep.world.nether"),
        "minecraft:the_end" => Arg::Key("soulsweep.world.end"),
        other => Arg::Value(
            other
                .split_once(':')
                .map_or(other, |(_, name)| name)
                .to_owned(),
        ),
    }
}

/// `75` as `1:15`, `3600` as `1:00:00`.
pub fn clock(seconds: u64) -> String {
    let (hours, minutes, seconds) = (seconds / 3600, seconds % 3600 / 60, seconds % 60);
    if hours > 0 {
        format!("{hours}:{minutes:02}:{seconds:02}")
    } else {
        format!("{minutes}:{seconds:02}")
    }
}

/// The translation of a warning and the number it names: long times in full minutes.
pub fn warning_words(seconds: u64) -> (&'static str, u64) {
    match seconds {
        1 => ("soulsweep.warning_one", 1),
        s if s >= 120 && s % 60 == 0 => ("soulsweep.warning_minutes", s / 60),
        s => ("soulsweep.warning", s),
    }
}

/// One line of a config problem for the chat: a parse error draws the file over several lines,
/// of which the first says where and the last what.
pub fn summary(problem: &str) -> String {
    let mut lines = problem.lines().map(str::trim).filter(|l| !l.is_empty());
    let first = lines.next().unwrap_or_default();
    match lines.next_back() {
        Some(last) => format!("{first}: {last}"),
        None => first.to_owned(),
    }
}

pub fn fill(template: &str, values: &[(&str, u64)]) -> String {
    values
        .iter()
        .fold(template.to_owned(), |text, (name, value)| {
            text.replace(&format!("{{{name}}}"), &value.to_string())
        })
}

/// The `%s` of a translation filled in order, as the client would.
pub fn fill_in_order(pattern: &str, args: &[String]) -> String {
    let mut args = args.iter();
    let mut parts = pattern.split("%s");
    let mut text = parts.next().unwrap_or_default().to_owned();
    for part in parts {
        text.push_str(args.next().map_or("", String::as_str));
        text.push_str(part);
    }
    text
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn times_read_like_a_clock() {
        assert_eq!(clock(0), "0:00");
        assert_eq!(clock(75), "1:15");
        assert_eq!(clock(3601), "1:00:01");
    }

    #[test]
    fn worlds_are_called_by_name() {
        assert_eq!(
            world_label("minecraft:the_nether"),
            Arg::Key("soulsweep.world.nether")
        );
        assert_eq!(world_label("minecraft:farm"), Arg::Value("farm".into()));
        assert_eq!(world_label("spawn"), Arg::Value("spawn".into()));
    }

    #[test]
    fn long_warnings_are_told_in_minutes() {
        assert_eq!(warning_words(1), ("soulsweep.warning_one", 1));
        assert_eq!(warning_words(60), ("soulsweep.warning", 60));
        assert_eq!(warning_words(90), ("soulsweep.warning", 90));
        assert_eq!(warning_words(300), ("soulsweep.warning_minutes", 5));
    }

    #[test]
    fn a_parse_error_becomes_one_line() {
        assert_eq!(
            summary("config-version must be 1"),
            "config-version must be 1"
        );
        assert_eq!(
            summary("TOML parse error at line 2\n  |\n2 | x\n  |   ^\nexpected `=`\n"),
            "TOML parse error at line 2: expected `=`"
        );
    }

    #[test]
    fn gaps_are_filled() {
        assert_eq!(fill("in {seconds}s {x}", &[("seconds", 5)]), "in 5s {x}");
        let args = ["a".to_owned(), "b".to_owned()];
        assert_eq!(fill_in_order("%s: %s of %s.", &args), "a: b of .");
    }
}
