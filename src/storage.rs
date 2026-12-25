//! What is saved with a player: the switch of `/soulharvest toggle` and when the last scythe
//! was taken.

use soulshale_plugin::{Ctx, DataHolder, Result, Uuid};

const OFF: &str = "soulharvest:off";
const SCYTHE_AT: &str = "soulharvest:scythe-at";

/// The saved values of a player who is online.
#[derive(Clone, Copy, Debug, Default)]
pub struct Saved {
    pub off: bool,
    pub scythe_at: Option<i64>,
}

pub fn load(ctx: &Ctx<'_>, player: Uuid) -> Result<Saved> {
    let entity = ctx.entity(player);
    Ok(Saved {
        off: entity.get_data::<i8>(OFF)?.is_some_and(|v| v != 0),
        scythe_at: entity.get_data::<i64>(SCYTHE_AT)?,
    })
}

pub fn save_off(ctx: &Ctx<'_>, player: Uuid, off: bool) -> Result<()> {
    ctx.entity(player).put_data(OFF, i8::from(off))
}

pub fn save_scythe_at(ctx: &Ctx<'_>, player: Uuid, at: i64) -> Result<()> {
    ctx.entity(player).put_data(SCYTHE_AT, at)
}
