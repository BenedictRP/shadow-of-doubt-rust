//! The last level of Nightmare. The Narrator stops delegating and drops things on you himself.

use macroquad::math::Rect;

use crate::player::Player;

pub const INDEX: usize = 44;
pub const CHECKPOINT: f32 = 2300.0;
pub const START: f32 = 520.0;
pub const END: f32 = 4480.0;

pub const WARN: f32 = 0.9;
pub const FALL: f32 = 0.22;
pub const LINGER: f32 = 0.35;
pub const W: f32 = 54.0;
pub const H: f32 = 72.0;
const FLOOR: f32 = 420.0;

#[derive(Clone, Debug)]
pub struct Drop {
    pub x: f32,
    pub t: f32,
}

impl Drop {
    pub fn rect(&self) -> Rect {
        let k = ((self.t - WARN) / FALL).clamp(0.0, 1.0);
        let top = -120.0;
        Rect::new(self.x - W * 0.5, top + (FLOOR - H - top) * k * k, W, H)
    }
}

#[derive(Clone, Debug, Default)]
pub struct Boss {
    /// Seconds since he opened his eyes. Zero while he's still asleep.
    pub awake: f32,
    /// Seconds since you got past him.
    pub beaten: f32,
    pub cooldown: f32,
    pub volley: u32,
    pub drops: Vec<Drop>,
    /// A line for the narrator, drained by the game loop.
    pub line: Option<&'static str>,
    /// Set when a block lands / when he wakes, drained by the game loop for sound and shake.
    pub thud: bool,
    pub woke: bool,
}

impl Boss {
    /// Advances the fight. Returns the drop that hit the player, if one did.
    pub fn step(&mut self, p: &Player, dt: f32) -> Option<Rect> {
        for d in &mut self.drops {
            let before = d.t;
            d.t += dt;
            if before < WARN + FALL && d.t >= WARN + FALL {
                self.thud = true;
            }
        }
        self.drops.retain(|d| d.t < WARN + FALL + LINGER);
        let x = p.pos.x;
        if self.beaten > 0.0 {
            self.beaten += dt;
        } else if x >= END {
            self.beaten = dt;
            self.line = Some("...Fine. Go. It was never about the door.");
        } else if self.awake > 0.0 || x >= START {
            if self.awake == 0.0 {
                self.cooldown = 0.8;
                self.woke = true;
                self.line = Some("Hello, {}. I thought it was time we met.");
            }
            self.awake += dt;
            self.cooldown -= dt;
            if self.cooldown <= 0.0 {
                let c = p.center().x;
                let lead = p.vel.x * (WARN + FALL * 0.7);
                match self.volley % 4 {
                    // Where you're going. Where you are. Where you're going again. Then both.
                    0 | 2 => self.drops.push(Drop { x: c + lead, t: 0.0 }),
                    1 => self.drops.push(Drop { x: c, t: 0.0 }),
                    _ => {
                        self.drops.push(Drop { x: c, t: 0.0 });
                        self.drops.push(Drop { x: c + 190.0, t: -0.25 });
                    }
                }
                self.volley += 1;
                self.cooldown = if x < CHECKPOINT { 1.75 } else { 1.4 };
            }
        }
        let body = p.rect();
        self.drops
            .iter()
            .filter(|d| d.t > WARN + FALL * 0.35)
            .map(|d| d.rect())
            .find(|r| crate::player::hits(&Rect::new(r.x + 6.0, r.y + 4.0, r.w - 12.0, r.h - 4.0), &body))
    }
}
