# Agent guide for SoulHarvest

SoulHarvest is a plugin for [Soulshale](https://github.com/hthoene/soulshale), a Minecraft Java
server, ported from [Scythe](https://github.com/ADHDMC/Scythe). Before you change anything, read the
guide [Building plugins with an AI agent](https://github.com/hthoene/soulshale/blob/dev/docs/plugins-agents.md).
It explains owners and threads, where to look up events and functions, and the rules below with
examples.

## This plugin

- Kind: native (Rust, edition 2024, toolchain in `rust-toolchain.toml`)
- Oldest Soulshale release supported: `v0.1.0-beta.39+mc26.4.1` (the SDK is pinned to it in
  `Cargo.toml`)
- Build: `cargo build --release`; package: `scripts/package.sh`
- Test: `cargo test` for the logic; on a local server with
  [soulshale-bots](https://github.com/hthoene/soulshale-bots)

## Code rules

- Everything in the repository is in English; only `lang/` holds translations, English always among
  them.
- At most 400 lines per file and 80 per function (tests do not count).
- Before every handover: `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`,
  `cargo test`.
- No `unwrap`, `expect` or `panic` outside tests; return errors and log them readably.
- Never block the server: files, databases and the network go to the background.
- No credentials in code, no dead code, no copied blocks.
- Dependencies only when really needed, with a fitting licence and a fixed version; `Cargo.lock` is
  committed. After a change of dependencies or toolchain run `scripts/third-party-licenses.py`.
- Unit tests for all logic, and a run on a test server with two worlds and players.

## Layout

| Place | Job |
|---|---|
| `src/lib.rs` | Start and registration |
| `src/config.rs` | Typed settings with defaults and `config-version` |
| `src/logic/` | Rules without server calls, fully testable; it uses nothing else of the plugin but the settings types |
| `src/events/`, `src/commands/` | The connection to the game, one job per file |
| `src/replant.rs` | Planting a crop again with a seed from its drops or the inventory |
| `src/table.rs` | Block states of the crops, resolved once |
| `src/tool.rs` | The held item and the plugin's scythe |
| `src/storage.rs` | What is saved with a player |
| `src/placeholders.rs` | The placeholders |

A new feature gets a file of its own. A new message goes into `lang/en_us.json` and
`lang/de_de.json`; tests compare them with each other and with the keys the code names.

## Rules

- **Look it up, don't guess.** Check every API in the SDK source or `cargo doc --open`; do not
  assume a Paper API exists.
- **No main thread.** Callbacks run on the owner of their subject with a context valid only during
  the call. Never block in a callback.
- **A player breaks blocks from a task**, never from within an event (the server answers
  `WrongOwner`), and a player in another world is reached through a task on its entity.
- **Release your own locks before calling into the server.**
- **No panics on input.** Return `Result`; check lengths and ranges.
- **No dupes.** Take first, check that it worked, then give. One harvest per block at a time; every
  replant plan is taken exactly once.
- **Leave the drops alone.** Never `set_drops`: a later handler sees the original drops and would
  undo what another plugin did. The seed is taken when the crop is planted.
- **Protection first.** A harvest is a normal block break by the player; never set or remove the
  ripe crop directly.
- **Hot paths stay cheap.** Block events only compare state numbers from `table.rs`.
- **Texts in the player's language.** Ship `lang/<locale>.json` and send
  `Component::translatable("soulharvest.key")`. The console gets `texts::local`.
- **Least rights.** Permission nodes with safe defaults.
- **Keep the docs true.** README and `docs/CONFIGURATION.md`: commands, permissions, config keys,
  supported Soulshale versions.
- **Compatibility.** SemVer for the plugin, a changelog entry per release; keep the SDK pinned to
  the oldest supported Soulshale release.

## Before a release

Run the checklist in
[Before publishing](https://github.com/hthoene/soulshale/blob/dev/docs/plugins-agents.md#10-before-publishing).
To list the plugin on [soulshale.org/plugins](https://soulshale.org/plugins): public GitHub
repository, topic `soulshale-plugin`, a short description.
