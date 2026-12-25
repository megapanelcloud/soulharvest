//! Particle names that need a block.

/// Particles that show a block and need to be told which.
const OF_BLOCKS: [&str; 4] = ["block", "block_crumble", "dust_pillar", "falling_dust"];

/// A particle as `/particle` takes it: a block particle without options gets the block of the
/// state text `minecraft:wheat[age=7]`.
pub fn with_block(particle: &str, state: &str) -> String {
    let short = particle.strip_prefix("minecraft:").unwrap_or(particle);
    if !OF_BLOCKS.contains(&short) {
        return particle.to_owned();
    }
    let (name, properties) = match state.split_once('[') {
        Some((name, rest)) => (name, rest.trim_end_matches(']')),
        None => (state, ""),
    };
    let properties: Vec<String> = properties
        .split(',')
        .filter_map(|p| p.split_once('='))
        .map(|(key, value)| format!("{key}:\"{value}\""))
        .collect();
    format!(
        "{particle}{{block_state:{{Name:\"{name}\",Properties:{{{}}}}}}}",
        properties.join(",")
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_block_particle_gets_the_crop() {
        assert_eq!(
            with_block("minecraft:block", "minecraft:cocoa[age=2,facing=east]"),
            "minecraft:block{block_state:{Name:\"minecraft:cocoa\",\
             Properties:{age:\"2\",facing:\"east\"}}}"
        );
        assert_eq!(
            with_block("block", "minecraft:wheat"),
            "block{block_state:{Name:\"minecraft:wheat\",Properties:{}}}"
        );
    }

    #[test]
    fn other_particles_stay() {
        let own = "minecraft:block{block_state:\"minecraft:hay_block\"}";
        assert_eq!(with_block(own, "minecraft:wheat"), own);
        assert_eq!(
            with_block("minecraft:happy_villager", "minecraft:wheat"),
            "minecraft:happy_villager"
        );
    }
}
