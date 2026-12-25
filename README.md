<img src="docs/images/icon.png" alt="" width="96" align="right">

# SoulSweep

[![License: Apache-2.0](https://img.shields.io/badge/license-Apache--2.0-blue)](LICENSE)

Clear lag for [Soulshale](https://soulshale.org) servers: removes dropped items on a timer after a
countdown and can limit crowded mobs and items, while named and tamed animals stay safe.

![Dropped items, a named wolf, a named pig and a boss bar counting down](docs/images/sweep-warning.png)

![The same place afterwards: the items are gone, both animals are still there](docs/images/sweep-done.png)

*Before and after a sweep on a test server.*

> [!TIP]
> **Need a Minecraft server?** Host your Soulshale server at [MegaPanel](https://megapanel.cloud/): free Soulshale package, plugins, console and backups in one panel.

## Features

- Removes dropped items in every world on a timer, with a countdown for the players of that world
  in a boss bar, above the hotbar or in chat.
- Removes at once with `/soulsweep now`.
- Can limit the item stacks in one chunk and the mob types you choose; both are off until you
  set them.
- Spares what players would miss, without any setup.
- Its own settings for every world.
- Works on each world's own thread, a few entities per tick.
- Texts in English and German, or your own with placeholders.
- A clickable help with `/soulsweep`.
- **Functions for AI agents** with [SoulMCP](https://github.com/hthoene/SoulMCP).

SoulSweep leaves to Soulshale what it already does: finding the cause of lag (`/soulshale lag`),
activation range and merging of items.

## Installation

1. Download `soulsweep-<version>.soul` from the
   [releases page](https://github.com/megapanelcloud/soulsweep/releases) and put it into the
   server's `plugins/` folder.
2. Restart the server. The settings appear in `plugins/soulsweep/config.toml`.

Version 0.3.0 needs Soulshale `0.1.0-beta.39` or newer and was tested on `0.1.0-beta.39`
(Minecraft 26.4.1). The released package holds a library for Linux on x86_64; for other systems,
build it from source.

Updating from an older version: your `config.toml` stays as it is, including its limits and its
`keep-items` list. From 0.2.0 on the warnings show in a boss bar; `warning-display = "chat"` under
`[sweep]` brings the chat lines back. To get the removal defaults of a new file from 0.1.1 or older:

- add `"minecraft:writable_book"` and `"minecraft:player_head"` to `keep-items`
- set `items-per-chunk = 0`
- delete the lines under `[limits.mobs]`

Named or marked item entities and filled containers are kept right away, without any change.

## What is never removed

**Mobs** that are any of these:

- named, tamed or owned by a player, foxes that trust one
- iron golems a player built, and every snow and copper golem, because nothing saved tells whether
  a player built one
- leashed, riding something or ridden, also by a player
- wearing a saddle, a chest, horse or wolf armour or a harness
- carrying a block, items in an inventory or chest, or an item in a hand. The plain weapon a
  skeleton, wither skeleton, stray, bogged, pillager, vindicator or piglin spawns with does not count
- set never to despawn, for example because they picked up a player's items or came out of a bucket
- villagers with a job or trading experience, zombie villagers that are being cured
- without AI or invulnerable, as the characters of server plugins and maps often are

Chest and hopper minecarts and chest boats with items inside stay too. Players, armour stands,
item frames, paintings, leash knots, displays, interactions, markers, mannequins, thrown tridents,
command block and spawner minecarts, the wither, ender dragon, elder guardian and warden are never
limited.

**Items** that are any of these:

- dropped by a player who died
- younger than 10 seconds
- named, with an item name or custom data (as the items of other plugins often are), or enchanted
- lying as an entity with a custom name or with data of another plugin
- holding something, as a chest item with its contents does
- of a kept type: beacon, dragon egg, elytra, enchanted golden apple, filled map, heavy core, mace,
  nether star, netherite items, player head, totem of undying, trident, book and quill, written
  book, bundles and shulker boxes
- set never to despawn or never to be picked up, as decorations are

The settings `keep-death-drops`, `keep-named-items`, `keep-enchanted-items`,
`keep-filled-containers`, `keep-items` and `min-age-seconds` change what is kept.

![Thirty chickens and one named Henrietta, then only four of them, Henrietta among them](docs/images/limits.png)

*A limit of 4 chickens per chunk, before and after `/soulsweep limits`.*

## Commands and permissions

| Command | What it does | Permission | Default |
|---|---|---|---|
| `/soulsweep`, `/soulsweep help` | The commands you may use; a click types one | none | everyone |
| `/soulsweep status` | When each world is swept next, and what was removed | `soulsweep.command.status` | everyone |
| `/soulsweep now` | Removes dropped items in every world at once | `soulsweep.command.now` | operators |
| `/soulsweep limits` | Checks the limits at once | `soulsweep.command.limits` | operators |
| `/soulsweep reload` | Reads `config.toml` again | `soulsweep.command.reload` | operators |

The console may run all of them.

![The clickable help of SoulSweep in chat](docs/images/help.png)

## Configuration

By default items are swept every 10 minutes; a boss bar counts down the last 60 seconds.
**The limits per chunk are off**, for items and for mobs: set `items-per-chunk`, or uncomment the
examples under `[limits.mobs]`. Limits you set are checked every 30 seconds. Every key, the settings of single worlds and the
defaults are described in
[docs/CONFIGURATION.md](docs/CONFIGURATION.md).

> [!WARNING]
> The item limit removes surplus item stacks **without a warning in chat**. Item stacks that are
> kept count towards the limit, so in such a chunk more of the other stacks go.

> [!WARNING]
> A mob limit removes every surplus mob of that type in a chunk, **including bred and dyed animals
> and what a mob farm collects**, without drops or experience. The log names the type, the number
> and the chunk of what was removed.

A config with a misspelled key, a wrong value or an item or mob name the server does not know is
rejected as a whole: nothing is removed until it is fixed and `/soulsweep reload` is run.

## AI agents

With [SoulMCP](https://github.com/hthoene/SoulMCP) installed, an AI agent can use these
functions of SoulSweep, within the rights its key has. Without it nothing changes.

| Function | Does | Class |
|---|---|---|
| `status` | When each world is swept next, whether anything can be removed there, and what was removed | read |
| `sweep` | Removes the dropped items of one world, as `/soulsweep now` does there | danger |
| `limits` | Applies the limits per chunk to one world, as `/soulsweep limits` does there | danger |
| `reload` | Reads `config.toml` again, as `/soulsweep reload` | danger |

By default SoulMCP asks a person before a `danger` function runs.
[Rights, answers and the log](docs/CONFIGURATION.md#functions-for-ai-agents).

## Placeholders

With [soulshale-placeholders](https://github.com/MobilGame06/soulshale-placeholders), or any plugin
that asks the server for them. SoulSweep runs without it.

| Placeholder | Value | Example |
|---|---|---|
| `%soulsweep_time%` | Seconds to the next timed sweep of any world | `574` |
| `%soulsweep_time_formatted%` | The same as a clock | `9:34` |
| `%soulsweep_time_<world>%` | Seconds to the next sweep of a world | `%soulsweep_time_world_nether%` → `874` |
| `%soulsweep_time_formatted_<world>%` | The same as a clock | `14:34` |
| `%soulsweep_last_items%` | Items the last sweep that found something removed | `60` |
| `%soulsweep_total_items%` | Items removed since the server started | `5000` |
| `%soulsweep_total_mobs%` | Mobs removed since the server started | `840` |

The time placeholders stay as written when no timed sweep is running for them.

## Performance

Measured with `/soulshale lag` on a test server in the flat overworld, with 5,000 item stacks and
2,000 cows, chickens and zombies, and limits of 10 per type and chunk (version 0.1.0):

| | Time per tick | TPS |
|---|---|---|
| Before | 96.1 ms | 10.3 |
| 10 seconds with the sweep and the limit check (SoulSweep: 0.8 ms per tick) | 40.8 ms | 23.1 (catching up) |
| After | 24.1 ms | 20.0 |

All 5,000 stacks and 840 surplus mobs were gone within about two seconds. Your numbers depend on
your hardware and world.

## Good to know

- Only loaded chunks are looked at. Items in unloaded chunks do not age and do no harm.
- Limits count per chunk (16 x 16 blocks). A farm across a chunk border has the limit on each side.
- Removed mobs vanish without loot or experience. Which of the surplus mobs and items go is not
  defined.
- Mobs and items that are never removed still count towards a limit.
- Items a player throws away on purpose are swept like any other once they are old enough.
- Drops of a death are marked within 8 blocks of the player, one tick later, and keep the mark for
  good; Vanilla still despawns them after five minutes of ticking.
- A shorter interval set by a reload applies at once, a longer one after the next sweep.
- Soulshale's own lookup does not know `world_nether` and `world_the_end`; SoulSweep resolves both
  for the default world.

## Building

Rust 1.99 is needed (`rust-toolchain.toml` picks it).

```
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo test
scripts/package.sh
```

`scripts/package.sh` writes `dist/soulsweep-<version>.soul` and `dist/SHA256SUMS`.

## License

SoulSweep is licensed under the [Apache License 2.0](LICENSE). The licences of the libraries
compiled into it are in [THIRD_PARTY_LICENSES](THIRD_PARTY_LICENSES); the `.soul` package also
carries the notices of the Rust standard library. The MegaPanel name and logo are not covered by
the Apache-2.0 license.

---
Made by [MegaPanel](https://megapanel.cloud/) · Host your Soulshale server now at [megapanel.cloud](https://megapanel.cloud/)

Not an official Minecraft product. Not approved by or associated with Mojang or Microsoft.
