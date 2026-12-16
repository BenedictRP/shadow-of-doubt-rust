//! Level data, the deterministic world simulation, and all eight levels.

use macroquad::math::{vec2, Rect, Vec2};

use crate::difficulty::{Rules, Tier};
use crate::levels_extra as extra;
use crate::player::{hits, Input, Player, SIZE};
use crate::triggers::{self, Cond, TriggerAction as A, TriggerZone as Zone};

pub const DT: f32 = 1.0 / 60.0;
pub const LEVEL_COUNT: usize = 16;

#[derive(Clone, Debug)]
pub struct Waypoint {
    /// Seconds to wait before starting to move toward `to`.
    pub delay: f32,
    /// Target top-left position.
    pub to: Vec2,
    pub speed: f32,
    pub accel: f32,
}

#[derive(Clone, Debug, Default)]
pub struct Motion {
    path: Vec<Waypoint>,
    index: usize,
    wait: f32,
    speed: f32,
}

impl Motion {
    pub fn new(path: Vec<Waypoint>) -> Self {
        let (wait, speed) = path.first().map_or((0.0, 0.0), |w| (w.delay, w.speed));
        Self { path, index: 0, wait, speed }
    }

    pub fn moving(&self) -> bool {
        self.index < self.path.len() && self.wait <= 0.0
    }

    /// Advances along the path and returns the displacement for this step.
    fn step(&mut self, rect: &mut Rect, dt: f32) -> Vec2 {
        let Some(wp) = self.path.get(self.index) else { return Vec2::ZERO };
        if self.wait > 0.0 {
            self.wait -= dt;
            return Vec2::ZERO;
        }
        self.speed += wp.accel * dt;
        let to_go = wp.to - rect.point();
        let max = self.speed * dt;
        let delta = if to_go.length() <= max {
            self.index += 1;
            if let Some(next) = self.path.get(self.index) {
                self.wait = next.delay;
                self.speed = next.speed;
            }
            to_go
        } else {
            to_go.normalize() * max
        };
        rect.x += delta.x;
        rect.y += delta.y;
        delta
    }
}

#[derive(Clone, Debug)]
pub struct Platform {
    pub id: &'static str,
    pub rect: Rect,
    pub motion: Motion,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Dir {
    Up,
    Down,
    Left,
    Right,
}

#[derive(Clone, Debug)]
pub struct Spikes {
    pub id: &'static str,
    pub rect: Rect,
    pub dir: Dir,
    pub active: bool,
    pub delay: f32,
    pub vel: Vec2,
}

impl Spikes {
    fn hitbox(&self) -> Rect {
        // Slightly smaller than the art, so near misses stay misses.
        let r = self.rect;
        match self.dir {
            Dir::Up => Rect::new(r.x + 3.0, r.y + r.h * 0.3, r.w - 6.0, r.h * 0.7),
            Dir::Down => Rect::new(r.x + 3.0, r.y, r.w - 6.0, r.h * 0.7),
            Dir::Left => Rect::new(r.x + r.w * 0.2, r.y, r.w * 0.8, r.h),
            Dir::Right => Rect::new(r.x, r.y, r.w - 20.0, r.h),
        }
    }
}

#[derive(Clone, Debug)]
pub enum HazardLook {
    Crusher,
    Stone,
    HudText(String),
    SawText(String),
}

#[derive(Clone, Debug)]
pub struct Hazard {
    pub id: &'static str,
    pub rect: Rect,
    pub look: HazardLook,
    pub motion: Motion,
    pub active: bool,
    /// Harmless (and drawn attached to the HUD) while this is above zero.
    pub arming: f32,
    pub arming_total: f32,
    /// If true, the hazard turns into an ordinary solid once its motion ends.
    pub solidify: bool,
}

#[derive(Clone, Debug)]
pub enum FakeLook {
    Spike,
    Sign(&'static str),
}

#[derive(Clone, Debug)]
pub struct Fake {
    pub id: &'static str,
    pub rect: Rect,
    pub look: FakeLook,
    pub revealed: bool,
    pub fade: f32,
}

#[derive(Clone, Debug)]
pub struct Door {
    pub rect: Rect,
    pub target: Option<Vec2>,
    pub speed: f32,
    pub upside_down: bool,
    pub walk: f32,
}

impl Door {
    pub fn touches(&self, body: Rect) -> bool {
        let r = self.rect;
        self.target.is_none() && hits(&Rect::new(r.x + 8.0, r.y + 6.0, r.w - 16.0, r.h - 12.0), &body)
    }
}

#[derive(Clone, Debug)]
pub struct Level {
    pub name: &'static str,
    pub width: f32,
    pub spawn: Vec2,
    pub platforms: Vec<Platform>,
    pub spikes: Vec<Spikes>,
    pub triggers: Vec<Zone>,
    pub moving_hazards: Vec<Hazard>,
    pub fake_elements: Vec<Fake>,
    pub door: Door,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Outcome {
    Playing,
    Dead,
    Won,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Cause {
    Spikes,
    Fall,
    Crushed,
    Object,
    TimeUp,
    GaveUp,
}

#[derive(Clone)]
pub struct World {
    pub rules: Rules,
    pub cause: Option<Cause>,
    pub time_limit: Option<f32>,
    /// Set by the sim, drained by the game loop (for sound effects).
    pub jumped: bool,
    pub trap_fired: bool,
    pub level: Level,
    pub player: Player,
    pub outcome: Outcome,
    pub time: f32,
    /// Pending camera rumble requested by traps (seconds).
    pub rumble: f32,
}

impl World {
    pub fn new(index: usize, deaths: u32, tier: Tier) -> Self {
        let level = build(index, deaths);
        let rules = tier.rules();
        let player = Player::new(level.spawn, &rules);
        Self {
            time_limit: rules.time_limited.then_some(TIME_LIMITS[index]),
            rules,
            cause: None,
            jumped: false,
            trap_fired: false,
            level,
            player,
            outcome: Outcome::Playing,
            time: 0.0,
            rumble: 0.0,
        }
    }

    fn kill(&mut self, cause: Cause) {
        self.outcome = Outcome::Dead;
        self.cause.get_or_insert(cause);
    }

    /// Advance the simulation by exactly one fixed timestep.
    pub fn step(&mut self, input: Input) {
        if self.outcome != Outcome::Playing {
            return;
        }
        self.time += DT;
        let trap_dt = DT * self.rules.trap_speed;

        // 1. Moving platforms: carry riders, shove anyone in the way.
        for i in 0..self.level.platforms.len() {
            let p = &mut self.level.platforms[i];
            let id = p.id;
            let delta = p.motion.step(&mut p.rect, trap_dt);
            if delta == Vec2::ZERO {
                continue;
            }
            let rect = p.rect;
            let pl = &mut self.player;
            if pl.standing_on == Some(id) {
                pl.pos += delta;
            } else if hits(&pl.rect(), &rect) {
                if delta.x.abs() > delta.y.abs() {
                    pl.pos.x = if delta.x < 0.0 { rect.x - SIZE.x } else { rect.right() };
                } else {
                    pl.pos.y = if delta.y < 0.0 { rect.y - SIZE.y } else { rect.bottom() };
                    pl.vel.y = pl.vel.y.max(delta.y / DT);
                }
            }
            let body = self.player.rect();
            let squashed = self.level.platforms.iter().any(|q| {
                q.rect.intersect(body).is_some_and(|o| o.w > 4.0 && o.h > 4.0)
            });
            if squashed {
                self.kill(Cause::Crushed);
                return;
            }
        }

        // 2. Player.
        let jumped = self.player.update(input, &self.level.platforms);
        self.jumped |= jumped;

        // 3. Traps.
        triggers::process(self, jumped);

        // 4. Hazards, spikes, scenery.
        let body = self.player.rect();
        let mut solidified = Vec::new();
        let mut killed = None;
        for h in self.level.moving_hazards.iter_mut().filter(|h| h.active) {
            h.motion.step(&mut h.rect, trap_dt);
            h.arming = (h.arming - trap_dt).max(0.0);
            let done = h.motion.index >= h.motion.path.len();
            let hit = Rect::new(h.rect.x + 4.0, h.rect.y + 4.0, h.rect.w - 8.0, h.rect.h - 6.0);
            if h.arming <= 0.0 && hits(&hit, &body) {
                killed = Some(if matches!(h.look, HazardLook::Crusher) { Cause::Crushed } else { Cause::Object });
            }
            if done && h.solidify {
                h.active = false;
                solidified.push(Platform { id: h.id, rect: h.rect, motion: Motion::default() });
                self.rumble = self.rumble.max(0.3);
            }
        }
        self.level.platforms.extend(solidified);

        for s in self.level.spikes.iter_mut().filter(|s| s.active) {
            if s.delay > 0.0 {
                s.delay -= trap_dt;
            } else {
                s.rect.x += s.vel.x * trap_dt;
                s.rect.y += s.vel.y * trap_dt;
            }
            if hits(&s.hitbox(), &body) {
                killed = Some(Cause::Spikes);
            }
        }
        if let Some(c) = killed {
            self.kill(c);
        }

        for f in self.level.fake_elements.iter_mut().filter(|f| f.revealed) {
            f.fade = (f.fade + DT * 2.5).min(1.0);
        }

        // 5. Door.
        let door = &mut self.level.door;
        if let Some(to) = door.target {
            let to_go = to - door.rect.point();
            let max = door.speed * DT;
            door.walk += DT;
            if to_go.length() <= max {
                door.rect.x = to.x;
                door.rect.y = to.y;
                door.target = None;
            } else {
                let d = to_go.normalize() * max;
                door.rect.x += d.x;
                door.rect.y += d.y;
            }
        }

        // 6. Outcome.
        if self.player.pos.y > 640.0 || self.player.pos.y < -200.0 {
            self.kill(Cause::Fall);
        }
        let trap_door = self.level.triggers.iter().any(|t| t.cond == Cond::TouchDoor && !t.fired);
        if self.outcome == Outcome::Playing && !trap_door && self.level.door.touches(body) {
            self.outcome = Outcome::Won;
        }
        if self.outcome == Outcome::Playing && self.time_limit.is_some_and(|t| self.time >= t) {
            self.kill(Cause::TimeUp);
        }
    }
}

// ---------------------------------------------------------------------------
// Level construction helpers
// ---------------------------------------------------------------------------

pub fn solid(id: &'static str, x: f32, y: f32, w: f32, h: f32) -> Platform {
    Platform { id, rect: Rect::new(x, y, w, h), motion: Motion::default() }
}

pub fn ground(x: f32, y: f32, w: f32) -> Platform {
    solid("", x, y, w, 400.0)
}

pub fn spikes(x: f32, y: f32, w: f32, h: f32, dir: Dir) -> Spikes {
    Spikes { id: "", rect: Rect::new(x, y, w, h), dir, active: true, delay: 0.0, vel: Vec2::ZERO }
}

pub fn hazard(id: &'static str, rect: Rect, look: HazardLook, solidify: bool) -> Hazard {
    Hazard {
        id,
        rect,
        look,
        motion: Motion::default(),
        active: false,
        arming: 0.0,
        arming_total: 0.0,
        solidify,
    }
}

pub fn door(x: f32, floor_y: f32) -> Door {
    Door { rect: Rect::new(x, floor_y - 74.0, 46.0, 74.0), target: None, speed: 0.0, upside_down: false, walk: 0.0 }
}

pub fn wp(delay: f32, x: f32, y: f32, speed: f32, accel: f32) -> Waypoint {
    Waypoint { delay, to: vec2(x, y), speed, accel }
}

pub fn empty(name: &'static str, width: f32, spawn: Vec2, door: Door) -> Level {
    Level {
        name,
        width,
        spawn,
        platforms: vec![],
        spikes: vec![],
        triggers: vec![],
        moving_hazards: vec![],
        fake_elements: vec![],
        door,
    }
}

pub fn build(index: usize, deaths: u32) -> Level {
    match index {
        0 => first_steps(),
        1 => trust_the_floor(),
        2 => do_not_touch(),
        3 => mirror_mind(),
        4 => helpful_bridge(),
        5 => false_salvation(),
        6 => gravitys_betrayal(),
        7 => finale(deaths),
        8 => extra::keep_moving(),
        9 => extra::deja_vu(),
        10 => extra::going_up(),
        11 => extra::personal_space(),
        12 => extra::rain_check(),
        13 => extra::left_is_right(),
        14 => extra::upside_downer(),
        _ => extra::trust_issues(),
    }
}

/// Nightmare-only countdown for each level, in seconds.
pub const TIME_LIMITS: [f32; LEVEL_COUNT] = [9.0, 13.0, 10.0, 10.0, 13.0, 17.0, 11.0, 13.0, 9.0, 9.0, 11.0, 14.0, 14.0, 14.0, 13.0, 22.0];

// ---------------------------------------------------------------------------
// The levels
// ---------------------------------------------------------------------------

fn first_steps() -> Level {
    let mut l = empty("First Steps", 1250.0, vec2(90.0, 390.0), door(1080.0, 420.0));
    l.platforms = vec![
        ground(-400.0, 420.0, 900.0),
        ground(600.0, 420.0, 1100.0),
        solid("", 500.0, 510.0, 100.0, 300.0),
        solid("", -60.0, -400.0, 60.0, 820.0),
        // Identical-looking ceiling teeth. Only one of them is loose.
        solid("", 270.0, -400.0, 70.0, 540.0),
        solid("slab", 562.0, -400.0, 38.0, 540.0),
        solid("", 800.0, -400.0, 90.0, 525.0),
    ];
    l.spikes = vec![spikes(500.0, 482.0, 100.0, 28.0, Dir::Up)];
    // The zone sits high above the gap: a full jump enters it, a short hop never does.
    l.triggers = vec![Zone::new(
        Rect::new(450.0, 190.0, 100.0, 122.0),
        Cond::Enter,
        vec![A::DropPlatform { id: "slab", delay: 0.0, speed: 9000.0, accel: 0.0, to_y: -220.0 }],
    )];
    l
}

fn trust_the_floor() -> Level {
    let mut l = empty("Trust the Floor", 1400.0, vec2(70.0, 390.0), door(1230.0, 420.0));
    l.platforms = vec![
        solid("", -60.0, -400.0, 60.0, 820.0),
        ground(-400.0, 420.0, 650.0),
        solid("", 340.0, 420.0, 130.0, 400.0),
        solid("", 560.0, 420.0, 130.0, 400.0),
        solid("third", 780.0, 385.0, 130.0, 435.0),
        ground(1000.0, 420.0, 800.0),
    ];
    l.triggers = vec![Zone::new(
        Rect::new(560.0, 300.0, 130.0, 130.0),
        Cond::StandOn(""),
        vec![A::SlideEntity {
            id: "third",
            path: vec![wp(0.08, 540.0, 385.0, 430.0, 0.0), wp(0.9, 780.0, 385.0, 125.0, 0.0)],
        }],
    )];
    l
}

fn do_not_touch() -> Level {
    let mut l = empty("Do Not Touch", 1450.0, vec2(70.0, 390.0), door(1300.0, 420.0));
    l.platforms = vec![
        solid("", -60.0, -400.0, 60.0, 820.0),
        ground(-400.0, 420.0, 2300.0),
        solid("", -400.0, -400.0, 650.0, 540.0),
        solid("", 1210.0, -400.0, 700.0, 540.0),
    ];
    l.moving_hazards = vec![hazard(
        "crusher",
        Rect::new(250.0, -400.0, 960.0, 540.0),
        HazardLook::Crusher,
        false,
    )];
    // The crusher is "active" from the start: it *is* the ceiling.
    l.moving_hazards[0].active = true;
    l.fake_elements = vec![
        Fake { id: "sign", rect: Rect::new(590.0, 205.0, 280.0, 66.0), look: FakeLook::Sign("DON'T JUMP"), revealed: false, fade: 0.0 },
        Fake { id: "spike", rect: Rect::new(720.0, 398.0, 24.0, 22.0), look: FakeLook::Spike, revealed: false, fade: 0.0 },
    ];
    l.triggers = vec![
        Zone::new(
            Rect::new(215.0, 0.0, 1005.0, 430.0),
            Cond::JumpIn,
            vec![A::DropPlatform { id: "crusher", delay: 0.06, speed: 900.0, accel: 7000.0, to_y: -120.0 }],
        ),
        Zone::new(Rect::new(718.0, 330.0, 28.0, 100.0), Cond::Enter, vec![A::FakeHazard { id: "spike" }]),
    ];
    l
}

fn mirror_mind() -> Level {
    let mut l = empty("Mirror Mind", 1400.0, vec2(70.0, 430.0), door(1270.0, 165.0));
    l.platforms = vec![
        solid("", -60.0, -400.0, 60.0, 860.0),
        ground(-400.0, 460.0, 620.0),
        solid("", 280.0, 418.0, 120.0, 400.0),
        solid("", 460.0, 376.0, 120.0, 400.0),
        solid("", 640.0, 334.0, 120.0, 400.0),
        solid("", 820.0, 292.0, 120.0, 400.0),
        solid("", 1000.0, 248.0, 110.0, 500.0),
        solid("top", 1170.0, 165.0, 600.0, 600.0),
    ];
    l.triggers = vec![
        Zone::new(Rect::new(665.0, -200.0, 40.0, 900.0), Cond::Enter, vec![A::InvertControls(true)]),
        Zone::new(Rect::new(1150.0, -200.0, 500.0, 400.0), Cond::StandOn("top"), vec![A::InvertControls(false)]),
    ];
    l
}

fn helpful_bridge() -> Level {
    let mut l = empty("The Helpful Bridge", 1300.0, vec2(70.0, 390.0), door(1120.0, 420.0));
    l.platforms = vec![
        solid("", -60.0, -400.0, 60.0, 820.0),
        ground(-400.0, 420.0, 800.0),
        ground(720.0, 420.0, 1000.0),
        solid("block", 515.0, 245.0, 90.0, 44.0),
    ];
    l.triggers = vec![Zone::new(
        Rect::new(315.0, -200.0, 45.0, 630.0),
        Cond::Enter,
        vec![A::DropPlatform { id: "block", delay: 0.0, speed: 120.0, accel: 45.0, to_y: 1100.0 }],
    )];
    l
}

fn false_salvation() -> Level {
    let mut l = empty("False Salvation", 1400.0, vec2(190.0, 390.0), door(1240.0, 420.0));
    l.platforms = vec![
        solid("", -60.0, -400.0, 60.0, 820.0),
        ground(-400.0, 420.0, 1350.0),
        ground(1050.0, 420.0, 900.0),
        solid("", 610.0, 378.0, 64.0, 42.0),
    ];
    let mut wall = spikes(1405.0, -400.0, 520.0, 830.0, Dir::Left);
    wall.id = "wall";
    wall.active = false;
    l.spikes = vec![wall];
    l.triggers = vec![Zone::new(
        Rect::new(0.0, 0.0, 0.0, 0.0),
        Cond::TouchDoor,
        vec![
            A::MoveDoor { to: vec2(30.0, 346.0), speed: 620.0 },
            A::SpawnSpikes { id: "wall", delay: 0.55, vel: vec2(-205.0, 0.0) },
        ],
    )];
    l
}

fn gravitys_betrayal() -> Level {
    let mut d = door(1420.0, 174.0);
    d.rect.y = 100.0;
    d.upside_down = true;
    let mut l = empty("Gravity's Betrayal", 1580.0, vec2(70.0, 410.0), d);
    l.platforms = vec![
        solid("", -60.0, -400.0, 60.0, 1300.0),
        solid("", -400.0, 440.0, 2400.0, 500.0),
        solid("", -400.0, -400.0, 2400.0, 500.0),
        solid("", 1530.0, -400.0, 500.0, 1300.0),
    ];
    l.spikes = vec![
        spikes(270.0, 418.0, 54.0, 22.0, Dir::Up),
        spikes(690.0, 418.0, 840.0, 22.0, Dir::Up),
        spikes(120.0, 100.0, 300.0, 22.0, Dir::Down),
        spikes(880.0, 100.0, 64.0, 22.0, Dir::Down),
        spikes(1150.0, 100.0, 64.0, 22.0, Dir::Down),
    ];
    l.triggers = vec![Zone::new(
        Rect::new(460.0, 100.0, 232.0, 345.0),
        Cond::JumpIn,
        vec![A::FlipGravity],
    )];
    l
}

fn finale(deaths: u32) -> Level {
    let mut l = empty("The Finale", 1900.0, vec2(70.0, 390.0), door(1750.0, 420.0));
    l.platforms = vec![
        solid("", -60.0, -400.0, 60.0, 820.0),
        ground(-400.0, 420.0, 2800.0),
    ];
    l.moving_hazards = vec![
        hazard(
            "deaths",
            Rect::new(1365.0, 40.0, 205.0, 46.0),
            HazardLook::HudText(format!("DEATHS: {deaths}")),
            true,
        ),
        hazard("saw", Rect::new(2250.0, 384.0, 190.0, 36.0), HazardLook::SawText("THE FINALE".into()), false),
    ];
    l.triggers = vec![Zone::new(
        Rect::new(1150.0, -200.0, 40.0, 700.0),
        Cond::Enter,
        vec![
            A::DropHudElement { id: "deaths", wobble: 0.55, accel: 2400.0, to_y: 374.0 },
            A::SlideEntity { id: "saw", path: vec![wp(1.9, -500.0, 384.0, 390.0, 0.0)] },
        ],
    )];
    l
}
