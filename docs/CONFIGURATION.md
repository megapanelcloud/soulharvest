# Configuration

`plugins/soulharvest/config.toml` is written at the first start. Run `/soulharvest reload` after a
change; a file that cannot be read keeps the settings in use, and the log names the line. The log
also warns about keys, colors, languages and ids that mean nothing.

| Key | Default | Meaning |
|---|---|---|
| `language` | `"en_us"` | Language of the console and of players whose language is not shipped (`en_us`, `de_de`) |
| `allowed-crops` | six crops | `wheat`, `carrots`, `potatoes`, `beetroots`, `nether_wart`, `cocoa`, `pumpkin_stem`, `melon_stem` |

## Harvest and replant

| Key | Default | Meaning |
|---|---|---|
| `right-click-harvest.enabled` | `true` | Harvest by right click |
| `right-click-harvest.require-tool` | `false` | Only with a tool in the main hand |
| `auto-replant.enabled` | `true` | Plant again after a harvest or a break |
| `auto-replant.require-seeds` | `true` | One seed per new crop, taken from the drops or else the inventory when it is planted. `false`: free. Never asked in creative mode |
| `auto-replant.require-tool` | `false` | Replant only with a tool in the main hand |
| `auto-replant.delay-ticks` | `1` | Ticks until the crop is planted (1 to 100) |

## Tools

| Key | Default | Meaning |
|---|---|---|
| `tools.enabled-tools` | all hoes | Item ids that count as tools |
| `tools.required-item-models` | `[]` | If set, a tool also needs one of these item models |
| `tools.durability.harvest-uses-durability` | `false` | A right-click harvest costs one durability (Unbreaking counts). A tool is then needed |
| `tools.durability.replant-uses-durability` | `false` | A replant costs one durability. A tool is then needed |
| `tools.durability.prevent-tool-break` | `true` | Stop before the tool breaks |
| `tools.durability.minimum-durability` | `10` | The durability that is left over |

## The scythe

| Key | Default | Meaning |
|---|---|---|
| `tools.custom-item.enabled` | `false` | Only the scythe counts as a tool, and `/scythe-item` works |
| `tools.custom-item.name`, `lore` | gold "Scythe" | MiniMessage and placeholders |
| `tools.custom-item.item` | `"minecraft:wooden_hoe"` | The item it is made of; take a hoe |
| `tools.custom-item.model` | `""` | An item model of a resource pack |
| `tools.custom-item.glint` | `true` | The enchantment glint |
| `tools.custom-item.max-durability` | `2031` | `0` keeps the item's own; at most `2147483647` |
| `tools.custom-item.command-cooldown-seconds` | `600` | Wait between two scythes of one player |

## Sounds, particles and colors

| Key | Default | Meaning |
|---|---|---|
| `sounds.enabled` | `true` | |
| `sounds.harvest`, `sounds.replant` | crop break and plant | Sound ids |
| `sounds.volume`, `sounds.pitch` | `1.0` | Volume 0 to 2, pitch 0.5 to 2 |
| `particles.harvest.*`, `particles.replant.*` | crop pieces, green sparks | `enabled`, `particle`, `count` (up to 200), `spread`. `minecraft:block` shows pieces of the crop |
| `colors.accent`, `text`, `value`, `good`, `bad` | | Color names or `#rrggbb` |
