# SoulHarvest

**Right-click ripe crops to harvest them. They are planted again right away.**
A plugin for [Soulshale](https://github.com/hthoene/soulshale) servers, a native port of
[Scythe](https://github.com/ADHDMC/Scythe) by Simplexity Development.

![A farm and a scythe](docs/images/farm.png)

> [!TIP]
> **Need a Minecraft server?** Host your Soulshale server at [MegaPanel](https://megapanel.cloud/): free Soulshale package, plugins, console and backups in one panel.

## What it does

- **Right-click harvest.** A ripe crop drops as if you broke it, Fortune included, and a young one
  takes its place. No more holes in your field.
- **Replant on break.** Breaking a ripe crop by hand replants it as well. Sneak to harvest without
  replanting.
- **Fair seeds.** The new crop costs one seed, kept back from what the harvest drops.
- **Respects protection.** A harvest is a normal block break: protection plugins, spawn protection,
  adventure and spectator mode stop it as they stop any break.
- **Your own scythe.** Require a tool, let harvesting wear it down, or hand out a named, glinting
  scythe with `/scythe-item`.
- **English and German**, in each player's language.

![Replanted wheat in front of the ripe rest](docs/images/replanted.png)

![Harvested rows with fresh sprouts](docs/images/harvest.png)

Works with wheat, carrots, potatoes, beetroots, nether wart and cocoa; pumpkin and melon stems can
be added in the config.

## Installation

1. You need Soulshale `0.1.0-beta.39` or newer.
2. Unpack `soulharvest-<version>.soul` into `plugins/soulharvest/`, or install it with your panel.
   It holds the library for x86-64 Linux; other platforms build from source.
3. Restart the server. Change `plugins/soulharvest/config.toml` if you like and run
   `/soulharvest reload`.

## Commands

| Command | What it does | Permission | Default |
|---|---|---|---|
| `/soulharvest` | Help | `soulharvest.use` | everyone |
| `/soulharvest toggle` | Turns harvesting and replanting on or off for you | `soulharvest.toggle` | everyone |
| `/soulharvest reload` | Reads the config again | `soulharvest.reload` | operators |
| `/scythe-item` | Gives you a scythe (needs `tools.custom-item.enabled`) | `soulharvest.item` | operators |
| `/scythe-item <player>` | Gives someone else a scythe | `soulharvest.item.others` | operators |

`/scythe` is the same as `/soulharvest`, and `/soulharvest item` the same as `/scythe-item`.

| Permission | What it allows | Default |
|---|---|---|
| `soulharvest.use` | Using the plugin at all | everyone |
| `soulharvest.use.harvest` | Right-click harvest | everyone |
| `soulharvest.use.replant` | Replanting | everyone |
| `soulharvest.bypass.cooldown` | No wait between two scythes | operators |

![Help and messages in the chat](docs/images/chat.png)

## Configuration

The defaults work right away. The most used switches:

| Key | Default | Meaning |
|---|---|---|
| `right-click-harvest.require-tool` | `false` | Harvest only with a tool |
| `auto-replant.require-seeds` | `true` | The new crop costs one seed. **With `false` every replant is free**, so a harvest yields one seed more than by hand |
| `tools.durability.harvest-uses-durability` | `false` | Harvesting wears the tool |
| `tools.custom-item.enabled` | `false` | Only the plugin's scythe counts as a tool |

Every key: [docs/CONFIGURATION.md](docs/CONFIGURATION.md).

## Placeholders

For [soulshale-placeholders](https://github.com/MobilGame06/soulshale-placeholders) and every plugin
that asks the server.

| Placeholder | Value | Example |
|---|---|---|
| `%soulharvest_toggle%` | Whether the player's harvesting is on | `on` |
| `%soulharvest_cooldown%` | Seconds until the player may take another scythe | `0` |
| `%soulharvest_version%` | The plugin's version | `1.0.0` |

## Differences from Scythe

- Replanting costs a seed by default, and the seed comes out of the harvest before the inventory.
- `auto-replant.enabled` switches replanting; `right-click-harvest.enabled` switches the harvest. In
  Scythe the first one switched the right click off and left replanting on.
- `soulharvest.reload` is for operators only.
- One harvest per block at a time, and a right click places no block while it runs.
- In adventure mode the right click never harvests, not even with a `can_break` tool.
- Only the eight crops above can be listed; other ageable blocks did not work properly in Scythe.
- Sounds and particles take Minecraft ids such as `minecraft:block.crop.break`.
- Texts live in `lang/` in each player's language instead of `locale.yml`.
- No CoreProtect logging, no plugin API events and no metrics.

## Building

```sh
scripts/package.sh   # dist/soulharvest-<version>.soul and SHA256SUMS
cargo test
```

## Licence

MIT, like Scythe; see [LICENSE](LICENSE) and [NOTICE](NOTICE). The MegaPanel name and logo are not
covered by the MIT license.

---
Made by [MegaPanel](https://megapanel.cloud/) · Host your Soulshale server now at [megapanel.cloud](https://megapanel.cloud/)

Not an official Minecraft product. Not approved by or associated with Mojang or Microsoft.
