//! The connection to what happens in the game.

mod breaking;
mod drops;
mod interact;

use soulshale_plugin::{Concurrent, Load, Priority, Result, event};

use crate::SoulHarvest;

pub fn register(load: &mut Load<SoulHarvest, Concurrent>) -> Result<()> {
    // Protection plugins decide first: what they cancelled is left alone.
    load.on::<event::PlayerInteract>()
        .priority(Priority::HIGHEST)
        .ignore_cancelled()
        .handle(|p, ctx, e| interact::on_interact(&p.0, ctx, e))?;
    load.on::<event::BlockBreak>()
        .priority(Priority::HIGH)
        .ignore_cancelled()
        .handle(|p, ctx, e| breaking::guard(&p.0, ctx, e))?;
    // Only a break nobody cancelled is replanted.
    load.on::<event::BlockBreak>()
        .priority(Priority::MONITOR)
        .ignore_cancelled()
        .handle(|p, ctx, e| breaking::broken(&p.0, ctx, e))?;
    // After plugins that change the drops, so the seed comes out of what really drops.
    load.on::<event::BlockDrop>()
        .priority(Priority::HIGHEST)
        .ignore_cancelled()
        .handle(|p, ctx, e| drops::keep_seed(&p.0, ctx, e))?;
    load.on::<event::PlayerJoin>().handle(|p, ctx, e| {
        p.0.saved(ctx, e.player())?;
        Ok(())
    })?;
    load.on::<event::PlayerLeave>()
        .priority(Priority::MONITOR)
        .handle(|p, _, e| {
            p.0.forget(e.player());
            Ok(())
        })?;
    Ok(())
}
