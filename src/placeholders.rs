//! The placeholders `%soulharvest_...%`, answered from data the plugin already holds.

use std::sync::Arc;

use soulshale_plugin::Result;
use soulshale_plugin::services::{self, ServicePriority};

use crate::logic::rules::remaining;
use crate::state::{State, now};
use crate::storage::Saved;

pub fn register(state: &Arc<State>) -> Result<()> {
    let state = Arc::clone(state);
    services::register_placeholders(
        "soulharvest",
        ServicePriority::Normal,
        move |player, name| {
            let saved = player.and_then(|p| state.cached(p));
            let cooldown = state.settings().tools.custom_item.command_cooldown_seconds;
            value(name, saved, cooldown, now())
        },
    )
}

/// A value; `None` for a placeholder that does not exist. Without a player, or for one who is
/// not online, the text of a player's value is empty.
fn value(name: &str, saved: Option<Saved>, cooldown: u64, now: i64) -> Option<String> {
    let text = |f: &dyn Fn(Saved) -> String| Some(saved.map(f).unwrap_or_default());
    match name {
        "version" => Some(env!("CARGO_PKG_VERSION").to_owned()),
        "toggle" => text(&|s| if s.off { "off" } else { "on" }.to_owned()),
        "cooldown" => text(&|s| {
            remaining(s.scythe_at, now, cooldown)
                .div_ceil(1000)
                .to_string()
        }),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn values_of_a_player() {
        let saved = Saved {
            off: true,
            scythe_at: Some(0),
        };
        let of = |name| value(name, Some(saved), 10, 2_500);
        assert_eq!(of("toggle").as_deref(), Some("off"));
        assert_eq!(of("cooldown").as_deref(), Some("8"));
        assert_eq!(of("nothing"), None);
        assert_eq!(value("toggle", None, 10, 0).as_deref(), Some(""));
        assert_eq!(value("nothing", None, 10, 0), None);
    }
}
