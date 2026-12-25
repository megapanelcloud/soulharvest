//! Tools, durability and cooldowns.

use crate::config::Durability;

/// What is known about the item in a player's main hand.
#[derive(Clone, Debug, Default)]
pub struct Held {
    /// Its item id; empty for an empty hand.
    pub item: String,
    /// Its item model.
    pub model: String,
    /// Whether it carries the mark of the plugin's scythe.
    pub scythe: bool,
}

/// Whether the held item counts as a tool.
pub fn is_tool(held: &Held, custom: bool, tools: &[String], models: &[String]) -> bool {
    if held.item.is_empty() {
        return false;
    }
    if custom {
        return held.scythe;
    }
    tools.iter().any(|t| same_id(t, &held.item))
        && (models.is_empty() || models.iter().any(|m| same_id(m, &held.model)))
}

/// Ids compare with `minecraft:` where no namespace is written.
pub fn same_id(a: &str, b: &str) -> bool {
    fn parts(id: &str) -> (&str, &str) {
        id.split_once(':').unwrap_or(("minecraft", id))
    }
    let (a, b) = (a.trim().to_ascii_lowercase(), b.trim().to_ascii_lowercase());
    parts(&a) == parts(&b)
}

/// Whether a tool may be worn down once more. `left` is its remaining durability, `None` for an
/// item that does not wear.
pub fn may_wear(rules: &Durability, left: Option<u32>) -> bool {
    if !rules.prevent_tool_break {
        return true;
    }
    left.is_some_and(|left| left > rules.minimum_durability)
}

/// The milliseconds a cooldown still runs, 0 when it is over.
pub fn remaining(last: Option<i64>, now: i64, cooldown_seconds: u64) -> u64 {
    let Some(last) = last else { return 0 };
    let cooldown = i64::try_from(cooldown_seconds)
        .unwrap_or(i64::MAX)
        .saturating_mul(1000);
    // A clock set back counts as no time passed.
    let passed = now.saturating_sub(last).max(0);
    u64::try_from(cooldown.saturating_sub(passed)).unwrap_or(0)
}

/// A waiting time such as `1 h 5 min 3 s`, rounded up to whole seconds.
pub fn duration(millis: u64) -> String {
    let seconds = millis.div_ceil(1000);
    let parts = [
        (seconds / 3600, "h"),
        (seconds / 60 % 60, "min"),
        (seconds % 60, "s"),
    ];
    let text: Vec<String> = parts
        .into_iter()
        .filter(|(n, _)| *n > 0)
        .map(|(n, unit)| format!("{n} {unit}"))
        .collect();
    if text.is_empty() {
        "0 s".to_owned()
    } else {
        text.join(" ")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn hoe() -> Held {
        Held {
            item: "minecraft:iron_hoe".to_owned(),
            model: "minecraft:iron_hoe".to_owned(),
            scythe: false,
        }
    }

    #[test]
    fn tools_by_item_and_model() {
        let tools = vec!["iron_hoe".to_owned()];
        assert!(is_tool(&hoe(), false, &tools, &[]));
        assert!(!is_tool(&Held::default(), false, &tools, &[]));
        assert!(!is_tool(&hoe(), false, &[], &[]));
        assert!(!is_tool(&hoe(), false, &tools, &["pack:scythe".to_owned()]));
        assert!(is_tool(&hoe(), false, &tools, &["iron_hoe".to_owned()]));
    }

    #[test]
    fn only_the_marked_item_counts_with_a_custom_scythe() {
        let tools = vec!["minecraft:iron_hoe".to_owned()];
        assert!(!is_tool(&hoe(), true, &tools, &[]));
        let marked = Held {
            scythe: true,
            ..hoe()
        };
        assert!(is_tool(&marked, true, &[], &[]));
    }

    #[test]
    fn a_nearly_broken_tool_is_spared() {
        let mut rules = Durability::default();
        assert!(may_wear(&rules, Some(11)));
        assert!(!may_wear(&rules, Some(10)));
        assert!(!may_wear(&rules, None));
        rules.prevent_tool_break = false;
        assert!(may_wear(&rules, Some(1)));
    }

    #[test]
    fn cooldowns() {
        assert_eq!(remaining(None, 5_000, 600), 0);
        assert_eq!(remaining(Some(1_000), 2_000, 10), 9_000);
        assert_eq!(remaining(Some(1_000), 20_000, 10), 0);
        assert_eq!(remaining(Some(9_000), 1_000, 10), 10_000);
        assert_eq!(remaining(Some(0), 1, 0), 0);
        assert_eq!(duration(0), "0 s");
        assert_eq!(duration(900), "1 s");
        assert_eq!(duration(3_903_000), "1 h 5 min 3 s");
        assert_eq!(duration(600_000), "10 min");
    }
}
