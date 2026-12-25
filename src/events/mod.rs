//! The connection to what happens in the game.

mod breaking;
mod drops;
mod interact;

use soulshale_plugin::{Concurrent, Load, Priority, Result, event};

use crate::SoulHarvest;

pub fn register(load: &mut Load<SoulHarvest, Concurrent>) -> Result<()> {
    // Early, so that other plugins see the item's use as refused.
    load.on::<event::PlayerInteract>()
        .priority(Priority::LOWEST)
        .handle(|p, _, e| {
            interact::swallow_use(&p.0, e);
            Ok(())
        })?;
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
    // Only reads: what is left of the drops is what a seed may come from.
    load.on::<event::BlockDrop>()
        .priority(Priority::MONITOR)
        .ignore_cancelled()
        .handle(|p, _, e| {
            drops::remember(&p.0, e);
            Ok(())
        })?;
    load.on::<event::EntityMerge>()
        .priority(Priority::MONITOR)
        .ignore_cancelled()
        .handle(|p, _, e| {
            drops::follow(&p.0, e);
            Ok(())
        })?;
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
