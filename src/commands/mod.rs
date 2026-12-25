//! `/soulharvest` (also `/scythe`) and `/scythe-item`.

mod item;

use std::sync::Arc;

use soulshale_plugin::{
    ArgType, ClickEvent, Command, Component, Concurrent, Ctx, HoverEvent, Invocation, Load, Owner,
    Result, Sender, Text, scheduler,
};

use crate::SoulHarvest;
use crate::config::Settings;
use crate::permissions as node;
use crate::state::State;
use crate::texts::{self, Tone, line, sentence};

type Tree = Command<SoulHarvest, Concurrent>;

pub fn register(load: &mut Load<SoulHarvest, Concurrent>) -> Result<()> {
    for name in ["soulharvest", "scythe"] {
        load.command(root(name))?;
    }
    load.command(item_command("scythe-item"))
}

fn root(name: &str) -> Tree {
    Command::literal(name)
        .requires(node::USE)
        .executes(|p: &SoulHarvest, _, inv| done(help(&p.0, inv)))
        .then(Command::literal("help").executes(|p: &SoulHarvest, _, inv| done(help(&p.0, inv))))
        .then(
            Command::literal("toggle")
                .requires(node::TOGGLE)
                .executes(|p: &SoulHarvest, ctx, inv| done(toggle(&p.0, ctx, inv))),
        )
        .then(
            Command::literal("reload")
                .requires(node::RELOAD)
                .executes(|p: &SoulHarvest, _, inv| done(reload(&p.0, inv.sender()))),
        )
        .then(item_command("item"))
}

fn item_command(name: &str) -> Tree {
    Command::literal(name)
        .requires(node::ITEM)
        .executes(|p: &SoulHarvest, ctx, inv| done(item::own(&p.0, ctx, inv)))
        .then(
            Command::argument("player", ArgType::Player)
                .requires(node::ITEM_OTHERS)
                .executes(|p: &SoulHarvest, ctx, inv| done(item::other(&p.0, ctx, inv))),
        )
}

/// A command's result for the server.
fn done(result: Result<()>) -> Result<i32> {
    result.map(|()| 1)
}

/// Answers a player in their language and the console in the config's.
fn reply(
    state: &State,
    inv: &Invocation<'_>,
    tone: Tone,
    key: &str,
    args: &[String],
) -> Result<()> {
    let settings = state.settings();
    if !matches!(inv.sender(), Sender::Player(_)) {
        let text = texts::local(&settings, key, args);
        return inv.reply(&Text::plain(text));
    }
    let args = args.iter().map(|a| texts::value(&settings, a));
    let body = sentence(&settings, tone, key, args);
    inv.reply(&Text::from(line(&settings, body)))
}

/// A line of help that puts its command into the chat box.
fn entry(state: &State, command: &str, key: &str) -> Text {
    let settings = state.settings();
    let text = Component::text(command)
        .color(texts::color(&settings, Tone::Value))
        .append(Component::text("  "))
        .append(sentence(&settings, Tone::Plain, key, []))
        .click(ClickEvent::SuggestCommand(command.to_owned()))
        .hover(HoverEvent::text(sentence(
            &settings,
            Tone::Plain,
            "help.click",
            [],
        )));
    Text::from(text)
}

fn help(state: &State, inv: &Invocation<'_>) -> Result<()> {
    reply(state, inv, Tone::Plain, "help.title", &[])?;
    if let Sender::Player(player) = inv.sender() {
        if node::has(player, node::TOGGLE) {
            inv.reply(&entry(state, "/soulharvest toggle", "help.toggle"))?;
        }
        if node::has(player, node::ITEM) && state.settings().tools.custom_item.enabled {
            inv.reply(&entry(state, "/scythe-item", "help.item"))?;
        }
        if node::has(player, node::RELOAD) {
            inv.reply(&entry(state, "/soulharvest reload", "help.reload"))?;
        }
    } else {
        reply(state, inv, Tone::Plain, "help.reload", &[])?;
    }
    Ok(())
}

fn toggle(state: &State, ctx: &Ctx<'_>, inv: &Invocation<'_>) -> Result<()> {
    let Sender::Player(player) = inv.sender() else {
        return reply(state, inv, Tone::Bad, "error.players_only", &[]);
    };
    let off = !state.saved(ctx, player)?.off;
    state.set_off(ctx, player, off)?;
    let (tone, key) = if off {
        (Tone::Bad, "toggle.off")
    } else {
        (Tone::Good, "toggle.on")
    };
    reply(state, inv, tone, key, &[])
}

/// Reads the file in the background, then takes the settings and answers.
fn reload(state: &Arc<State>, sender: Sender) -> Result<()> {
    let state = Arc::clone(state);
    scheduler::run_async(move || {
        let read = crate::read_settings();
        let applied = scheduler::run_on(Owner::Global, 0, move |_| {
            apply(&state, read, sender);
            Ok(())
        });
        if let Err(e) = applied {
            soulshale_plugin::error!("the settings cannot be taken: {e}");
        }
    })?;
    Ok(())
}

fn apply(state: &State, read: std::result::Result<Settings, String>, sender: Sender) {
    let applied = read.and_then(|settings| {
        texts::use_language(&settings);
        state.apply(settings).map_err(|e| e.to_string())
    });
    let (tone, key) = match applied {
        Ok(()) => (Tone::Good, "reload.done"),
        Err(why) => {
            soulshale_plugin::error!("config.toml: {why}; the old settings stay");
            (Tone::Bad, "reload.failed")
        }
    };
    let settings = state.settings();
    match sender {
        Sender::Player(player) => texts::tell(&settings, player, tone, key, []),
        _ => soulshale_plugin::info!("{}", texts::local(&settings, key, &[])),
    }
}
