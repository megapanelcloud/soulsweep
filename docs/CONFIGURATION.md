# Configuration

The file is `plugins/soulsweep/config.toml`. It is written on the first start and read again with
`/soulsweep reload`. Keys that are left out take their default. A misspelled key, a value out of
range or an item or mob name the server does not know rejects the whole file, because guessing could
remove what you meant to keep. Nothing is removed then until the file is fixed and reloaded; the log
names what is wrong.

`config-version` is the layout of the file; leave it at `1`.

## `[sweep]`

| Key | Default | Meaning |
|---|---|---|
| `enabled` | `true` | Sweep on a timer. `/soulsweep now` works either way. |
| `interval-seconds` | `600` | Seconds between two sweeps of a world, 10 or more. |
| `warning-seconds` | `[60, 30, 10, 5, 4, 3, 2, 1]` | When the players of the world are warned; `[]` for no warnings. |
| `warning-display` | `"bossbar"` | Where the warnings show, see below. |
| `announce-result` | `true` | Tell the players of a world how much was removed. |
| `min-age-seconds` | `10` | Younger items are left alone. |
| `keep-death-drops` | `true` | Leave what a player dropped when they died. |
| `keep-named-items` | `true` | Leave items with a custom name, an item name, custom data or plugin data (`BukkitValues`), on the stack or on the dropped entity, as the items of other plugins often have. |
| `keep-enchanted-items` | `true` | Leave enchanted items and enchanted books. |
| `keep-filled-containers` | `true` | Leave items with something inside (the `minecraft:container` component). |
| `keep-items` | see below | Item types that are never removed. |
| `batch-size` | `200` | Entities looked at per tick and world, 1 to 5000. Used by sweeps and limit checks. |

`warning-display` is one of:

| Value | What players of the world see |
|---|---|
| `"bossbar"` | One bar at the top of the screen that counts down every second and turns red for the last 10. It starts at the largest entry of `warning-seconds`, 60 seconds before the sweep at most; entries further ahead are told in chat. |
| `"actionbar"` | A line above the hotbar at each entry of `warning-seconds`. |
| `"chat"` | A chat line at each entry of `warning-seconds`. |
| `"off"` | No warnings. |

`keep-items` takes item names with or without `minecraft:`; `*` stands for any text. Every entry has
to match at least one item. A list of your own replaces the default one:

```toml
keep-items = [
    "minecraft:beacon", "minecraft:dragon_egg", "minecraft:elytra",
    "minecraft:enchanted_golden_apple", "minecraft:filled_map", "minecraft:heavy_core",
    "minecraft:mace", "minecraft:nether_star", "minecraft:netherite_*", "minecraft:player_head",
    "minecraft:totem_of_undying", "minecraft:trident", "minecraft:writable_book",
    "minecraft:written_book", "*bundle", "*shulker_box",
]
```

Items that never despawn or cannot be picked up are always left alone.

## `[limits]`

| Key | Default | Meaning |
|---|---|---|
| `enabled` | `true` | Check the limits on a timer. `/soulsweep limits` works either way. |
| `interval-seconds` | `30` | Seconds between two checks of a world, 5 or more. |
| `items-per-chunk` | `0` | Item stacks in one chunk, `0` for no limit. |

> [!WARNING]
> An item limit removes the surplus stacks **without a warning in chat**, at the next check.

The items `[sweep]` keeps are never removed by the limit, but they **count towards it**. A chunk
with many of them therefore loses more of its other items: with a limit of 10, 8 kept stacks and
10 ordinary ones, 8 ordinary stacks go. Which of the surplus stacks go is not defined.

## `[limits.mobs]`

One line per mob type: how many of it one chunk may hold. **No type is limited by default.** Types
that are not listed have no limit, `0` means no limit. Every name has to be an entity type the
server knows.

```toml
[limits.mobs]
"minecraft:cow" = 50
"minecraft:zombie" = 40
```

> [!WARNING]
> A limit removes every surplus mob of the type, including bred and dyed animals and what a mob farm
> collects, without drops or experience.

`config.toml` lists common types as comments. Each removal is logged with type, number and chunk:
`limits in minecraft:overworld: removed 10 minecraft:sheep in chunk 4 2`.

Protected mobs (see the README) count towards the limit but are never removed, so a chunk can hold
more than the limit. These cannot be limited and are reported if listed: `player`, `item`,
`armor_stand`, `item_frame`, `glow_item_frame`, `painting`, `leash_knot`, `item_display`,
`block_display`, `text_display`, `interaction`, `marker`, `mannequin`, `trident`,
`command_block_minecart`, `spawner_minecart`, `wither`, `ender_dragon`, `elder_guardian`, `warden`,
and `snow_golem` and `copper_golem`: players build them, and nothing saved tells whether one was
built.

## `[messages]`

| Key | Default | Meaning |
|---|---|---|
| `warning` | `""` | Your own warning in [MiniMessage](https://docs.advntr.dev/minimessage/format.html); `{seconds}` is the time left. Shown where `warning-display` says. |
| `result` | `""` | Your own message after a sweep; `{items}` is the number of items. |

Empty texts use the translations in `plugins/soulsweep/lang/`, in each player's language. Your own
texts are shown as written, without the prefix of `[style]`, and may hold placeholders of other plugins, which
[soulshale-placeholders](https://github.com/MobilGame06/soulshale-placeholders) and others fill in
per player:

```toml
[messages]
warning = "<gold>Items are swept in <red>{seconds}</red> seconds, %player_name%!"
```

## `[style]`

The look of the translated messages. Colours are names such as `"gray"` or `"#rrggbb"`; anything
else rejects the file.

| Key | Default | Meaning |
|---|---|---|
| `prefix` | `"Sweep"` | The name before chat lines, `""` for none. |
| `accent` | `"#5fd38d"` | The prefix and the commands in the help. |
| `text` | `"gray"` | Messages. |
| `value` | `"white"` | Numbers, times and world names. |
| `error` | `"#ff6b6b"` | Refusals and problems. |

The boss bar itself is green and turns red for the last 10 seconds.

## `[worlds.<name>]`

Settings of one world, by its name (`world`, `world_nether`, `world_the_end`, the folder of another
world) or its dimension (`minecraft:the_end`, quoted). A name that matches no loaded world is
reported in the log.

Two tables for the same world, for example by name and by dimension, are reported and combined.
Where they differ, the value that removes less wins: `false` over `true`, the longer interval, the
higher limit (`0` is the highest). `keep-items` and warnings add up.

| Key | Meaning |
|---|---|
| `sweep` | `false`: never sweep this world, also not by command. `true`: sweep it even if `[sweep] enabled` is `false`. |
| `limits` | The same for the limits. |
| `interval-seconds`, `warning-seconds` | Instead of the general ones. |
| `keep-items` | Kept in addition to the general list. |
| `items-per-chunk` | Instead of the general one. |
| `mobs` | Limits per type on top of the general ones, `0` removes one. |

```toml
[worlds."minecraft:the_end"]
sweep = false
limits = false

[worlds.world_nether]
interval-seconds = 900
warning-seconds = [30, 5]
keep-items = ["minecraft:blaze_rod"]
mobs = { "minecraft:zombified_piglin" = 80, "minecraft:enderman" = 0 }
```

## Functions for AI agents

SoulSweep offers functions as `soulsweep:tools` (version 1.2 of
[SoulKit's agreement](https://github.com/hthoene/SoulKit/blob/main/docs/tools.md)).
[SoulMCP](https://github.com/hthoene/SoulMCP) passes them to AI agents under names such as
`soulsweep_sweep`. SoulSweep does not need it: without a reader nothing happens.

| Function | Takes | Answers |
|---|---|---|
| `status` | `from`, `limit` | `worlds` (`world`, `next_sweep_seconds`, `sweep`, `limits`), `total`, `config`, `removed_items`, `removed_mobs`, `last_sweep_items` |
| `sweep` | `world` | `world`, `items`, `stacks` |
| `limits` | `world` | `world`, `mobs`, `items`, `stacks` |
| `reload` | nothing | `loaded`, and `problem` if the file is rejected |

- **Rights.** Give a SoulMCP key the functions it may use, for example
  `/soulmcp key allow helper soulsweep.status`; a `full` key has all of them.
- **Restricted.** No function is open: a WebAssembly plugin needs the server owner's approval to
  call one.
- In `status`, `sweep` says whether a sweep can remove anything in that world (also without a
  timer) and `limits` whether a limit is set there. `next_sweep_seconds` is empty without a timer.
  `total` is the number of worlds; an answer holds at most 100 of them.
- `sweep` and `limits` keep everything the commands keep. The players of the world hear how many
  items a sweep removed, unless `announce-result` is off. The numbers in the answer are what was
  removed.
- A call is refused and has removed nothing for an unknown world (`not-found`), a world the config
  leaves alone or without a limit (`off`), a world being worked on (`busy`), a rejected config
  (`failed`) and a world that is not ticking (`paused`), as on an empty server that is paused.
- An answer has to come within 30 seconds. If a very large sweep takes longer, it still finishes:
  look at `status` instead of calling again.
- `reload` with a rejected file is not a refusal: all removing has stopped then, as with the
  command.
- A call that asks for a preview, or with `_by.player`, `_by.area` or `_by.blocks`, is refused
  (`no-preview`, `not-heeded`): no function here can keep to them.
- **Log.** Every use of `sweep`, `limits` and `reload` gets a line in the server log with the
  calling plugin and the agent's name, and what was removed.
