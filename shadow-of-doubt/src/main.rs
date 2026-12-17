//! SHADOW OF DOUBT - a ragebait puzzle-platformer.
//!
//! Move: A/D or Left/Right   Jump: Space/W/Up   Restart: R   Pause: Esc/P   Mute: M

mod achievements;
mod audio;
mod card;
mod difficulty;
mod level;
mod levels_extra;
mod levels_hard;
mod levels_liars;
mod narrator;
mod player;
mod roast;
mod save;
mod triggers;
mod ui;
mod vfx;

use audio::{Audio, Sfx};
use difficulty::Tier;
use level::{Cause, Outcome, Variant, World, DT};
use macroquad::prelude::*;
use player::Input;
use save::{Profile, RunSave};
use vfx::{Vfx, VH, VW};

const DEATH_TIME: f32 = 0.25;
const CLEAR_TIME: f32 = 0.7;

#[derive(Clone, Copy, PartialEq)]
enum Screen {
    Title,
    Difficulty,
    Settings { from_pause: bool },
    Playing,
    Paused,
    Summary,
    Profile,
    Achievements,
}

/// Everything that belongs to one run, from level one to the summary screen.
struct Run {
    tier: Tier,
    index: usize,
    deaths: u32,
    time: f64,
    level_deaths: Vec<u32>,
    causes: Vec<(Cause, u32)>,
    /// Runs resumed from a save can't set a full-run record.
    loaded: bool,
    variant: Variant,
    /// The Narrator has replaced the current level with his own.
    snapped: bool,
}

impl Run {
    fn new(tier: Tier) -> Self {
        Self {
            tier,
            index: tier.levels().start,
            deaths: 0,
            time: 0.0,
            level_deaths: vec![0; tier.levels().len()],
            causes: Vec::new(),
            loaded: false,
            variant: Variant::Original,
            snapped: false,
        }
    }
}

struct Summary {
    rank: &'static str,
    roast: &'static str,
    cause: Option<&'static str>,
    pace: &'static str,
    previous_best: Option<f64>,
    new_best: bool,
    age: f32,
}

struct Game {
    screen: Screen,
    cursor: usize,
    /// Eases toward `cursor`, for animated menus.
    cursor_anim: f32,
    /// Menu entry waiting for a second press to confirm.
    confirm: Option<usize>,
    run: Run,
    world: World,
    vfx: Vfx,
    audio: Audio,
    profile: Profile,
    data_dir: std::path::PathBuf,
    summary: Option<Summary>,
    message: Option<(String, bool, f32)>,
    death_line: Option<(&'static str, f32)>,
    inputs: Vec<(u8, u32)>,
    attempt_deaths: u32,
    level_best: Option<f64>,
    new_level_best: bool,
    accumulator: f32,
    /// Latched between render frames so a tap is never lost by the fixed-step loop.
    jump_pressed: bool,
    /// Set after a menu closes: jump is ignored until the key has been let go.
    jump_locked: bool,
    /// The first frame after a menu or load must not count its (possibly huge) delta time.
    skip_frame: bool,
    dying: f32,
    clearing: f32,
    cam_x: f32,
    look_ahead: f32,
    quit: bool,
    narrator: narrator::Narrator,
    /// Name being typed on the profile screen.
    typing: Option<String>,
    /// The name prompt was opened by the game at launch; confirming it leads on to the title.
    launch_prompt: bool,
    unlocked: Option<(&'static str, f32)>,
    /// Draw the result card this frame and save it.
    capture_card: bool,
}

const TITLE_ITEMS: [&str; 6] = ["New Game", "Load Game", "Profile", "Achievements", "Settings", "Quit"];
const PROFILE_ITEMS: [&str; 4] = ["Change Name", "Export Progress", "Import Progress", "Back"];

fn progress_file() -> std::path::PathBuf {
    let dir = if std::env::var_os("SHADOW_DATA_DIR").is_some() {
        save::data_dir()
    } else {
        dirs::document_dir().filter(|p| p.is_dir()).unwrap_or_else(save::data_dir)
    };
    dir.join("shadow-of-doubt-progress.json")
}
const PAUSE_ITEMS: [&str; 7] =
    ["Resume", "Restart Level", "Restart Run", "Save Game", "Load Game", "Settings", "Quit to Title"];
const JUMP_KEYS: [KeyCode; 3] = [KeyCode::Space, KeyCode::W, KeyCode::Up];

fn pressed(keys: &[KeyCode]) -> bool {
    keys.iter().any(|&k| is_key_pressed(k))
}

fn down(keys: &[KeyCode]) -> bool {
    keys.iter().any(|&k| is_key_down(k))
}

impl Game {
    fn new() -> Self {
        let data_dir = save::data_dir();
        let (profile, warning) = Profile::load(&data_dir);
        let mut game = Self {
            screen: Screen::Title,
            cursor: 0,
            cursor_anim: 0.0,
            confirm: None,
            run: Run::new(Tier::Easy),
            world: World::new(0, 0, Tier::Easy, level::Variant::Original),
            vfx: Vfx::new(),
            audio: Audio::new(),
            profile,
            data_dir,
            summary: None,
            message: warning.map(|w| (w, false, 6.0)),
            death_line: None,
            inputs: Vec::new(),
            attempt_deaths: 0,
            level_best: None,
            new_level_best: false,
            accumulator: 0.0,
            jump_pressed: false,
            jump_locked: false,
            skip_frame: false,
            dying: 0.0,
            clearing: 0.0,
            cam_x: VW * 0.5,
            look_ahead: 0.0,
            quit: false,
            narrator: narrator::Narrator::new(),
            typing: None,
            launch_prompt: false,
            unlocked: None,
            capture_card: false,
        };
        if game.profile.player_name.trim().is_empty() {
            game.screen = Screen::Profile;
            game.begin_typing();
            game.launch_prompt = true;
        }
        game
    }

    fn begin_typing(&mut self) {
        // Drop characters typed while navigating menus, so they don't land in the name.
        while get_char_pressed().is_some() {}
        self.typing = Some(self.profile.player_name.clone());
    }

    fn award(&mut self, ids: &[&'static str]) {
        for &id in ids {
            if !self.profile.achievements.iter().any(|a| a == id) {
                self.profile.achievements.push(id.to_string());
                if let Some(d) = achievements::ALL.iter().find(|d| d.id == id) {
                    self.unlocked = Some((d.name, 3.5));
                }
            }
        }
    }

    fn deaths_on_level(&self) -> u32 {
        self.run.level_deaths[self.run.index - self.run.tier.levels().start]
    }

    fn update_profile_screen(&mut self) {
        if let Some(name) = &mut self.typing {
            while let Some(c) = get_char_pressed() {
                if (c.is_ascii_alphanumeric() || " -_.".contains(c)) && name.len() < 20 {
                    name.push(c);
                }
            }
            if is_key_pressed(KeyCode::Backspace) {
                name.pop();
            }
            if is_key_pressed(KeyCode::Escape) {
                self.typing = None;
                self.click();
                if std::mem::take(&mut self.launch_prompt) {
                    self.go(Screen::Title);
                }
            } else if is_key_pressed(KeyCode::Enter) {
                let entered = name.trim().to_string();
                if entered.is_empty() {
                    self.say(false, "Type a name first, or press Esc.");
                } else {
                    self.typing = None;
                    self.profile.player_name = entered;
                    self.persist_profile();
                    self.click();
                    if std::mem::take(&mut self.launch_prompt) {
                        self.go(Screen::Title);
                    }
                }
            }
            return;
        }
        if is_key_pressed(KeyCode::Escape) {
            self.click();
            self.go(Screen::Title);
            self.cursor = 2;
        } else if self.navigate(PROFILE_ITEMS.len()) {
            match self.cursor {
                0 => self.begin_typing(),
                1 => {
                    self.persist_profile();
                    let path = progress_file();
                    match self.profile.export(&path) {
                        Ok(()) => self.say(true, format!("Exported to {}", path.display())),
                        Err(e) => self.say(false, format!("Export failed: {e}")),
                    }
                }
                2 => match self.profile.import(&progress_file()) {
                    Ok(()) => {
                        self.say(true, "Progress imported.");
                        self.persist_profile();
                    }
                    Err(e) => self.say(false, e),
                },
                _ => {
                    self.go(Screen::Title);
                    self.cursor = 2;
                }
            }
        }
    }

    fn say(&mut self, ok: bool, text: impl Into<String>) {
        self.message = Some((text.into(), ok, 4.0));
    }

    fn persist_profile(&mut self) {
        if let Err(e) = self.profile.save(&self.data_dir) {
            self.say(false, format!("Couldn't save settings/records: {e}"));
        }
    }

    fn go(&mut self, screen: Screen) {
        self.screen = screen;
        self.cursor = 0;
        self.confirm = None;
    }

    /// Hand control to the player, without leaking menu time or menu keypresses into the game.
    fn enter_play(&mut self) {
        self.go(Screen::Playing);
        self.accumulator = 0.0;
        self.jump_pressed = false;
        self.jump_locked = true;
        self.skip_frame = true;
    }

    fn load_level(&mut self, index: usize) {
        let first_attempt = index != self.run.index || self.run.deaths == 0;
        if index != self.run.index {
            self.run.snapped = false;
        }
        self.run.index = index;
        self.run.variant = if self.run.snapped { Variant::Handmade } else { self.profile.variant_for(self.run.tier, index) };
        if first_attempt || (self.run.snapped && self.deaths_on_level() == 50) {
            self.narrator.level_started(index, self.run.variant, true, &self.profile.player_name);
        }
        self.attempt_deaths = self.run.deaths;
        self.world = World::new(index, self.run.deaths, self.run.tier, self.run.variant);
        self.inputs.clear();
        self.reset_presentation();
    }

    fn reset_presentation(&mut self) {
        self.vfx.reset_player(&self.world);
        self.level_best = self.profile.bests.get(&Profile::level_key(self.run.tier, self.run.index)).copied();
        self.new_level_best = false;
        self.accumulator = 0.0;
        self.jump_pressed = false;
        self.dying = 0.0;
        self.clearing = 0.0;
        self.look_ahead = 0.0;
        self.cam_x = self.camera_goal();
    }

    fn start_run(&mut self, tier: Tier) {
        self.run = Run::new(tier);
        self.summary = None;
        self.death_line = None;
        self.load_level(tier.levels().start);
        self.enter_play();
    }

    fn count_death(&mut self, cause: Cause) {
        self.run.deaths += 1;
        let slot = self.run.index - self.run.tier.levels().start;
        self.run.level_deaths[slot] += 1;
        match self.run.causes.iter_mut().find(|(c, _)| *c == cause) {
            Some((_, n)) => *n += 1,
            None => self.run.causes.push((cause, 1)),
        }
        self.death_line = Some((roast::death_line(cause), 1.8));
        self.profile.lifetime_deaths += 1;
        let here = self.run.level_deaths[slot];
        self.narrator.died(here, &self.profile.player_name);
        if here >= 50 {
            self.run.snapped = true;
        }
        self.award(&achievements::for_death(cause, self.run.index, here, self.profile.lifetime_deaths));
        self.persist_profile();
        self.audio.play(Sfx::Death, &self.profile.settings);
    }

    fn die(&mut self) {
        self.count_death(self.world.cause.unwrap_or(Cause::Object));
        self.dying = DEATH_TIME;
        self.vfx.shake = DEATH_TIME;
        let mut at = self.world.player.center();
        at.y = at.y.clamp(10.0, VH - 10.0);
        self.vfx.splatter(at);
    }

    fn win_level(&mut self) {
        self.clearing = CLEAR_TIME;
        self.award(&achievements::for_clear(self.run.variant, self.deaths_on_level(), self.world.time));
        self.narrator.won(&self.profile.player_name);
        // Only the original layout counts for best times, so records stay comparable.
        if self.run.variant == Variant::Original {
            let key = Profile::level_key(self.run.tier, self.run.index);
            self.new_level_best = self.profile.submit(key, self.world.time as f64);
        }
        if self.run.variant != Variant::Handmade && !self.run.loaded {
            *self.profile.clears.entry(format!("L{}", self.run.index + 1)).or_default() += 1;
        }
        self.persist_profile();
        self.audio.play(Sfx::Win, &self.profile.settings);
    }

    fn finish_run(&mut self) {
        let tier = self.run.tier;
        let previous_best = self.profile.bests.get(&Profile::run_key(tier)).copied();
        let new_best = !self.run.loaded && self.profile.submit(Profile::run_key(tier), self.run.time);
        self.award(&[achievements::for_tier(tier)]);
        if !self.profile.cleared.contains(&tier) {
            self.profile.cleared.push(tier);
        }
        self.persist_profile();
        let (rank, line) = roast::rank(self.run.deaths);
        self.summary = Some(Summary {
            rank,
            roast: line,
            cause: roast::cause_line(&self.run.causes),
            pace: roast::pace_line(self.run.time, tier.levels().len()),
            previous_best,
            new_best,
            age: 0.0,
        });
        self.go(Screen::Summary);
    }

    fn save_game(&mut self) {
        let last = self.run.tier.levels().end - 1;
        if self.clearing > 0.0 && self.run.index == last {
            return self.say(false, "That run is already won. Resume and take your victory.");
        }
        if self.clearing > 0.0 {
            self.load_level(self.run.index + 1);
        } else if self.dying > 0.0 {
            self.load_level(self.run.index);
        }
        let mut s = RunSave {
            version: 0,
            tier: self.run.tier,
            level: self.run.index,
            deaths: self.run.deaths,
            run_time: self.run.time,
            level_deaths: self.run.level_deaths.clone(),
            attempt_deaths: self.attempt_deaths,
            inputs: self.inputs.clone(),
            player: (self.world.player.pos.x, self.world.player.pos.y),
            variant: self.run.variant,
            snapped: self.run.snapped,
        };
        match s.write(&self.data_dir) {
            Ok(()) => self.say(true, format!("Game saved. Level {}, {} deaths.", s.level + 1, s.deaths)),
            Err(e) => self.say(false, format!("Save failed: {e}")),
        }
    }

    fn load_game(&mut self) {
        let s = match RunSave::read(&self.data_dir) {
            Ok(s) => s,
            Err(e) => return self.say(false, e),
        };
        self.run = Run::new(s.tier);
        self.run.index = s.level;
        self.run.deaths = s.deaths;
        self.run.time = s.run_time;
        self.run.level_deaths = s.level_deaths.clone();
        self.run.loaded = true;
        self.run.variant = s.variant;
        self.run.snapped = s.snapped;
        self.summary = None;
        self.death_line = None;
        match s.replay() {
            Some(world) => {
                self.world = world;
                self.world.rumble = 0.0;
                self.world.jumped = false;
                self.world.trap_fired = false;
                self.inputs = s.inputs;
                self.attempt_deaths = s.attempt_deaths;
                self.reset_presentation();
                self.say(true, format!("Game loaded. Level {}, {} deaths. Resume when ready.", s.level + 1, s.deaths));
            }
            None => {
                self.load_level(s.level);
                self.say(true, "Game loaded, but this level has changed since you saved, so it restarts from the beginning.");
            }
        }
        self.audio.silence_effects();
        // Land in the pause menu, so nobody is dropped mid-jump without warning.
        self.go(Screen::Paused);
    }

    fn click(&self) {
        self.audio.play(Sfx::Click, &self.profile.settings);
    }

    fn navigate(&mut self, count: usize) -> bool {
        let before = self.cursor;
        if pressed(&[KeyCode::Up, KeyCode::W]) {
            self.cursor = (self.cursor + count - 1) % count;
        }
        if pressed(&[KeyCode::Down, KeyCode::S]) {
            self.cursor = (self.cursor + 1) % count;
        }
        if self.cursor != before {
            self.confirm = None;
            self.click();
        }
        let chosen = pressed(&[KeyCode::Enter, KeyCode::Space]);
        if chosen {
            self.click();
        }
        chosen
    }

    /// The difficulty cards sit in a row, so Left/Right work as well as Up/Down.
    fn pick_tier(&mut self) -> bool {
        let n = Tier::ALL.len();
        let step = pressed(&[KeyCode::Right, KeyCode::D]) as usize + pressed(&[KeyCode::Left, KeyCode::A]) as usize * (n - 1);
        if step != 0 {
            self.cursor = (self.cursor + step) % n;
            self.click();
        }
        self.navigate(n)
    }

    fn update(&mut self, dt: f32) {
        if let Some((_, _, t)) = &mut self.message {
            *t -= dt;
            if *t <= 0.0 {
                self.message = None;
            }
        }
        if let Some((_, t)) = &mut self.unlocked {
            *t -= dt;
            if *t <= 0.0 {
                self.unlocked = None;
            }
        }
        if is_key_pressed(KeyCode::M) && self.typing.is_none() {
            self.profile.settings.muted ^= true;
            self.audio.apply(&self.profile.settings);
            let muted = self.profile.settings.muted;
            self.say(true, if muted { "Sound muted (M to unmute)" } else { "Sound on" });
            self.persist_profile();
        }

        self.cursor_anim += (self.cursor as f32 - self.cursor_anim) * (1.0 - (-14.0 * dt).exp());
        match self.screen {
            Screen::Title => {
                if self.navigate(TITLE_ITEMS.len()) {
                    match self.cursor {
                        0 => {
                            self.go(Screen::Difficulty);
                            self.cursor = 1;
                            self.cursor_anim = 1.0;
                        }
                        1 => self.load_game(),
                        2 => {
                            self.go(Screen::Profile);
                            if self.profile.player_name.trim().is_empty() {
                                self.begin_typing();
                            }
                        }
                        3 => self.go(Screen::Achievements),
                        4 => self.go(Screen::Settings { from_pause: false }),
                        _ => self.quit = true,
                    }
                }
            }
            Screen::Difficulty => {
                if is_key_pressed(KeyCode::Escape) {
                    self.click();
                    self.go(Screen::Title);
                } else if self.pick_tier() {
                    let tier = Tier::ALL[self.cursor];
                    if self.profile.unlocked(tier) {
                        self.start_run(tier);
                    } else {
                        self.say(false, "Locked. Beat Hard first.");
                    }
                }
            }
            Screen::Settings { from_pause } => self.update_settings(from_pause),
            Screen::Profile => self.update_profile_screen(),
            Screen::Achievements => {
                if pressed(&[KeyCode::Escape, KeyCode::Enter]) {
                    self.click();
                    self.go(Screen::Title);
                    self.cursor = 3;
                }
            }
            Screen::Paused => {
                if pressed(&[KeyCode::Escape, KeyCode::P]) {
                    self.click();
                    self.enter_play();
                } else if self.navigate(PAUSE_ITEMS.len()) {
                    let destructive = matches!(self.cursor, 2 | 4 | 6);
                    if destructive && self.confirm != Some(self.cursor) {
                        self.confirm = Some(self.cursor);
                        return;
                    }
                    self.confirm = None;
                    match self.cursor {
                        0 => self.enter_play(),
                        1 => {
                            self.count_death(Cause::GaveUp);
                            self.load_level(self.run.index);
                            self.enter_play();
                        }
                        2 => self.start_run(self.run.tier),
                        3 => self.save_game(),
                        4 => self.load_game(),
                        5 => self.go(Screen::Settings { from_pause: true }),
                        _ => {
                            self.audio.silence_effects();
                            self.persist_profile();
                            self.go(Screen::Title);
                        }
                    }
                }
            }
            Screen::Summary => {
                if let Some(s) = &mut self.summary {
                    s.age += dt;
                    if is_key_pressed(KeyCode::C) {
                        self.capture_card = true;
                        return;
                    }
                    if s.age > 1.2 && pressed(&[KeyCode::Space, KeyCode::Enter, KeyCode::Escape]) {
                        self.click();
                        self.go(Screen::Title);
                    }
                }
            }
            Screen::Playing => self.update_playing(dt),
        }

        // Everything in the world freezes while paused, particles included.
        let frozen = matches!(self.screen, Screen::Paused | Screen::Settings { from_pause: true });
        if !frozen {
            let w = (self.screen == Screen::Playing).then_some(&self.world);
            self.vfx.update(dt, w);
            if let Some((_, t)) = &mut self.death_line {
                *t -= dt;
                if *t <= 0.0 {
                    self.death_line = None;
                }
            }
        }
    }

    fn update_settings(&mut self, from_pause: bool) {
        const ROWS: usize = 6; // master, sfx, music, mute, narrator, back
        let before = self.cursor;
        let chosen = self.navigate(ROWS);
        let step = pressed(&[KeyCode::Right, KeyCode::D]) as i8 - pressed(&[KeyCode::Left, KeyCode::A]) as i8;
        let s = &mut self.profile.settings;
        if step != 0 && before < 3 {
            let v = match before {
                0 => &mut s.master,
                1 => &mut s.sfx,
                _ => &mut s.music,
            };
            *v = (*v as i8 + step).clamp(0, 10) as u8;
            self.audio.apply(&self.profile.settings);
            self.click();
        }
        if chosen && self.cursor == 3 {
            self.profile.settings.muted ^= true;
            self.audio.apply(&self.profile.settings);
        }
        if chosen && self.cursor == 4 {
            self.profile.settings.narrator ^= true;
        }
        if is_key_pressed(KeyCode::Escape) || (chosen && self.cursor == 5) {
            self.persist_profile();
            self.go(if from_pause { Screen::Paused } else { Screen::Title });
            self.cursor = if from_pause { 5 } else { 4 };
        }
    }

    fn camera_goal(&self) -> f32 {
        let max = (self.world.level.width - VW * 0.5).max(VW * 0.5);
        (self.world.player.center().x + self.look_ahead).clamp(VW * 0.5, max)
    }

    fn update_playing(&mut self, dt: f32) {
        if self.skip_frame {
            self.skip_frame = false;
            return;
        }
        if pressed(&[KeyCode::Escape, KeyCode::P]) {
            self.click();
            self.go(Screen::Paused);
            return;
        }
        self.run.time += dt as f64;
        let moving = down(&[KeyCode::A, KeyCode::D, KeyCode::Left, KeyCode::Right]) || down(&JUMP_KEYS);
        self.narrator.update(dt, &self.world, moving, &self.profile.player_name);

        if self.dying > 0.0 {
            self.dying -= dt;
            if self.dying <= 0.0 || is_key_pressed(KeyCode::R) {
                self.load_level(self.run.index);
            }
            return;
        }
        if self.clearing > 0.0 {
            self.clearing -= dt;
            if self.clearing <= 0.0 {
                if self.run.index + 1 == self.run.tier.levels().end {
                    self.finish_run();
                } else {
                    self.load_level(self.run.index + 1);
                }
            }
            return;
        }
        if is_key_pressed(KeyCode::R) {
            // A manual restart is still a death. Nice try.
            self.count_death(Cause::GaveUp);
            self.load_level(self.run.index);
            return;
        }

        if self.jump_locked && !down(&JUMP_KEYS) {
            self.jump_locked = false;
        }
        let can_jump = !self.jump_locked;
        self.jump_pressed |= can_jump && pressed(&JUMP_KEYS);
        let held = Input {
            left: down(&[KeyCode::A, KeyCode::Left]),
            right: down(&[KeyCode::D, KeyCode::Right]),
            jump_held: can_jump && down(&JUMP_KEYS),
            jump_pressed: false,
            act: is_key_down(KeyCode::F),
        };

        self.accumulator += dt;
        while self.accumulator >= DT {
            self.accumulator -= DT;
            let input = Input { jump_pressed: std::mem::take(&mut self.jump_pressed), ..held };
            self.world.step(input);
            save::record(&mut self.inputs, input);
            match self.world.outcome {
                Outcome::Playing => {}
                Outcome::Dead => {
                    self.die();
                    break;
                }
                Outcome::Won => {
                    self.win_level();
                    break;
                }
            }
        }

        if std::mem::take(&mut self.world.jumped) {
            self.audio.play(Sfx::Jump, &self.profile.settings);
        }
        if std::mem::take(&mut self.world.trap_fired) {
            self.audio.play(Sfx::Trap, &self.profile.settings);
        }
        self.vfx.shake = self.vfx.shake.max(std::mem::take(&mut self.world.rumble));

        let p = &self.world.player;
        // On one level the cameraman looks the wrong way.
        let wanted = if self.world.level.extras.camera_liar { -p.facing * 330.0 } else { (p.vel.x / 260.0) * 90.0 };
        self.look_ahead += (wanted - self.look_ahead) * (1.0 - (-2.5 * dt).exp());
        let goal = self.camera_goal();
        self.cam_x += (goal - self.cam_x) * (1.0 - (-6.0 * dt).exp());
    }

    fn draw(&self) {
        clear_background(BLACK);

        // Fixed 960x540 virtual screen, letterboxed into whatever the window is.
        let (sw, sh) = (screen_width(), screen_height());
        let scale = (sw / VW).min(sh / VH);
        let dpi = screen_dpi_scale();
        let (vw, vh) = (VW * scale, VH * scale);
        let viewport = Some((
            ((sw - vw) * 0.5 * dpi) as i32,
            ((sh - vh) * 0.5 * dpi) as i32,
            (vw * dpi) as i32,
            (vh * dpi) as i32,
        ));
        let camera = |target: Vec2| Camera2D {
            target,
            zoom: vec2(2.0 / VW, 2.0 / VH),
            viewport,
            ..Default::default()
        };
        let screen_cam = camera(vec2(VW * 0.5, VH * 0.5));

        let in_game = matches!(self.screen, Screen::Playing | Screen::Paused | Screen::Settings { from_pause: true });
        set_camera(&screen_cam);
        if in_game {
            self.vfx.background(self.cam_x);
            let s = if self.screen == Screen::Playing { self.vfx.shake.min(0.35) * 34.0 } else { 0.0 };
            let t = self.vfx.time;
            let shake = vec2((t * 91.0).sin(), (t * 127.0).cos()) * s;
            set_camera(&camera(vec2(self.cam_x.round(), VH * 0.5) + shake));
            self.vfx.world(&self.world, self.dying <= 0.0);
            set_camera(&screen_cam);
            self.vfx.overlay();
            ui::hud(self);
            if self.clearing > 0.0 {
                let a = 1.0 - (self.clearing / CLEAR_TIME);
                draw_rectangle(0.0, 0.0, VW, VH, Color::new(0.0, 0.0, 0.0, a));
                if self.new_level_best {
                    ui::centered(&format!("NEW BEST  {}", ui::clock(self.world.time as f64)), 270.0, 42, ui::ink(0.9));
                }
            }
        } else {
            self.vfx.background(self.vfx.time * 18.0);
            self.vfx.overlay();
        }

        match self.screen {
            Screen::Title => ui::title(self),
            Screen::Difficulty => ui::difficulty(self),
            Screen::Settings { .. } => ui::settings(self),
            Screen::Paused => ui::pause(self),
            Screen::Summary if self.capture_card => card::draw(self),
            Screen::Summary => ui::summary(self),
            Screen::Profile => ui::profile(self),
            Screen::Achievements => ui::achievements(self),
            Screen::Playing => {}
        }
        if !self.capture_card {
            ui::message(self);
            ui::unlocked(self);
        }
        set_default_camera();
    }
}

fn window() -> Conf {
    Conf {
        window_title: "Shadow of Doubt".to_owned(),
        window_width: 1280,
        window_height: 720,
        high_dpi: true,
        ..Default::default()
    }
}

#[macroquad::main(window)]
async fn main() {
    macroquad::rand::srand(macroquad::miniquad::date::now() as u64);
    let mut game = Game::new();
    loop {
        game.audio.poll(&game.profile.settings).await;
        // Clamp so a dragged window or a hitch can't teleport the player through a trap.
        game.update(get_frame_time().min(0.05));
        if game.quit {
            break;
        }
        game.draw();
        if game.capture_card {
            game.capture_card = false;
            match card::capture(&game) {
                Ok(path) => game.say(true, format!("Result card saved to {}", path.display())),
                Err(e) => game.say(false, format!("Couldn't save the card: {e}")),
            }
        }
        next_frame().await;
    }
}
