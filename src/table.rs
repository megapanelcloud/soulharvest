//! The block states and items of the allowed crops, resolved once, so that handlers of block
//! events only compare numbers.

use std::collections::{HashMap, HashSet};

use soulshale_plugin::{BlockPos, BlockState, Key, Result, registry_entries};

use crate::config::Settings;
use crate::logic::crops::{Crop, Facing, Support, support_offset};
use crate::logic::rules::same_id;
use crate::texts;

/// The crop to plant where a ripe one was broken.
#[derive(Clone, Copy, Debug)]
pub struct Young {
    pub crop: Crop,
    pub ripe: BlockState,
    pub state: BlockState,
    pub facing: Option<Facing>,
}

impl Young {
    /// The block that has to hold the crop, and what it has to be.
    pub fn support(&self, at: BlockPos) -> (BlockPos, Support) {
        let support = self.crop.support();
        let (x, y, z) = support_offset(support, self.facing);
        let pos = BlockPos {
            x: at.x + x,
            y: at.y + y,
            z: at.z + z,
        };
        (pos, support)
    }
}

#[derive(Debug, Default)]
pub struct Table {
    ripe: HashMap<BlockState, Young>,
    seeds: HashMap<Crop, Key>,
    farmland: HashSet<BlockState>,
    soul_sand: HashSet<BlockState>,
    jungle: HashSet<BlockState>,
    air: Option<BlockState>,
}

impl Table {
    pub fn build(settings: &Settings) -> Result<Table> {
        let (crops, unknown) = settings.crops();
        for name in unknown {
            soulshale_plugin::warn!("allowed-crops: {name} is no crop SoulHarvest knows");
        }
        let mut table = Table {
            air: Some(BlockState::parse("minecraft:air")?),
            ..Table::default()
        };
        for crop in crops {
            table.seeds.insert(crop, Key::of(crop.seed())?);
            for (ripe, young, facing) in crop.states() {
                let ripe = BlockState::parse(&ripe)?;
                let state = BlockState::parse(&young)?;
                let young = Young {
                    crop,
                    ripe,
                    state,
                    facing,
                };
                table.ripe.insert(ripe, young);
            }
        }
        table.add_supports()?;
        check_names(settings);
        Ok(table)
    }

    fn add_supports(&mut self) -> Result<()> {
        for moisture in 0..8 {
            let text = format!("minecraft:farmland[moisture={moisture}]");
            self.farmland.insert(BlockState::parse(&text)?);
        }
        self.soul_sand
            .insert(BlockState::parse("minecraft:soul_sand")?);
        for wood in ["jungle_log", "jungle_wood"] {
            for axis in ["x", "y", "z"] {
                for name in [wood.to_owned(), format!("stripped_{wood}")] {
                    let text = format!("minecraft:{name}[axis={axis}]");
                    self.jungle.insert(BlockState::parse(&text)?);
                }
            }
        }
        Ok(())
    }

    /// The crop to plant again when this state is a ripe, allowed crop.
    pub fn ripe(&self, state: BlockState) -> Option<Young> {
        self.ripe.get(&state).copied()
    }

    pub fn seed(&self, crop: Crop) -> Option<Key> {
        self.seeds.get(&crop).copied()
    }

    pub fn holds(&self, support: Support, state: BlockState) -> bool {
        match support {
            Support::Farmland => &self.farmland,
            Support::SoulSand => &self.soul_sand,
            Support::JungleLog => &self.jungle,
        }
        .contains(&state)
    }

    pub fn is_air(&self, state: BlockState) -> bool {
        self.air == Some(state)
    }
}

/// Says which ids of the settings the server does not know.
fn check_names(settings: &Settings) {
    for key in &settings.unknown_keys {
        soulshale_plugin::warn!("config.toml: {key} is no setting of SoulHarvest");
    }
    texts::check(settings);
    let sounds = [&settings.sounds.harvest, &settings.sounds.replant];
    for name in sounds {
        check("minecraft:sound_event", name, "sounds");
    }
    for burst in [&settings.particles.harvest, &settings.particles.replant] {
        let id = burst.particle.split('{').next().unwrap_or_default();
        check("minecraft:particle_type", id, "particles");
    }
    for tool in &settings.tools.enabled_tools {
        check("minecraft:item", tool, "tools.enabled-tools");
    }
    let custom = &settings.tools.custom_item;
    if custom.enabled {
        check("minecraft:item", &custom.item, "tools.custom-item.item");
    }
}

/// Warns about an id a registry lists no entry for; a registry the server does not show says
/// nothing.
fn check(registry: &str, name: &str, setting: &str) {
    let Ok(entries) = registry_entries(registry) else {
        return;
    };
    if !entries.iter().any(|entry| same_id(entry, name)) {
        soulshale_plugin::warn!("{setting}: the server knows no {name}");
    }
}
