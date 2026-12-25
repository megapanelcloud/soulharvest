//! The sounds and particles of a harvest and a replant.

use soulshale_plugin::{BlockPos, Ctx, Particles, Result, Sound, Vec3, WorldHandle};

use crate::config::{Burst, Settings};
use crate::logic::particle;
use crate::table::Young;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Moment {
    Harvest,
    Replant,
}

pub fn play(
    ctx: &Ctx<'_>,
    settings: &Settings,
    world: WorldHandle,
    pos: BlockPos,
    young: Young,
    moment: Moment,
) {
    let (sound, burst, shown) = match moment {
        Moment::Harvest => (
            &settings.sounds.harvest,
            &settings.particles.harvest,
            young.ripe,
        ),
        Moment::Replant => (
            &settings.sounds.replant,
            &settings.particles.replant,
            young.state,
        ),
    };
    let at = center(pos);
    let world = ctx.world(world).world();
    if settings.sounds.enabled {
        let sound = Sound::new(sound)
            .volume(settings.sounds.volume)
            .pitch(settings.sounds.pitch);
        if let Err(e) = world.play_sound(&sound, at) {
            soulshale_plugin::debug!("a sound cannot be played: {e}");
        }
    }
    if burst.enabled
        && let Err(e) = shown
            .text()
            .and_then(|block| show(&world, burst, &block, at))
    {
        soulshale_plugin::debug!("particles cannot be shown: {e}");
    }
}

fn show(world: &soulshale_plugin::World, burst: &Burst, block: &str, at: Vec3) -> Result<()> {
    if burst.count == 0 {
        return Ok(());
    }
    let name = particle::with_block(&burst.particle, block);
    let spread = Vec3 {
        x: burst.spread,
        y: burst.spread,
        z: burst.spread,
    };
    let particles = Particles::new(&name).count(burst.count).spread(spread);
    world.show_particles(&particles, at)
}

pub fn center(pos: BlockPos) -> Vec3 {
    Vec3 {
        x: f64::from(pos.x) + 0.5,
        y: f64::from(pos.y) + 0.5,
        z: f64::from(pos.z) + 0.5,
    }
}
