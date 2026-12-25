//! SoulHarvest: right-click ripe crops to harvest them; they are planted again right away.
//!
//! A native Soulshale port of the Paper plugin `Scythe` by Simplexity Development (MIT); see
//! `NOTICE`.

use std::sync::Arc;

use soulshale_plugin::{Concurrent, ConcurrentPlugin, Ctx, Load, Result, data_dir};

use crate::config::Settings;
use crate::state::State;

pub mod commands;
pub mod config;
pub mod events;
pub mod feedback;
pub mod logic;
pub mod permissions;
pub mod placeholders;
pub mod replant;
pub mod state;
pub mod storage;
pub mod table;
pub mod texts;
pub mod tool;

/// The plugin.
#[derive(Debug)]
pub struct SoulHarvest(Arc<State>);

/// The settings of `config.toml`, or why they cannot be read.
pub fn read_settings() -> std::result::Result<Settings, String> {
    let file = data_dir().map_err(|e| e.to_string())?.join("config.toml");
    let text = std::fs::read_to_string(&file).map_err(|e| e.to_string())?;
    Settings::parse(&text)
}

impl ConcurrentPlugin for SoulHarvest {
    fn load(load: &mut Load<Self, Concurrent>) -> Result<Self> {
        if let Err(e) = load.config(config::DEFAULTS) {
            soulshale_plugin::error!("config.toml cannot be written: {e}");
        }
        let settings = read_settings().unwrap_or_else(|why| {
            soulshale_plugin::error!(
                "config.toml: {why}; the default settings are used until /soulharvest reload"
            );
            Settings::default()
        });
        texts::use_language(&settings);
        permissions::register(load)?;
        let state = Arc::new(State::new(settings));
        events::register(load)?;
        commands::register(load)?;
        placeholders::register(&state)?;
        Ok(SoulHarvest(state))
    }

    fn enable(&self, _ctx: &Ctx<'_>) -> Result<()> {
        // Block states and registries are known from here on.
        self.0.apply(self.0.settings().as_ref().clone())
    }
}

soulshale_plugin::export_plugin!(concurrent SoulHarvest);
