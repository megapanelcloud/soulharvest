//! The permission nodes.

use soulshale_plugin::{Concurrent, Load, PermissionDefault, Player, Result, Uuid};

use crate::SoulHarvest;

pub const USE: &str = "soulharvest.use";
pub const HARVEST: &str = "soulharvest.use.harvest";
pub const REPLANT: &str = "soulharvest.use.replant";
pub const TOGGLE: &str = "soulharvest.toggle";
pub const RELOAD: &str = "soulharvest.reload";
pub const ITEM: &str = "soulharvest.item";
pub const ITEM_OTHERS: &str = "soulharvest.item.others";
pub const NO_COOLDOWN: &str = "soulharvest.bypass.cooldown";

const ALL: [(&str, PermissionDefault); 8] = [
    (USE, PermissionDefault::True),
    (HARVEST, PermissionDefault::True),
    (REPLANT, PermissionDefault::True),
    (TOGGLE, PermissionDefault::True),
    (RELOAD, PermissionDefault::Op),
    (ITEM, PermissionDefault::Op),
    (ITEM_OTHERS, PermissionDefault::Op),
    (NO_COOLDOWN, PermissionDefault::Op),
];

pub fn register(load: &mut Load<SoulHarvest, Concurrent>) -> Result<()> {
    for (node, default) in ALL {
        load.permission(node, default)?;
    }
    Ok(())
}

/// Whether a player has a node; `false` when nobody can say.
pub fn has(player: Uuid, node: &str) -> bool {
    Player::new(player).has_permission(node).unwrap_or(false)
}

/// Whether a player may use one of the two functions.
pub fn may_use(player: Uuid, node: &str) -> bool {
    has(player, USE) && has(player, node)
}
