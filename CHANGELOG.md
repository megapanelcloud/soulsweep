# Changelog

All notable changes to this project are documented in this file. The format follows
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/).

## [0.3.0] - 2026-12-26

### Added

- Functions for AI agents with [SoulMCP](https://github.com/hthoene/SoulMCP): `status`, `sweep`,
  `limits` and `reload`. The three that remove or may change what is removed are marked `danger`.

### Changed

- Needs Soulshale `0.1.0-beta.39` or newer.
- The Linux package runs with glibc 2.28 or newer.

### Fixed

- Values of other plugins' placeholders in your own `[messages]` texts are shown as plain text:
  a player's nickname can no longer add clickable parts or colours to them.

## [0.2.0] - 2026-12-24

### Changed

- The countdown to a sweep is a boss bar instead of a chat line at every warning. This applies to
  an existing `config.toml` too: `warning-display = "chat"` under `[sweep]` brings the lines back,
  `"actionbar"` shows them above the hotbar, `"off"` turns them off. Your own `[messages] warning`
  shows in the same place.
- Messages share one look: a `Sweep » ` prefix, one colour for text and one for numbers, set under
  the new `[style]` table. Worlds are called "Overworld", "Nether" and "The End" instead of their
  dimension keys.
- `/soulsweep now` and `/soulsweep limits` say "nothing to remove" instead of counting zeros, and
  whoever runs `now` no longer gets the announcement on top of the answer.
- A rejected `config.toml` is explained in one line in chat; the log holds the details.
- If you keep your own `lang/` files, remove `[SoulSweep] ` from them: the plugin adds the prefix.

### Added

- `/soulsweep` and `/soulsweep help`: a clickable list of the commands you may use.
- `/soulsweep limits` says so when no limit is set.
- English texts for keys that an installed `lang/en_us.json` lacks.

## [0.1.2] - 2026-12-24

### Changed

- The item limit per chunk is off by default. When switched on, it removes items without a warning
  in chat. An existing `config.toml` keeps its `items-per-chunk`: set it to `0` to switch it off.
- Book and quill (`minecraft:writable_book`) and player heads are kept by default. An existing
  `config.toml` keeps its `keep-items` list: add `"minecraft:writable_book"` and
  `"minecraft:player_head"` yourself.
- Snow golems and copper golems are never limited, because nothing saved tells whether a player
  built one. A limit listed for them is ignored with a warning in the log.

### Added

- `keep-filled-containers` (default `true`): items with something inside are kept. This applies to
  an existing `config.toml` too.

### Fixed

- Dropped items whose entity has a custom name or plugin data are kept, as far as
  `keep-named-items` is on.

## [0.1.1] - 2026-12-24

### Changed

- Mob limits are off by default; `config.toml` lists them as comments. An existing `config.toml`
  keeps its limits.
- Removed mobs are logged with type, number and chunk.
- A config with an item or mob name the server does not know is rejected, and a rejected reload
  stops all removing until the file is fixed.

### Fixed

- Mounts, boats and minecarts with a player on them are no longer removed by a limit.
- Limits never remove chest or hopper minecarts and chest boats with items inside, mobs that carry
  an item or a block, decorations, displays, mannequins, thrown tridents or bosses.
- Items with an item name or custom data are kept like named items.
- Two tables for the same world are combined instead of one of them being ignored.
- The plugin loads with an unreadable `config.toml`, so `/soulsweep reload` works once it is fixed.
- A world that cannot be started no longer keeps the other worlds from being worked on.

## [0.1.0] - 2026-12-24

### Added

- Timed removal of dropped items per world, with warnings in chat beforehand, and `/soulsweep now`.
- Limits per chunk for mobs, by type, and for item stacks, and `/soulsweep limits`.
- Named, tamed, leashed, ridden, saddled and other mobs a player would miss are never removed.
- Items are spared by type, custom name, enchantment, age and after a player's death.
- Settings per world, permissions, English and German texts, placeholders and `/soulsweep status`.
