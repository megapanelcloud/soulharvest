//! The item in a player's main hand: whether it is a tool, how worn it is, and the plugin's own
//! scythe.

use soulshale_plugin::{
    Ctx, DataHolder, ItemMeta, ItemStack, Key, Result, Sound, Text, Uuid, WorldHandle, raw,
    services,
};

use crate::config::Settings;
use crate::logic::rules::{Held, is_tool, may_wear};
use crate::logic::text::resolve;

const MAIN_HAND: &str = "weapon.mainhand";
const MARK: &str = "soulharvest:scythe";

/// Why a player's hand does not do.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Unfit {
    NoTool,
    Worn,
}

impl Unfit {
    pub fn message(self) -> &'static str {
        match self {
            Unfit::NoTool => "tool.needed",
            Unfit::Worn => "tool.worn",
        }
    }
}

/// Checks the main hand. `needs_tool` asks for a tool, `wears` for one that may be worn down,
/// which asks for a tool as well.
pub fn check(
    ctx: &Ctx<'_>,
    settings: &Settings,
    player: Uuid,
    needs_tool: bool,
    wears: bool,
) -> Result<std::result::Result<(), Unfit>> {
    if !needs_tool && !wears {
        return Ok(Ok(()));
    }
    let stack = ctx.entity(player).slot(MAIN_HAND)?;
    let tools = &settings.tools;
    let held = held(&stack)?;
    let fits = is_tool(
        &held,
        tools.custom_item.enabled,
        &tools.enabled_tools,
        &tools.required_item_models,
    );
    if !fits {
        return Ok(Err(Unfit::NoTool));
    }
    if wears && !may_wear(&tools.durability, durability_left(&stack)) {
        return Ok(Err(Unfit::Worn));
    }
    Ok(Ok(()))
}

fn held(stack: &ItemStack) -> Result<Held> {
    if stack.is_empty() {
        return Ok(Held::default());
    }
    let model = stack.component("minecraft:item_model").unwrap_or_default();
    Ok(Held {
        item: stack.kind()?.name()?,
        model: model.trim_matches('"').to_owned(),
        scythe: stack.has_data(MARK)?,
    })
}

fn number(stack: &ItemStack, component: &str) -> Option<u32> {
    stack.component(component).ok()?.trim().parse().ok()
}

/// The durability a tool has left; `None` for an item that does not wear.
fn durability_left(stack: &ItemStack) -> Option<u32> {
    let max = number(stack, "minecraft:max_damage")?;
    let damage = number(stack, "minecraft:damage").unwrap_or(0);
    Some(max.saturating_sub(damage))
}

/// Wears the tool in the main hand by one use, as vanilla does: Unbreaking counts, and nothing
/// wears in creative.
pub fn wear(ctx: &Ctx<'_>, world: WorldHandle, player: Uuid, creative: bool) -> Result<()> {
    let entity = ctx.entity(player);
    let stack = entity.slot(MAIN_HAND)?;
    if creative || durability_left(&stack).is_none() {
        return Ok(());
    }
    let worn = ItemStack::from_handle(raw::items::damage_item(stack.handle(), 1, false)?);
    entity.set_slot(MAIN_HAND, &worn)?;
    if worn.is_empty() {
        let at = entity.location()?.pos;
        ctx.world(world)
            .world()
            .play_sound(&Sound::new("minecraft:entity.item.break"), at)?;
    }
    Ok(())
}

/// The scythe `/scythe-item` gives to a player.
pub fn scythe(settings: &Settings, player: Uuid) -> Result<ItemStack> {
    let custom = &settings.tools.custom_item;
    let text = |markup: &str| {
        // One placeholder at a time: a value must not be read as a part of the markup.
        Text::mini(&resolve(markup, |written| {
            services::resolve_placeholders(Some(player), written)
                .ok()
                .filter(|value| value != written)
        }))
    };
    let mut meta = ItemMeta::new()
        .name(text(&custom.name))
        .lore(custom.lore.iter().map(|line| text(line)));
    if custom.glint {
        meta = meta.glint(true);
    }
    if !custom.model.trim().is_empty() {
        meta = meta.model(custom.model.trim());
    }
    if custom.max_durability > 0 {
        meta = meta.max_damage(custom.max_durability);
    }
    let stack = ItemStack::new(Key::of(&custom.item)?, 1)?.with(&meta)?;
    stack.put_data(MARK, 1_i8)?;
    Ok(stack)
}
