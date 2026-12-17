//! Player controller: fixed-timestep movement, variable jump, coyote time, jump buffering.

use macroquad::math::{vec2, Rect, Vec2};

use crate::difficulty::Rules;
use crate::level::{Platform, DT};

/// Strict AABB test. macroquad's `Rect::overlaps` counts touching edges as a hit,
/// which would make the floor you are standing on behave like a wall.
pub fn hits(a: &Rect, b: &Rect) -> bool {
    a.x < b.right() && a.right() > b.x && a.y < b.bottom() && a.bottom() > b.y
}

pub const SIZE: Vec2 = Vec2::new(18.0, 30.0);
const RUN_SPEED: f32 = 260.0;
const GROUND_ACCEL: f32 = 2600.0;
const AIR_ACCEL: f32 = 2000.0;
const GRAVITY: f32 = 1800.0;
const JUMP_SPEED: f32 = 620.0;
const JUMP_CUT: f32 = 0.45;
const MAX_FALL: f32 = 900.0;

#[derive(Clone, Copy, Debug, Default)]
pub struct Input {
    pub left: bool,
    pub right: bool,
    pub jump_held: bool,
    pub jump_pressed: bool,
    /// The F key. It does nothing good.
    pub act: bool,
}

#[derive(Clone, Debug)]
pub struct Player {
    pub pos: Vec2,
    pub vel: Vec2,
    /// +1.0 = normal, -1.0 = upside down.
    pub gravity_dir: f32,
    pub inverted: bool,
    pub grounded: bool,
    pub standing_on: Option<&'static str>,
    pub coyote: f32,
    pub buffer: f32,
    pub jumping: bool,
    pub facing: f32,
    pub coyote_time: f32,
    pub buffer_time: f32,
}

impl Player {
    pub fn new(pos: Vec2, rules: &Rules) -> Self {
        Self {
            pos,
            vel: Vec2::ZERO,
            gravity_dir: 1.0,
            inverted: false,
            grounded: false,
            standing_on: None,
            coyote: 0.0,
            buffer: 0.0,
            jumping: false,
            facing: 1.0,
            coyote_time: rules.coyote,
            buffer_time: rules.buffer,
        }
    }

    pub fn rect(&self) -> Rect {
        Rect::new(self.pos.x, self.pos.y, SIZE.x, SIZE.y)
    }

    /// Advances the player one fixed step. Returns true if a jump started this step.
    pub fn update(&mut self, input: Input, solids: &[Platform]) -> bool {
        let mut dir = (input.right as i32 - input.left as i32) as f32;
        if self.inverted {
            dir = -dir;
        }
        if dir != 0.0 {
            self.facing = dir;
        }

        let accel = if self.grounded { GROUND_ACCEL } else { AIR_ACCEL };
        let target = dir * RUN_SPEED;
        let dv = accel * DT;
        self.vel.x += (target - self.vel.x).clamp(-dv, dv);

        self.coyote = if self.grounded { self.coyote_time } else { self.coyote - DT };
        self.buffer = if input.jump_pressed { self.buffer_time } else { self.buffer - DT };

        let mut jumped = false;
        if self.buffer > 0.0 && self.coyote > 0.0 {
            self.vel.y = -JUMP_SPEED * self.gravity_dir;
            self.buffer = 0.0;
            self.coyote = 0.0;
            self.grounded = false;
            self.jumping = true;
            jumped = true;
        }

        // Variable jump height: letting go while still rising cuts the jump short.
        let rising = self.vel.y * self.gravity_dir < 0.0;
        if self.jumping && !input.jump_held && rising {
            self.vel.y *= JUMP_CUT;
            self.jumping = false;
        }
        if !rising {
            self.jumping = false;
        }

        self.vel.y += GRAVITY * self.gravity_dir * DT;
        self.vel.y = self.vel.y.clamp(-MAX_FALL, MAX_FALL);

        self.pos.x += self.vel.x * DT;
        for s in solids {
            if hits(&self.rect(), &s.rect) {
                if self.vel.x > 0.0 {
                    self.pos.x = s.rect.x - SIZE.x;
                } else if self.vel.x < 0.0 {
                    self.pos.x = s.rect.right();
                }
                self.vel.x = 0.0;
            }
        }

        self.pos.y += self.vel.y * DT;
        for s in solids {
            if hits(&self.rect(), &s.rect) {
                if self.vel.y > 0.0 {
                    self.pos.y = s.rect.y - SIZE.y;
                } else if self.vel.y < 0.0 {
                    self.pos.y = s.rect.bottom();
                }
                self.vel.y = 0.0;
            }
        }

        self.probe_ground(solids);
        jumped
    }

    fn probe_ground(&mut self, solids: &[Platform]) {
        let probe_y = if self.gravity_dir > 0.0 { self.pos.y + SIZE.y } else { self.pos.y - 2.0 };
        let probe = Rect::new(self.pos.x, probe_y, SIZE.x, 2.0);
        let falling_or_still = self.vel.y * self.gravity_dir >= 0.0;
        let ground = solids.iter().find(|s| hits(&s.rect, &probe));
        self.grounded = ground.is_some() && falling_or_still;
        self.standing_on = if self.grounded { ground.map(|s| s.id) } else { None };
    }

    pub fn center(&self) -> Vec2 {
        self.pos + vec2(SIZE.x * 0.5, SIZE.y * 0.5)
    }
}
