//! What the handlers share. No lock is held across a call into the server.

use std::collections::HashMap;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError, RwLock};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use soulshale_plugin::{BlockPos, Ctx, Result, Uuid, WorldHandle};

use crate::config::Settings;
use crate::logic::pending::{Clicks, Plans, Spot};
use crate::storage::{self, Saved};
use crate::table::{Table, Young};

/// How long a player is not told the same thing again.
const HINT_PAUSE_SECONDS: u64 = 5;

/// How long after a harvest click the use of the item that comes with it is expected.
const CLICK_USE: Duration = Duration::from_millis(250);

/// A player who is online.
#[derive(Clone, Copy, Debug, Default)]
struct Profile {
    /// `None` until read from the player.
    saved: Option<Saved>,
    hinted: Option<Instant>,
    /// When a click of the player was last taken for a harvest.
    clicked: Option<Instant>,
}

#[derive(Debug, Default)]
pub struct State {
    settings: RwLock<Arc<Settings>>,
    table: RwLock<Arc<Table>>,
    players: Mutex<HashMap<u128, Profile>>,
    pub clicks: Mutex<Clicks>,
    pub plans: Mutex<Plans<Young>>,
}

pub fn lock<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(PoisonError::into_inner)
}

/// Milliseconds since 1970.
pub fn now() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |d| i64::try_from(d.as_millis()).unwrap_or(i64::MAX))
}

pub fn spot(world: WorldHandle, pos: BlockPos) -> Spot {
    Spot {
        world: (u64::from(world.index) << 32) | u64::from(world.generation),
        x: pos.x,
        y: pos.y,
        z: pos.z,
    }
}

impl State {
    pub fn new(settings: Settings) -> State {
        State {
            settings: RwLock::new(Arc::new(settings)),
            ..State::default()
        }
    }

    pub fn settings(&self) -> Arc<Settings> {
        Arc::clone(&self.settings.read().unwrap_or_else(PoisonError::into_inner))
    }

    pub fn table(&self) -> Arc<Table> {
        Arc::clone(&self.table.read().unwrap_or_else(PoisonError::into_inner))
    }

    /// Takes new settings and resolves their blocks; names that mean nothing are logged.
    pub fn apply(&self, settings: Settings) -> Result<()> {
        let table = Table::build(&settings)?;
        *self.table.write().unwrap_or_else(PoisonError::into_inner) = Arc::new(table);
        *self
            .settings
            .write()
            .unwrap_or_else(PoisonError::into_inner) = Arc::new(settings);
        Ok(())
    }

    /// The saved values of an online player, read once.
    pub fn saved(&self, ctx: &Ctx<'_>, player: Uuid) -> Result<Saved> {
        let id = player.to_u128();
        if let Some(saved) = self.cached(player) {
            return Ok(saved);
        }
        let saved = storage::load(ctx, player)?;
        lock(&self.players).entry(id).or_default().saved = Some(saved);
        Ok(saved)
    }

    /// The values already read, for callers that must not ask the server.
    pub fn cached(&self, player: Uuid) -> Option<Saved> {
        lock(&self.players)
            .get(&player.to_u128())
            .and_then(|p| p.saved)
    }

    pub fn set_off(&self, ctx: &Ctx<'_>, player: Uuid, off: bool) -> Result<()> {
        let saved = self.saved(ctx, player)?;
        storage::save_off(ctx, player, off)?;
        self.remember(player, Saved { off, ..saved });
        Ok(())
    }

    pub fn set_scythe_at(&self, ctx: &Ctx<'_>, player: Uuid, at: i64) -> Result<()> {
        let saved = self.saved(ctx, player)?;
        storage::save_scythe_at(ctx, player, at)?;
        let scythe_at = Some(at);
        self.remember(player, Saved { scythe_at, ..saved });
        Ok(())
    }

    fn remember(&self, player: Uuid, saved: Saved) {
        lock(&self.players)
            .entry(player.to_u128())
            .or_default()
            .saved = Some(saved);
    }

    /// Whether a player may be told something now.
    pub fn may_hint(&self, player: Uuid) -> bool {
        let mut players = lock(&self.players);
        let profile = players.entry(player.to_u128()).or_default();
        let due = profile
            .hinted
            .is_none_or(|at| at.elapsed().as_secs() >= HINT_PAUSE_SECONDS);
        if due {
            profile.hinted = Some(Instant::now());
        }
        due
    }

    /// A click of the player was taken for a harvest.
    pub fn click_taken(&self, player: Uuid) {
        lock(&self.players)
            .entry(player.to_u128())
            .or_default()
            .clicked = Some(Instant::now());
    }

    /// Whether a click of the player was taken just now.
    pub fn took_click(&self, player: Uuid) -> bool {
        lock(&self.players)
            .get(&player.to_u128())
            .and_then(|p| p.clicked)
            .is_some_and(|at| at.elapsed() < CLICK_USE)
    }

    /// Drops what was read of a player.
    pub fn forget(&self, player: Uuid) {
        lock(&self.players).remove(&player.to_u128());
    }
}
