//! The crops that can be replanted: how they are ripe, what they grow on and what they cost.

/// A crop.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Crop {
    Wheat,
    Carrots,
    Potatoes,
    Beetroots,
    NetherWart,
    Cocoa,
    PumpkinStem,
    MelonStem,
}

/// What a crop stands on or hangs from.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Support {
    /// Farmland under it.
    Farmland,
    /// Soul sand under it.
    SoulSand,
    /// A jungle log or wood beside it, on the side it faces.
    JungleLog,
}

const ALL: [Crop; 8] = [
    Crop::Wheat,
    Crop::Carrots,
    Crop::Potatoes,
    Crop::Beetroots,
    Crop::NetherWart,
    Crop::Cocoa,
    Crop::PumpkinStem,
    Crop::MelonStem,
];

impl Crop {
    /// The crops allowed without a setting.
    pub const DEFAULT: [Crop; 6] = [
        Crop::Wheat,
        Crop::Carrots,
        Crop::Potatoes,
        Crop::Beetroots,
        Crop::NetherWart,
        Crop::Cocoa,
    ];

    /// The block's name without its namespace.
    pub fn name(self) -> &'static str {
        match self {
            Crop::Wheat => "wheat",
            Crop::Carrots => "carrots",
            Crop::Potatoes => "potatoes",
            Crop::Beetroots => "beetroots",
            Crop::NetherWart => "nether_wart",
            Crop::Cocoa => "cocoa",
            Crop::PumpkinStem => "pumpkin_stem",
            Crop::MelonStem => "melon_stem",
        }
    }

    /// The crop of a name such as `WHEAT` or `minecraft:wheat`.
    pub fn parse(name: &str) -> Option<Crop> {
        let name = name.trim().to_ascii_lowercase();
        let name = name.strip_prefix("minecraft:").unwrap_or(&name);
        ALL.into_iter().find(|c| c.name() == name)
    }

    /// The `age` of a ripe one.
    pub fn ripe_age(self) -> u32 {
        match self {
            Crop::Beetroots | Crop::NetherWart => 3,
            Crop::Cocoa => 2,
            _ => 7,
        }
    }

    /// The item that plants it.
    pub fn seed(self) -> &'static str {
        match self {
            Crop::Wheat => "minecraft:wheat_seeds",
            Crop::Carrots => "minecraft:carrot",
            Crop::Potatoes => "minecraft:potato",
            Crop::Beetroots => "minecraft:beetroot_seeds",
            Crop::NetherWart => "minecraft:nether_wart",
            Crop::Cocoa => "minecraft:cocoa_beans",
            Crop::PumpkinStem => "minecraft:pumpkin_seeds",
            Crop::MelonStem => "minecraft:melon_seeds",
        }
    }

    pub fn support(self) -> Support {
        match self {
            Crop::NetherWart => Support::SoulSand,
            Crop::Cocoa => Support::JungleLog,
            _ => Support::Farmland,
        }
    }

    /// The block states of the ripe crop, each with the state to plant again.
    pub fn states(self) -> Vec<(String, String, Option<Facing>)> {
        let (name, age) = (self.name(), self.ripe_age());
        if self != Crop::Cocoa {
            let ripe = format!("minecraft:{name}[age={age}]");
            return vec![(ripe, format!("minecraft:{name}[age=0]"), None)];
        }
        Facing::ALL
            .into_iter()
            .map(|facing| {
                let state = |age| format!("minecraft:cocoa[age={age},facing={}]", facing.name());
                (state(age), state(0), Some(facing))
            })
            .collect()
    }
}

/// The side a cocoa pod hangs on.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Facing {
    North,
    South,
    West,
    East,
}

impl Facing {
    pub const ALL: [Facing; 4] = [Facing::North, Facing::South, Facing::West, Facing::East];

    pub fn name(self) -> &'static str {
        match self {
            Facing::North => "north",
            Facing::South => "south",
            Facing::West => "west",
            Facing::East => "east",
        }
    }

    /// The step on x and z to the log the pod hangs from.
    pub fn step(self) -> (i32, i32) {
        match self {
            Facing::North => (0, -1),
            Facing::South => (0, 1),
            Facing::West => (-1, 0),
            Facing::East => (1, 0),
        }
    }
}

/// The offset from a crop to the block that holds it.
pub fn support_offset(support: Support, facing: Option<Facing>) -> (i32, i32, i32) {
    match (support, facing) {
        (Support::JungleLog, Some(facing)) => {
            let (x, z) = facing.step();
            (x, 0, z)
        }
        _ => (0, -1, 0),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn names_are_read_in_any_form() {
        assert_eq!(Crop::parse("WHEAT"), Some(Crop::Wheat));
        assert_eq!(Crop::parse("minecraft:nether_wart"), Some(Crop::NetherWart));
        assert_eq!(Crop::parse("sugar_cane"), None);
    }

    #[test]
    fn ripe_and_young_states() {
        let beet = Crop::Beetroots.states();
        assert_eq!(beet.len(), 1);
        assert_eq!(beet.first().unwrap().0, "minecraft:beetroots[age=3]");
        let cocoa = Crop::Cocoa.states();
        assert_eq!(cocoa.len(), 4);
        let (ripe, young, facing) = cocoa.first().unwrap();
        assert_eq!(ripe, "minecraft:cocoa[age=2,facing=north]");
        assert_eq!(young, "minecraft:cocoa[age=0,facing=north]");
        assert_eq!(*facing, Some(Facing::North));
    }

    #[test]
    fn supports() {
        assert_eq!(support_offset(Support::Farmland, None), (0, -1, 0));
        let east = Some(Facing::East);
        assert_eq!(support_offset(Support::JungleLog, east), (1, 0, 0));
        assert_eq!(Crop::NetherWart.support(), Support::SoulSand);
    }
}
