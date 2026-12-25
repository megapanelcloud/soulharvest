//! The settings of `config.toml`.

use serde::Deserialize;

use crate::logic::crops::Crop;

/// The `config.toml` a new server gets.
pub const DEFAULTS: &str = include_str!("../config.toml");

/// The longest a replant may wait.
pub const MAX_DELAY: u64 = 100;

#[derive(Clone, Debug, Deserialize)]
#[serde(default, rename_all = "kebab-case")]
pub struct Harvest {
    pub enabled: bool,
    pub require_tool: bool,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(default, rename_all = "kebab-case")]
pub struct Replant {
    pub enabled: bool,
    pub require_seeds: bool,
    pub require_tool: bool,
    pub delay_ticks: u64,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(default, rename_all = "kebab-case")]
pub struct Durability {
    pub harvest_uses_durability: bool,
    pub replant_uses_durability: bool,
    pub prevent_tool_break: bool,
    pub minimum_durability: u32,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(default, rename_all = "kebab-case")]
pub struct CustomItem {
    pub enabled: bool,
    pub name: String,
    pub lore: Vec<String>,
    pub item: String,
    pub model: String,
    pub glint: bool,
    pub max_durability: u32,
    pub command_cooldown_seconds: u64,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(default, rename_all = "kebab-case")]
pub struct Tools {
    pub enabled_tools: Vec<String>,
    pub required_item_models: Vec<String>,
    pub durability: Durability,
    pub custom_item: CustomItem,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(default)]
pub struct Sounds {
    pub enabled: bool,
    pub harvest: String,
    pub replant: String,
    pub volume: f32,
    pub pitch: f32,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(default)]
pub struct Burst {
    pub enabled: bool,
    pub particle: String,
    pub count: i32,
    pub spread: f64,
}

#[derive(Clone, Debug, Default, Deserialize)]
#[serde(default)]
pub struct Particles {
    pub harvest: Burst,
    pub replant: Burst,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(default)]
pub struct Colors {
    pub accent: String,
    pub text: String,
    pub value: String,
    pub good: String,
    pub bad: String,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(default, rename_all = "kebab-case")]
pub struct Settings {
    pub config_version: u32,
    pub language: String,
    pub allowed_crops: Vec<String>,
    pub right_click_harvest: Harvest,
    pub auto_replant: Replant,
    pub tools: Tools,
    pub sounds: Sounds,
    pub particles: Particles,
    pub colors: Colors,
    /// What the file sets that no setting is called, as dotted paths.
    #[serde(skip)]
    pub unknown_keys: Vec<String>,
}

impl Default for Harvest {
    fn default() -> Self {
        Harvest {
            enabled: true,
            require_tool: false,
        }
    }
}

impl Default for Replant {
    fn default() -> Self {
        Replant {
            enabled: true,
            require_seeds: true,
            require_tool: false,
            delay_ticks: 1,
        }
    }
}

impl Default for Durability {
    fn default() -> Self {
        Durability {
            harvest_uses_durability: false,
            replant_uses_durability: false,
            prevent_tool_break: true,
            minimum_durability: 10,
        }
    }
}

impl Default for CustomItem {
    fn default() -> Self {
        CustomItem {
            enabled: false,
            name: "<!italic><gold>Scythe".to_owned(),
            lore: Vec::new(),
            item: "minecraft:wooden_hoe".to_owned(),
            model: String::new(),
            glint: true,
            max_durability: 2031,
            command_cooldown_seconds: 600,
        }
    }
}

impl Default for Tools {
    fn default() -> Self {
        let hoes = [
            "wooden",
            "stone",
            "copper",
            "iron",
            "golden",
            "diamond",
            "netherite",
        ];
        Tools {
            enabled_tools: hoes.map(|m| format!("minecraft:{m}_hoe")).to_vec(),
            required_item_models: Vec::new(),
            durability: Durability::default(),
            custom_item: CustomItem::default(),
        }
    }
}

impl Default for Sounds {
    fn default() -> Self {
        Sounds {
            enabled: true,
            harvest: "minecraft:block.crop.break".to_owned(),
            replant: "minecraft:item.crop.plant".to_owned(),
            volume: 1.0,
            pitch: 1.0,
        }
    }
}

impl Default for Burst {
    fn default() -> Self {
        Burst {
            enabled: false,
            particle: "minecraft:happy_villager".to_owned(),
            count: 4,
            spread: 0.25,
        }
    }
}

impl Default for Colors {
    fn default() -> Self {
        Colors {
            accent: "#8bd450".to_owned(),
            text: "gray".to_owned(),
            value: "white".to_owned(),
            good: "green".to_owned(),
            bad: "#ff6b6b".to_owned(),
        }
    }
}

impl Default for Settings {
    fn default() -> Self {
        Settings {
            config_version: 1,
            language: "en_us".to_owned(),
            allowed_crops: Crop::DEFAULT.iter().map(|c| c.name().to_owned()).collect(),
            right_click_harvest: Harvest::default(),
            auto_replant: Replant::default(),
            tools: Tools::default(),
            sounds: Sounds::default(),
            particles: Particles::default(),
            colors: Colors::default(),
            unknown_keys: Vec::new(),
        }
    }
}

impl Settings {
    /// Reads a `config.toml` and keeps its numbers in their ranges. The error names the place
    /// without quoting the file.
    pub fn parse(text: &str) -> Result<Settings, String> {
        let mut settings: Settings = toml::from_str(text).map_err(|e| {
            let line = e
                .span()
                .and_then(|s| text.get(..s.start))
                .map_or(1, |before| before.matches('\n').count() + 1);
            format!("line {line}: {}", e.message())
        })?;
        settings.limit();
        settings.unknown_keys = unknown_keys(text);
        Ok(settings)
    }

    fn limit(&mut self) {
        // The game counts durability in an i32.
        let durability = &mut self.tools.custom_item.max_durability;
        *durability = (*durability).min(i32::MAX.unsigned_abs());
        let delay = &mut self.auto_replant.delay_ticks;
        *delay = (*delay).clamp(1, MAX_DELAY);
        self.sounds.volume = finite(self.sounds.volume).clamp(0.0, 2.0);
        self.sounds.pitch = finite(self.sounds.pitch).clamp(0.5, 2.0);
        for burst in [&mut self.particles.harvest, &mut self.particles.replant] {
            burst.count = burst.count.clamp(0, 200);
            burst.spread = if burst.spread.is_finite() {
                burst.spread.clamp(0.0, 4.0)
            } else {
                0.0
            };
        }
    }

    /// The allowed crops, and the names that are none.
    pub fn crops(&self) -> (Vec<Crop>, Vec<&str>) {
        let mut crops = Vec::new();
        let mut unknown = Vec::new();
        for name in &self.allowed_crops {
            match Crop::parse(name) {
                Some(crop) if !crops.contains(&crop) => crops.push(crop),
                Some(_) => {}
                None => unknown.push(name.as_str()),
            }
        }
        (crops, unknown)
    }
}

/// The keys of `text` that the shipped config, which names every setting, does not have.
fn unknown_keys(text: &str) -> Vec<String> {
    let mut unknown = Vec::new();
    if let (Ok(given), Ok(known)) = (text.parse(), DEFAULTS.parse()) {
        compare(&given, &known, "", &mut unknown);
    }
    unknown
}

fn compare(given: &toml::Table, known: &toml::Table, path: &str, unknown: &mut Vec<String>) {
    for (key, value) in given {
        match (value, known.get(key)) {
            (_, None) => unknown.push(format!("{path}{key}")),
            (toml::Value::Table(given), Some(toml::Value::Table(known))) => {
                compare(given, known, &format!("{path}{key}."), unknown);
            }
            _ => {}
        }
    }
}

fn finite(value: f32) -> f32 {
    if value.is_finite() { value } else { 1.0 }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_shipped_config_is_the_default() {
        let shipped = Settings::parse(DEFAULTS).unwrap();
        let default = Settings::default();
        assert_eq!(shipped.config_version, default.config_version);
        assert_eq!(shipped.allowed_crops, default.allowed_crops);
        assert_eq!(shipped.tools.enabled_tools, default.tools.enabled_tools);
        assert!(shipped.auto_replant.require_seeds);
        assert!(shipped.particles.harvest.enabled);
        assert_eq!(shipped.crops().0, Crop::DEFAULT);
    }

    #[test]
    fn numbers_stay_in_their_ranges() {
        let text = "[auto-replant]\ndelay-ticks = 0\n[sounds]\nvolume = 9.0\npitch = nan\n\
                    [particles.harvest]\ncount = 100000\nspread = inf\n";
        let settings = Settings::parse(text).unwrap();
        assert_eq!(settings.auto_replant.delay_ticks, 1);
        assert!((settings.sounds.volume - 2.0).abs() < f32::EPSILON);
        assert!((settings.sounds.pitch - 1.0).abs() < f32::EPSILON);
        assert_eq!(settings.particles.harvest.count, 200);
        assert!(settings.particles.harvest.spread.abs() < f64::EPSILON);
    }

    #[test]
    fn unknown_keys_are_named_and_durability_is_bounded() {
        let text = "require-seed = false\n[auto-replant]\nrequire-seed = false\n\
                    [tools.custom-item]\nmax-durability = 4000000000\n";
        let settings = Settings::parse(text).unwrap();
        assert_eq!(
            settings.unknown_keys,
            ["auto-replant.require-seed", "require-seed"]
        );
        assert_eq!(settings.tools.custom_item.max_durability, 2_147_483_647);
        assert!(Settings::parse(DEFAULTS).unwrap().unknown_keys.is_empty());
    }

    #[test]
    fn unknown_crops_are_named_and_errors_give_the_line() {
        let settings = Settings::parse("allowed-crops = [\"WHEAT\", \"cactus\"]").unwrap();
        assert_eq!(settings.crops(), (vec![Crop::Wheat], vec!["cactus"]));
        let error = Settings::parse("language = \"en_us\"\n[tools\n").unwrap_err();
        assert!(error.starts_with("line 2:"), "{error}");
    }
}
