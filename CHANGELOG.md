# Changelog

## 1.0.1

- Placeholder values in the scythe's name and lore are shown as written: a value can no longer add
  MiniMessage formatting. Values are cut after 256 characters.
- A crop whose chunk is unloaded before it is replanted stays empty without an error in the log. No
  seed is taken.
- README: replanting fires no block place event, a full inventory with SoulEco's Telekinesis leaves
  the spot empty, and the `.soul` file goes into `plugins/` without unpacking.

## 1.0.0

First release, a port of Scythe for Soulshale `0.1.0-beta.39` and newer.

- Right-click a ripe crop to harvest it; it is planted again right away. Breaking a ripe crop by
  hand replants it too, unless the player sneaks.
- Wheat, carrots, potatoes, beetroots, nether wart and cocoa; pumpkin and melon stems by choice.
- The replanted crop costs one seed, taken from what the harvest dropped or else from the
  inventory. Other plugins see and change all drops, and a server that stops loses no seed.
- A harvest click does not use the item in the hand.
- Warnings for unknown settings, colors and languages.
- Tool requirement, durability cost and an own scythe item (`/scythe-item`).
- Placeholders `%soulharvest_...%`, English and German texts.
