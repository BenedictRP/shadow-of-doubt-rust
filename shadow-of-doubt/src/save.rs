//! Persistence: `profile.json` (settings, best times, unlocks) and `savegame.json` (one run).
//! Nothing in here panics on bad input; every failure comes back as a message for the UI.

use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

use serde::{de::DeserializeOwned, Deserialize, Serialize};

use crate::difficulty::Tier;
use crate::level::{Outcome, Variant, World};
use crate::player::Input;

const SAVE_VERSION: u32 = 1;
const PROFILE_VERSION: u32 = 1;

pub fn data_dir() -> PathBuf {
    if let Some(p) = std::env::var_os("SHADOW_DATA_DIR") {
        return p.into();
    }
    dirs::data_dir().unwrap_or_else(|| PathBuf::from(".")).join("shadow-of-doubt")
}

#[derive(Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct Settings {
    pub narrator: bool,
    pub master: u8,
    pub sfx: u8,
    pub music: u8,
    pub muted: bool,
    pub shake: bool,
}

impl Default for Settings {
    fn default() -> Self {
        Self { narrator: true, master: 8, sfx: 8, music: 6, muted: false, shake: true }
    }
}

impl Settings {
    fn gain(&self, channel: u8) -> f32 {
        if self.muted {
            return 0.0;
        }
        self.master.min(10) as f32 / 10.0 * channel.min(10) as f32 / 10.0
    }
    pub fn sfx_gain(&self) -> f32 {
        self.gain(self.sfx)
    }
    pub fn music_gain(&self) -> f32 {
        self.gain(self.music)
    }
}

#[derive(Clone, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Profile {
    pub version: u32,
    pub settings: Settings,
    /// "HARD/L14" -> best clear of that level, "HARD/run" -> best full run. Seconds.
    pub bests: BTreeMap<String, f64>,
    pub cleared: Vec<Tier>,
    /// What the Narrator calls you. Saved as `name` before v6, hence the alias.
    #[serde(alias = "name")]
    pub player_name: String,
    pub achievements: Vec<String>,
    pub lifetime_deaths: u32,
    /// Times each level has been beaten; feeds "traps that learn".
    pub clears: BTreeMap<String, u32>,
    /// Run id -> most deaths that run has ever had, per level. Lives outside the save
    /// files so that loading an older save can't take deaths back.
    pub run_deaths: BTreeMap<String, Vec<u32>>,
}

impl Profile {
    pub fn variant_for(&self, tier: Tier, level: usize) -> Variant {
        let beaten = self.clears.get(&format!("L{}", level + 1)).copied().unwrap_or(0);
        if tier != Tier::Story && beaten >= 3 && crate::levels_liars::LEARNABLE.contains(&level) {
            Variant::Learned
        } else {
            Variant::Original
        }
    }

    /// Fold another profile's progress into this one. Nothing is ever lost by importing.
    pub fn merge(&mut self, other: Profile) {
        for (k, v) in other.bests {
            if v.is_finite() && v > 0.0 {
                self.submit(k, v);
            }
        }
        for t in other.cleared {
            if !self.cleared.contains(&t) {
                self.cleared.push(t);
            }
        }
        for a in other.achievements {
            if !self.achievements.contains(&a) {
                self.achievements.push(a);
            }
        }
        for (k, n) in other.clears {
            let mine = self.clears.entry(k).or_default();
            *mine = (*mine).max(n);
        }
        self.lifetime_deaths = self.lifetime_deaths.max(other.lifetime_deaths);
        if self.player_name.trim().is_empty() {
            self.player_name = other.player_name.trim().chars().take(20).collect();
        }
    }

    pub fn remember_deaths(&mut self, run: u64, level_deaths: &[u32]) {
        self.run_deaths.insert(format!("{run:020}"), level_deaths.to_vec());
        while self.run_deaths.len() > 200 {
            self.run_deaths.pop_first();
        }
    }

    pub fn export(&self, path: &Path) -> Result<(), String> {
        write_json(path, self)
    }

    pub fn import(&mut self, path: &Path) -> Result<(), String> {
        if !path.exists() {
            return Err(format!("Nothing to import. Put your export file at {}", path.display()));
        }
        let other: Profile = read_json(path).map_err(|_| "That progress file is corrupted.".to_string())?;
        if other.version == 0 || other.version > PROFILE_VERSION {
            return Err("That file isn't a progress export from this version of the game.".into());
        }
        self.merge(other);
        Ok(())
    }

    pub fn level_key(tier: Tier, level: usize) -> String {
        format!("{}/L{}", Self::board(tier), level + 1)
    }
    pub fn run_key(tier: Tier) -> String {
        format!("{}/run", Self::board(tier))
    }
    /// Every level got longer in v8, so every tier gets a fresh leaderboard.
    fn board(tier: Tier) -> String {
        match tier {
            Tier::Story | Tier::Easy => format!("{}@v8", tier.name()),
            Tier::Nightmare => format!("{}@v11", tier.name()),
            _ => format!("{}@v9", tier.name()),
        }
    }
    pub fn unlocked(&self, tier: Tier) -> bool {
        // Anything already beaten stays open, whatever the order it was done in.
        self.cleared.contains(&tier) || tier.requires().is_none_or(|r| self.cleared.contains(&r))
    }
    /// Records `secs` if it beats the stored best. Returns true if it did.
    pub fn submit(&mut self, key: String, secs: f64) -> bool {
        match self.bests.get(&key) {
            Some(&old) if old <= secs => false,
            _ => {
                self.bests.insert(key, secs);
                true
            }
        }
    }

    pub fn load(dir: &Path) -> (Self, Option<String>) {
        let path = dir.join("profile.json");
        if !path.exists() {
            return (Self::default(), None);
        }
        match read_json::<Profile>(&path) {
            Ok(p) if p.version <= PROFILE_VERSION => (p, None),
            _ => {
                let _ = fs::rename(&path, dir.join("profile.broken.json"));
                (Self::default(), Some("Settings file was unreadable. Using defaults (old file kept as profile.broken.json).".into()))
            }
        }
    }

    pub fn save(&mut self, dir: &Path) -> Result<(), String> {
        self.version = PROFILE_VERSION;
        write_json(&dir.join("profile.json"), self)
    }
}

/// A saved run. The level in progress is stored as its input history: the simulation
/// is deterministic, so replaying it restores the player and every trap exactly.
#[derive(Serialize, Deserialize)]
pub struct RunSave {
    pub version: u32,
    pub tier: Tier,
    pub level: usize,
    pub deaths: u32,
    pub run_time: f64,
    pub level_deaths: Vec<u32>,
    /// Death count when this attempt began (level 8 prints it into the world).
    pub attempt_deaths: u32,
    /// Run-length encoded inputs: (bits, frames).
    pub inputs: Vec<(u8, u32)>,
    pub player: (f32, f32),
    #[serde(default)]
    pub variant: Variant,
    /// The Narrator has replaced this level with his own.
    #[serde(default)]
    pub snapped: bool,
    /// The run was resumed from a manual save, so it can't set a full-run record.
    #[serde(default)]
    pub loaded: bool,
    /// Which run this is. 0 in saves from before v10.
    #[serde(default)]
    pub run_id: u64,
    #[serde(default)]
    pub shuffle: u32,
    /// Inputs from the start of the level up to the checkpoint, once it has been reached.
    #[serde(default)]
    pub checkpoint: Option<Vec<(u8, u32)>>,
}

pub const AUTOSAVE: &str = "autosave.json";

pub fn pack(i: Input) -> u8 {
    i.left as u8 | (i.right as u8) << 1 | (i.jump_held as u8) << 2 | (i.jump_pressed as u8) << 3 | (i.act as u8) << 4
}

fn unpack(b: u8) -> Input {
    Input { left: b & 1 != 0, right: b & 2 != 0, jump_held: b & 4 != 0, jump_pressed: b & 8 != 0, act: b & 16 != 0 }
}

pub fn record(log: &mut Vec<(u8, u32)>, i: Input) {
    let b = pack(i);
    match log.last_mut() {
        Some((last, n)) if *last == b => *n += 1,
        _ => log.push((b, 1)),
    }
}

impl RunSave {
    pub fn write(&mut self, dir: &Path) -> Result<(), String> {
        self.write_to(dir, "savegame.json")
    }

    pub fn write_to(&mut self, dir: &Path, file: &str) -> Result<(), String> {
        self.version = SAVE_VERSION;
        write_json(&dir.join(file), self)
    }

    #[cfg(test)]
    pub fn read(dir: &Path) -> Result<RunSave, String> {
        Self::read_from(dir, "savegame.json")
    }

    pub fn read_from(dir: &Path, file: &str) -> Result<RunSave, String> {
        let path = dir.join(file);
        if !path.exists() {
            return Err("No save file yet. Pause during a run and pick Save Game.".into());
        }
        let text = fs::read_to_string(&path).map_err(|e| format!("Couldn't read the save file: {e}"))?;
        let value: serde_json::Value =
            serde_json::from_str(&text).map_err(|_| "That save file is corrupted. Start a new run and save over it.".to_string())?;
        match value.get("version").and_then(|v| v.as_u64()) {
            Some(v) if v == SAVE_VERSION as u64 => {}
            Some(v) => return Err(format!("That save is from a different version of the game (save v{v}, game v{SAVE_VERSION}).")),
            None => return Err("That save file is corrupted (no version number).".into()),
        }
        let mut s: RunSave = serde_json::from_value(value).map_err(|_| "That save file is corrupted (bad fields).".to_string())?;
        if s.tier == Tier::Nightmare && s.level < 16 {
            return Err("Nightmare was rebuilt in this update, so that old Nightmare save can't continue. Start a new one!".into());
        }
        if s.tier == Tier::Story && s.level < 8 {
            return Err("Story has its own levels now, so that old Story save can't continue. Start a new one!".into());
        }
        let frames: u64 = s.inputs.iter().map(|&(_, n)| n as u64).sum();
        // Nightmare runs saved before the boss existed have one slot fewer.
        if s.tier == Tier::Nightmare && s.level_deaths.len() == 8 {
            s.level_deaths.push(0);
        }
        if !s.tier.levels().contains(&s.level)
            || s.level_deaths.len() != s.tier.levels().len()
            || !s.run_time.is_finite()
            || s.run_time < 0.0
            || frames > 60 * 60 * 60
        {
            return Err("That save file is corrupted (impossible values).".into());
        }
        Ok(s)
    }

    /// Rebuild the world by replaying the attempt. `None` if it no longer lines up
    /// (for example, the level was edited since the save was made).
    pub fn replay(&self) -> Option<World> {
        Self::play(World::shuffled(self.level, self.attempt_deaths, self.tier, self.variant, self.shuffle), &self.inputs)
            .filter(|w| (w.player.pos.x - self.player.0).abs() < 1.0 && (w.player.pos.y - self.player.1).abs() < 1.0)
    }

    /// Feed recorded inputs into `w`. `None` if the player doesn't survive them.
    pub fn play(mut w: World, inputs: &[(u8, u32)]) -> Option<World> {
        for &(bits, n) in inputs {
            for _ in 0..n {
                if w.outcome != Outcome::Playing {
                    return None;
                }
                w.step(unpack(bits));
            }
        }
        (w.outcome == Outcome::Playing).then_some(w)
    }
}

fn read_json<T: DeserializeOwned>(path: &Path) -> Result<T, String> {
    let text = fs::read_to_string(path).map_err(|e| e.to_string())?;
    serde_json::from_str(&text).map_err(|e| e.to_string())
}

/// Write to a temp file first, then rename, so a crash mid-write can't eat the old save.
fn write_json<T: Serialize>(path: &Path, value: &T) -> Result<(), String> {
    let run = || -> std::io::Result<()> {
        if let Some(dir) = path.parent() {
            fs::create_dir_all(dir)?;
        }
        let tmp = path.with_extension("tmp");
        fs::write(&tmp, serde_json::to_vec_pretty(value)?)?;
        fs::rename(&tmp, path)
    };
    run().map_err(|e| e.to_string())
}
