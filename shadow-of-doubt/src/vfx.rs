//! Everything you can see. All art is procedural: shapes plus a few textures generated at startup.

use macroquad::prelude::*;
use macroquad::rand::gen_range;

use crate::level::{Dir, FakeLook, HazardLook, World};
use crate::player::SIZE;

pub const VW: f32 = 960.0;
pub const VH: f32 = 540.0;

pub const FG: Color = Color::new(0.0196, 0.0196, 0.0275, 1.0); // #050507
pub const MID: Color = Color::new(0.0784, 0.0824, 0.098, 1.0); // #141519
pub const FOG: Color = Color::new(0.1647, 0.1765, 0.204, 1.0); // #2A2D34
pub const DEEP: Color = Color::new(0.0667, 0.0706, 0.0863, 1.0); // #111216

fn alpha(c: Color, a: f32) -> Color {
    Color::new(c.r, c.g, c.b, a)
}

fn gradient_texture(f: impl Fn(f32) -> f32) -> Texture2D {
    const N: u16 = 256;
    let mut px = Vec::with_capacity(N as usize * N as usize * 4);
    for y in 0..N {
        for x in 0..N {
            let p = vec2(x as f32 + 0.5, y as f32 + 0.5) / N as f32 * 2.0 - vec2(1.0, 1.0);
            let a = f(p.length()).clamp(0.0, 1.0);
            px.extend_from_slice(&[255, 255, 255, (a * 255.0) as u8]);
        }
    }
    let t = Texture2D::from_rgba8(N, N, &px);
    t.set_filter(FilterMode::Linear);
    t
}

fn smoothstep(a: f32, b: f32, x: f32) -> f32 {
    let t = ((x - a) / (b - a)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

fn hash(n: f32) -> f32 {
    ((n * 12.9898).sin() * 43758.547).rem_euclid(1.0)
}

struct Dust {
    pos: Vec2,
    vel: Vec2,
    size: f32,
    phase: f32,
    depth: f32,
}

struct Splat {
    pos: Vec2,
    vel: Vec2,
    size: f32,
    life: f32,
}

pub struct Vfx {
    glow: Texture2D,
    vignette: Texture2D,
    grain: Vec<Texture2D>,
    dust: Vec<Dust>,
    splats: Vec<Splat>,
    /// Dust kicked up by jumps and landings: position, velocity, life left.
    puffs: Vec<(Vec2, Vec2, f32)>,
    scarf: Vec<Vec2>,
    eye: Vec2,
    pub shake: f32,
    pub time: f32,
    /// Faint colour wash for the current difficulty.
    pub tint: Color,
    /// Counts down from 1 after a checkpoint is touched.
    pub cp_flash: f32,
}

impl Vfx {
    pub fn new() -> Self {
        let grain = (0..6)
            .map(|_| {
                let mut px = Vec::with_capacity(256 * 256 * 4);
                for _ in 0..256 * 256 {
                    let v = if gen_range(0, 2) == 0 { 0 } else { 255 };
                    px.extend_from_slice(&[v, v, v, gen_range(0u8, 22u8)]);
                }
                Texture2D::from_rgba8(256, 256, &px)
            })
            .collect();
        let dust = (0..110)
            .map(|_| Dust {
                pos: vec2(gen_range(0.0, VW), gen_range(0.0, VH)),
                vel: vec2(gen_range(-14.0, -3.0), gen_range(3.0, 16.0)),
                size: gen_range(0.8, 2.4),
                phase: gen_range(0.0, 6.28),
                depth: gen_range(0.05, 0.4),
            })
            .collect();
        Self {
            glow: gradient_texture(|d| (1.0 - d).max(0.0).powf(2.0)),
            vignette: gradient_texture(|d| smoothstep(0.55, 1.35, d)),
            grain,
            dust,
            splats: Vec::new(),
            puffs: Vec::new(),
            scarf: vec![Vec2::ZERO; 9],
            eye: Vec2::ZERO,
            shake: 0.0,
            tint: Color::new(0.0, 0.0, 0.0, 0.0),
            cp_flash: 0.0,
            time: 0.0,
        }
    }

    pub fn puff(&mut self, at: Vec2, n: usize, spread: f32, gravity_dir: f32) {
        for _ in 0..n {
            let v = vec2(gen_range(-spread, spread), gen_range(-55.0, -10.0) * gravity_dir);
            self.puffs.push((at, v, gen_range(0.25, 0.55)));
        }
    }

    pub fn reset_player(&mut self, w: &World) {
        self.puffs.clear();
        let c = w.player.center();
        self.scarf.iter_mut().for_each(|p| *p = c);
        self.eye = Vec2::ZERO;
    }

    pub fn splatter(&mut self, at: Vec2) {
        for _ in 0..70 {
            let ang = gen_range(0.0, std::f32::consts::TAU);
            let sp = gen_range(40.0, 430.0);
            self.splats.push(Splat {
                pos: at,
                vel: vec2(ang.cos(), ang.sin()) * sp,
                size: gen_range(2.0, 7.5),
                life: gen_range(0.35, 1.0),
            });
        }
    }

    pub fn update(&mut self, dt: f32, w: Option<&World>) {
        self.time += dt;
        self.shake = (self.shake - dt).max(0.0);
        self.cp_flash = (self.cp_flash - dt * 1.2).max(0.0);
        for (p, v, life) in &mut self.puffs {
            *p += *v * dt;
            *v *= (-4.0 * dt).exp();
            *life -= dt;
        }
        self.puffs.retain(|p| p.2 > 0.0);
        for d in &mut self.dust {
            d.pos += (d.vel + vec2((self.time + d.phase).sin() * 9.0, 0.0)) * dt;
            d.pos.x = d.pos.x.rem_euclid(VW);
            d.pos.y = d.pos.y.rem_euclid(VH);
        }
        for s in &mut self.splats {
            s.vel.y += 900.0 * dt;
            s.vel *= 1.0 - 2.0 * dt;
            s.pos += s.vel * dt;
            s.life -= dt;
        }
        self.splats.retain(|s| s.life > 0.0);

        if let Some(w) = w {
            let p = &w.player;
            let target = vec2(
                p.facing * 1.6 + (p.vel.x / 260.0) * 1.4,
                (p.vel.y / 620.0).clamp(-1.0, 1.0) * 2.4,
            );
            self.eye = self.eye.lerp(target, 1.0 - (-14.0 * dt).exp());

            let g = p.gravity_dir;
            self.scarf[0] = p.center() + vec2(-p.facing * 4.0, -3.0 * g);
            let k = 1.0 - (-28.0 * dt).exp();
            for i in 1..self.scarf.len() {
                let wave = (self.time * 7.0 - i as f32 * 0.9).sin() * 1.6;
                let want = self.scarf[i - 1] + vec2(-p.facing * 3.2, 1.8 * g + wave);
                let mut next = self.scarf[i].lerp(want, k);
                let off = next - self.scarf[i - 1];
                if off.length() > 6.0 {
                    next = self.scarf[i - 1] + off.normalize() * 6.0;
                }
                self.scarf[i] = next;
            }
        }
    }

    pub fn halo(&self, at: Vec2, radius: f32, a: f32) {
        draw_texture_ex(
            &self.glow,
            at.x - radius,
            at.y - radius,
            Color::new(0.78, 0.82, 0.9, a),
            DrawTextureParams { dest_size: Some(vec2(radius * 2.0, radius * 2.0)), ..Default::default() },
        );
    }

    /// Fog, parallax ruins and dust. Drawn in screen (virtual) space.
    pub fn background(&self, cam_x: f32) {
        draw_rectangle(0.0, 0.0, VW, VH, self.tint);
        draw_rectangle(0.0, 0.0, VW, VH, DEEP);
        draw_texture_ex(
            &self.glow,
            -VW * 0.35,
            -VH * 0.75,
            alpha(FOG, 1.0),
            DrawTextureParams { dest_size: Some(vec2(VW * 1.7, VH * 2.5)), ..Default::default() },
        );
        draw_texture_ex(
            &self.glow,
            0.0,
            -VH * 0.2,
            alpha(FOG, 0.85),
            DrawTextureParams { dest_size: Some(vec2(VW, VH * 1.4)), ..Default::default() },
        );

        for (layer, parallax, a) in [(0, 0.12, 0.38), (1, 0.28, 0.72)] {
            let c = alpha(MID, a);
            let spacing = if layer == 0 { 150.0 } else { 230.0 };
            let offset = cam_x * parallax;
            let first = (offset / spacing).floor() as i32 - 1;
            for i in first..first + (VW / spacing) as i32 + 3 {
                let seed = i as f32 + layer as f32 * 101.0;
                let x = i as f32 * spacing - offset + hash(seed) * spacing * 0.6;
                let h = 190.0 + hash(seed + 7.0) * 250.0;
                if hash(seed + 3.0) < 0.6 {
                    // Dead tree
                    let tw = 7.0 + hash(seed + 5.0) * 12.0;
                    let top = VH - h;
                    draw_triangle(vec2(x - tw, VH), vec2(x + tw, VH), vec2(x, top), c);
                    for b in 0..5 {
                        let bs = seed + b as f32 * 13.0;
                        let by = top + h * (0.12 + 0.13 * b as f32);
                        let side = if b % 2 == 0 { -1.0 } else { 1.0 };
                        let len = 35.0 + hash(bs) * 80.0;
                        let tip = vec2(x + side * len, by - 25.0 - hash(bs + 1.0) * 55.0);
                        draw_triangle(vec2(x, by), vec2(x, by + 13.0), tip, c);
                    }
                } else {
                    // Broken column
                    let cw = 38.0 + hash(seed + 9.0) * 55.0;
                    let top = VH - h * 0.75;
                    draw_rectangle(x, top, cw, VH - top, c);
                    draw_triangle(vec2(x, top), vec2(x + cw, top), vec2(x + cw * 0.3, top - 40.0), c);
                    draw_rectangle(x - 10.0, VH - 140.0, cw + 20.0, 140.0, c);
                }
            }
        }

        // Banks of mist sliding past at different speeds and depths.
        for i in 0..5 {
            let f = i as f32;
            let w = 620.0 + 90.0 * f;
            let span = VW + w;
            let x = (self.time * (6.0 + 3.0 * f) + f * 331.0 - cam_x * (0.18 + 0.07 * f)).rem_euclid(span) - w;
            let y = 250.0 + 40.0 * f + (self.time * 0.2 + f).sin() * 14.0;
            let a = 0.10 + 0.05 * ((self.time * 0.15 + f * 2.0).sin() + 1.0);
            draw_texture_ex(
                &self.glow,
                x,
                y,
                alpha(FOG, a),
                DrawTextureParams { dest_size: Some(vec2(w, 130.0 + 18.0 * f)), ..Default::default() },
            );
        }

        for d in &self.dust {
            let x = (d.pos.x - cam_x * d.depth).rem_euclid(VW);
            let a = 0.10 + 0.12 * (self.time * 0.8 + d.phase).sin().abs();
            draw_circle(x, d.pos.y, d.size, Color::new(0.75, 0.77, 0.8, a));
        }
    }

    /// The Narrator, in person: two eyes in the dark, and whatever he's about to drop.
    fn boss(&self, b: &crate::boss::Boss, player: Vec2) {
        use crate::boss::*;
        for d in &b.drops {
            if d.t < 0.0 {
                continue;
            }
            let k = (d.t / WARN).min(1.0);
            if d.t < WARN + FALL {
                let a = 0.07 + 0.13 * k + 0.05 * (self.time * 18.0).sin() * k;
                draw_rectangle(d.x - W * 0.5, -200.0, W, 620.0, Color::new(0.8, 0.83, 0.9, a * 0.8));
                let half = W * 0.5 * (0.35 + 0.65 * k);
                draw_rectangle(d.x - half, 414.0, half * 2.0, 6.0, Color::new(0.85, 0.88, 0.95, 0.5 + 0.4 * k));
            }
            if d.t > WARN {
                let r = d.rect();
                let fade = 1.0 - ((d.t - WARN - FALL) / LINGER).clamp(0.0, 1.0) * 0.5;
                let body = Color::new(0.015, 0.015, 0.02, fade);
                draw_rectangle(r.x, r.y, r.w, r.h - 14.0, body);
                for i in 0..3 {
                    let x = r.x + i as f32 * r.w / 3.0;
                    draw_triangle(vec2(x, r.bottom() - 14.0), vec2(x + r.w / 3.0, r.bottom() - 14.0), vec2(x + r.w / 6.0, r.bottom()), body);
                }
                draw_rectangle_lines(r.x, r.y, r.w, r.h - 14.0, 2.0, Color::new(0.75, 0.77, 0.8, 0.45 * fade));
            }
        }
        if b.awake <= 0.0 {
            return;
        }
        let close = (1.0 - b.beaten / 1.2).clamp(0.0, 1.0);
        let open = (b.awake / 1.0).min(1.0) * close;
        if open <= 0.01 {
            return;
        }
        let glare = b.drops.iter().any(|d| d.t > 0.0 && d.t < WARN + FALL);
        let at = vec2(player.x + 190.0, 135.0 + (self.time * 1.3).sin() * 9.0);
        self.halo(at, 330.0, 0.16 * open);
        for side in [-1.0f32, 1.0] {
            let c = at + vec2(side * 112.0, 0.0);
            let (ew, eh) = (82.0, 40.0 * open);
            draw_ellipse(c.x, c.y, ew, eh, 0.0, Color::new(0.80, 0.82, 0.86, 0.78 * open));
            let look = (player - c).normalize_or_zero();
            let p = c + vec2(look.x * 38.0, look.y * 15.0 * open);
            let iris = if glare { Color::new(0.55, 0.58, 0.66, 0.95) } else { Color::new(0.20, 0.21, 0.25, 0.95) };
            draw_ellipse(p.x, p.y, 27.0, 27.0f32.min(eh), 0.0, iris);
            draw_ellipse(p.x, p.y, 9.0, 24.0f32.min(eh), 0.0, BLACK);
            // Heavy brows, angled in.
            let (inner, outer) = (c + vec2(-side * 84.0, -eh - 12.0), c + vec2(side * 90.0, -eh - 42.0));
            draw_line(inner.x, inner.y, outer.x, outer.y, 9.0, Color::new(0.01, 0.01, 0.015, open));
        }
    }

    /// The level itself. Drawn in world space.
    pub fn world(&self, w: &World, alive: bool) {
        let l = &w.level;
        for (p, _, life) in &self.puffs {
            draw_circle(p.x, p.y, 1.5 + life * 6.0, Color::new(0.62, 0.65, 0.71, life * 0.9));
        }
        if let Some(cx) = w.checkpoint {
            let lit = if w.checkpoint_hit { 1.0 } else { 0.35 };
            let breathe = if w.checkpoint_hit { 1.0 + 0.12 * (self.time * 2.4).sin() } else { 1.0 };
            self.halo(vec2(cx + 14.0, 372.0), 130.0 * breathe + 90.0 * self.cp_flash, 0.38 * lit + 0.3 * self.cp_flash);
            if self.cp_flash > 0.0 {
                let r = 20.0 + (1.0 - self.cp_flash) * 120.0;
                draw_circle_lines(cx + 14.0, 372.0, r, 2.0, Color::new(0.82, 0.85, 0.9, self.cp_flash * 0.8));
            }
            draw_rectangle(cx, 342.0, 4.0, 78.0, FG);
            let wave = (self.time * 3.0).sin() * 3.0;
            draw_triangle(vec2(cx + 4.0, 345.0), vec2(cx + 42.0, 358.0 + wave), vec2(cx + 4.0, 373.0), Color::new(0.82, 0.85, 0.9, lit));
        }
        let pc = w.player.center();
        if let Some(b) = &l.extras.boss {
            self.boss(b, pc);
        }

        let door_c = l.door.rect.center();
        let pulse = 1.0 + (self.time * 2.0).sin() * 0.05;
        self.halo(door_c, 115.0 * pulse, 0.30);
        if alive {
            self.halo(pc, 150.0, 0.25);
        }

        for f in &l.fake_elements {
            match f.look {
                FakeLook::Sign(text) => {
                    let flicker = if hash((self.time * 9.0).floor()) < 0.07 { 0.35 } else { 1.0 };
                    self.halo(f.rect.center(), 260.0, 0.22 * flicker);
                    draw_rectangle(f.rect.x + 45.0, 120.0, 3.0, f.rect.y - 120.0, MID);
                    draw_rectangle(f.rect.right() - 48.0, 120.0, 3.0, f.rect.y - 120.0, MID);
                    draw_rectangle(f.rect.x, f.rect.y, f.rect.w, f.rect.h, MID);
                    draw_rectangle_lines(f.rect.x, f.rect.y, f.rect.w, f.rect.h, 2.0, Color::new(0.7, 0.72, 0.76, 0.5 * flicker));
                    let natural = measure_text(text, None, 48, 1.0);
                    let size = (48.0 * ((f.rect.w - 28.0) / natural.width).min(1.0)) as u16;
                    let m = measure_text(text, None, size, 1.0);
                    let baseline = f.rect.y + (f.rect.h - m.height) * 0.5 + m.offset_y;
                    draw_text(text, f.rect.x + (f.rect.w - m.width) * 0.5, baseline, size as f32, Color::new(0.93, 0.95, 1.0, 0.9 * flicker));
                }
                FakeLook::Spike => {
                    // Identical to a real spike until it is revealed as mid-ground scenery.
                    let c = Color::new(
                        FG.r + (MID.r - FG.r) * f.fade,
                        FG.g + (MID.g - FG.g) * f.fade,
                        FG.b + (MID.b - FG.b) * f.fade,
                        1.0 - 0.45 * f.fade,
                    );
                    spike_row(f.rect, Dir::Up, c);
                }
            }
        }

        door(&l.door, self.time);
        for r in &l.extras.teeth {
            // A very normal door. It opens its mouth when you get close.
            let mut d = l.door.clone();
            d.rect = *r;
            d.target = None;
            self.halo(r.center(), 115.0 * pulse, 0.30);
            door(&d, self.time);
            let near = 1.0 - (((r.center() - pc).length() - 60.0) / 110.0).clamp(0.0, 1.0);
            if near > 0.0 {
                let len = 15.0 * near;
                for i in 0..3 {
                    let x = r.x + 4.0 + i as f32 * 6.7;
                    draw_triangle(vec2(x, r.y + 22.0), vec2(x + 6.7, r.y + 22.0), vec2(x + 3.3, r.y + 22.0 + len), FG);
                    draw_triangle(vec2(x, r.bottom()), vec2(x + 6.7, r.bottom()), vec2(x + 3.3, r.bottom() - len), FG);
                }
            }
        }
        for f in &l.extras.flags {
            let r = f.rect;
            if f.boom > 0.0 {
                let t = (f.boom / 0.7).min(1.0);
                if t < 1.0 {
                    self.halo(r.center(), 120.0 + 260.0 * t, 0.9 * (1.0 - t));
                    draw_circle_lines(r.center().x, r.center().y, 230.0 * t.sqrt(), 5.0 * (1.0 - t), Color::new(0.9, 0.9, 0.9, 1.0 - t));
                }
                continue;
            }
            self.halo(r.center(), 90.0, 0.2);
            draw_rectangle(r.x, r.y, 4.0, r.h, FG);
            let wave = (self.time * 4.0).sin() * 4.0;
            let lit = f.fuse.is_some_and(|t| (t * 16.0) as i32 % 2 == 0);
            let c = if lit { Color::new(0.95, 0.95, 0.95, 1.0) } else { FG };
            draw_triangle(vec2(r.x + 4.0, r.y), vec2(r.x + 40.0, r.y + 13.0 + wave), vec2(r.x + 4.0, r.y + 27.0), c);
        }

        for s in l.spikes.iter().filter(|s| s.active) {
            if s.dir == Dir::Right {
                let teeth = 34.0;
                let edge = s.rect.right();
                draw_rectangle(s.rect.x, s.rect.y, s.rect.w - teeth, s.rect.h, FG);
                let mut y = 0.0;
                let mut i = 0.0;
                while y < 430.0 {
                    let jut = (self.time * 6.0 + i * 1.7).sin() * 5.0;
                    draw_triangle(vec2(edge - teeth, y), vec2(edge - teeth, y + 28.0), vec2(edge + jut, y + 14.0), FG);
                    y += 28.0;
                    i += 1.0;
                }
            } else if s.dir == Dir::Left {
                // A wall of thorns: teeth on the leading edge, solid darkness behind.
                let teeth = 34.0;
                draw_rectangle(s.rect.x + teeth, s.rect.y, s.rect.w - teeth, s.rect.h, FG);
                let mut y = 0.0;
                let mut i = 0.0;
                while y < 430.0 {
                    let jut = (self.time * 6.0 + i * 1.7).sin() * 5.0;
                    draw_triangle(vec2(s.rect.x + teeth, y), vec2(s.rect.x + teeth, y + 28.0), vec2(s.rect.x + jut, y + 14.0), FG);
                    y += 28.0;
                    i += 1.0;
                }
            } else {
                let mut r = s.rect;
                if s.arm_total > 0.0 {
                    // Punching out of the floor.
                    let up = 1.0 - (s.arm / s.arm_total).clamp(0.0, 1.0);
                    let h = r.h * (0.35 + 0.65 * up);
                    r.y += r.h - h;
                    r.h = h;
                }
                spike_row(r, s.dir, FG);
            }
        }

        for p in &l.platforms {
            if p.id == "deaths" {
                continue;
            }
            stone(p.rect);
        }

        for h in &l.moving_hazards {
            match &h.look {
                HazardLook::Crusher => {
                    stone(h.rect);
                    if h.motion.moving() || h.rect.bottom() > 141.0 {
                        let mut x = h.rect.x;
                        while x < h.rect.right() - 1.0 {
                            draw_triangle(vec2(x, h.rect.bottom() - 6.0), vec2(x + 32.0, h.rect.bottom() - 6.0), vec2(x + 16.0, h.rect.bottom() + 4.0), FG);
                            x += 32.0;
                        }
                    }
                }
                HazardLook::Stone => {
                    let landed = l.platforms.iter().any(|p| p.id == h.id);
                    if !landed {
                        let top = 50.0;
                        for x in [h.rect.x + 14.0, h.rect.right() - 16.0] {
                            if !h.active || h.arming > 0.0 || h.rect.y <= top + 1.0 {
                                draw_rectangle(x, top, 2.0, h.rect.y - top, FG);
                            }
                        }
                        stone(h.rect);
                    }
                }
                HazardLook::HudText(text) => {
                    let landed = l.platforms.iter().find(|p| p.id == h.id);
                    if let Some(p) = landed {
                        text_block(text, p.rect);
                    } else if h.active && h.arming <= 0.0 {
                        text_block(text, h.rect);
                    }
                }
                HazardLook::SawText(text) => {
                    if h.active && h.motion.moving() {
                        for k in 0..2 {
                            let cx = if k == 0 { h.rect.x } else { h.rect.right() };
                            saw_blade(vec2(cx, h.rect.y + h.rect.h * 0.5), 23.0, -self.time * 14.0);
                        }
                        text_block(text, h.rect);
                    }
                }
            }
        }

        if l.extras.dark {
            // Lights out: everything but the eyes and the door.
            draw_rectangle(-2000.0, -2000.0, 8000.0, 6000.0, Color::new(0.0, 0.0, 0.0, 0.975));
            self.halo(door_c, 90.0, 0.45);
            if alive {
                self.halo(pc, 58.0, 0.10);
            }
        }
        if alive {
            self.player(w);
        }
        for s in &self.splats {
            draw_circle(s.pos.x, s.pos.y, s.size * s.life.min(1.0), FG);
        }
    }

    fn player(&self, w: &World) {
        let p = &w.player;
        let g = p.gravity_dir;
        let c = p.center();

        for i in 1..self.scarf.len() {
            let t = 1.0 - i as f32 / self.scarf.len() as f32;
            let (a, b) = (self.scarf[i - 1], self.scarf[i]);
            draw_line(a.x, a.y, b.x, b.y, 2.0 + 5.0 * t, alpha(FG, 0.45 + 0.5 * t));
        }

        let up = |dy: f32| c.y - dy * g;
        let stride = if p.grounded && p.vel.x.abs() > 20.0 { (self.time * 14.0).sin() * 3.5 } else { 0.0 };
        draw_line(c.x - 3.0, up(-6.0), c.x - 3.5 + stride, up(-SIZE.y * 0.5), 4.0, FG);
        draw_line(c.x + 3.0, up(-6.0), c.x + 3.5 - stride, up(-SIZE.y * 0.5), 4.0, FG);
        draw_circle(c.x, up(-4.0), 7.0, FG);
        let head = vec2(c.x + p.facing, up(7.0));
        draw_circle(head.x, head.y, 9.5, FG);

        // Eyes. They stutter while the controls are inverted.
        let mut glow = 1.0;
        let mut jitter = Vec2::ZERO;
        if p.inverted {
            let n = hash((self.time * 11.0).floor());
            glow = if n < 0.33 { 0.15 } else { 1.0 };
            jitter = vec2(hash((self.time * 11.0).floor() + 4.0) * 2.0 - 1.0, 0.0);
        }
        let look = vec2(self.eye.x, self.eye.y) + jitter;
        for side in [-3.4, 3.4] {
            let e = head + vec2(side, -0.5 * g) + look;
            self.halo(e, 13.0, 0.5 * glow);
            draw_circle(e.x, e.y, 2.1, Color::new(1.0, 1.0, 1.0, glow));
        }
    }

    /// The edges close in, like a heartbeat. `k` is 0..1.
    pub fn dread(&self, k: f32) {
        let beat = (self.time * (1.6 + 1.6 * k) * std::f32::consts::TAU).sin().max(0.0).powi(3);
        draw_texture_ex(
            &self.vignette,
            0.0,
            0.0,
            Color::new(0.0, 0.0, 0.0, (0.25 + 0.5 * beat) * k),
            DrawTextureParams { dest_size: Some(vec2(VW, VH)), ..Default::default() },
        );
    }

    /// Vignette and film grain, over everything. Screen (virtual) space.
    pub fn overlay(&self) {
        draw_texture_ex(
            &self.vignette,
            0.0,
            0.0,
            Color::new(0.0, 0.0, 0.0, 0.88),
            DrawTextureParams { dest_size: Some(vec2(VW, VH)), ..Default::default() },
        );
        let frame = (self.time * 18.0) as usize;
        let tex = &self.grain[frame % self.grain.len()];
        let off = vec2(hash(frame as f32) * 256.0, hash(frame as f32 + 9.0) * 256.0);
        let mut y = -off.y;
        while y < VH {
            let mut x = -off.x;
            while x < VW {
                draw_texture(tex, x.floor(), y.floor(), Color::new(1.0, 1.0, 1.0, 0.55));
                x += 256.0;
            }
            y += 256.0;
        }
        let flicker = 0.015 + 0.02 * hash((self.time * 7.0).floor());
        draw_rectangle(0.0, 0.0, VW, VH, Color::new(0.0, 0.0, 0.0, flicker));
    }
}

fn stone(r: Rect) {
    draw_rectangle(r.x, r.y, r.w, r.h, FG);
}

fn spike_row(r: Rect, dir: Dir, c: Color) {
    let n = (r.w / 18.0).round().max(1.0);
    let step = r.w / n;
    let (base, tip) = if dir == Dir::Down { (r.y, r.bottom()) } else { (r.bottom(), r.y) };
    for i in 0..n as i32 {
        let x = r.x + i as f32 * step;
        let (a, b, t) = (vec2(x, base), vec2(x + step, base), vec2(x + step * 0.5, tip));
        draw_triangle(a, b, t, c);
        let edge = Color::new(0.66, 0.69, 0.76, 0.5);
        draw_line(a.x, a.y, t.x, t.y, 1.2, edge);
        draw_line(b.x, b.y, t.x, t.y, 1.2, edge);
    }
}

fn door(d: &crate::level::Door, time: f32) {
    let mut r = d.rect;
    let walking = d.target.is_some();
    if walking {
        r.y -= 16.0 + (d.walk * 22.0).sin().abs() * 5.0;
        for (i, lx) in [r.x + 12.0, r.right() - 12.0].into_iter().enumerate() {
            let swing = (d.walk * 22.0 + i as f32 * 3.14).sin() * 14.0;
            let knee = vec2(lx + swing * 0.5 + 6.0, r.bottom() + 9.0);
            let foot = vec2(lx + swing, d.rect.bottom());
            draw_line(lx, r.bottom(), knee.x, knee.y, 5.0, FG);
            draw_line(knee.x, knee.y, foot.x, foot.y, 5.0, FG);
        }
    }
    // A narrow doorway, left ajar: thin frame, a blade of light, a pointed arch.
    let glow = 0.82 + (time * 2.3).sin() * 0.08;
    let light = Color::new(0.86, 0.89, 0.94, glow);
    let arch = 17.0;
    let b = 4.0;
    let cx = r.x + r.w * 0.5;
    let (base, spring, tip, dir) = if d.upside_down {
        (r.y, r.bottom() - arch, r.bottom(), 1.0)
    } else {
        (r.bottom(), r.y + arch, r.y, -1.0)
    };
    let body = |x: f32, w: f32, c: Color| draw_rectangle(x, base.min(spring), w, (base - spring).abs(), c);
    body(r.x, r.w, FG);
    draw_triangle(vec2(r.x, spring), vec2(r.right(), spring), vec2(cx, tip), FG);
    body(r.x + b, r.w - 2.0 * b, light);
    draw_triangle(vec2(r.x + b, spring), vec2(r.right() - b, spring), vec2(cx, tip - dir * 6.0), light);
    // the door itself, swung partly open
    let far = spring - dir * 9.0;
    draw_triangle(vec2(r.x + b, base), vec2(r.x + b, spring), vec2(cx, far), FG);
    draw_triangle(vec2(r.x + b, base), vec2(cx, far), vec2(cx, base + dir * 7.0), FG);
    draw_circle(cx - 3.5, (base + spring) * 0.5, 1.6, light);
}

fn text_block(text: &str, r: Rect) {
    draw_rectangle(r.x, r.y, r.w, r.h, FG);
    let mut size = (r.h * 1.15) as u16;
    let mut m = measure_text(text, None, size, 1.0);
    if m.width > r.w - 14.0 {
        size = (size as f32 * (r.w - 14.0) / m.width) as u16;
        m = measure_text(text, None, size, 1.0);
    }
    draw_text(text, r.x + (r.w - m.width) * 0.5, r.y + (r.h - m.height) * 0.5 + m.offset_y, size as f32, Color::new(0.8, 0.82, 0.86, 0.9));
}

fn saw_blade(c: Vec2, radius: f32, rot: f32) {
    for i in 0..12 {
        let a = rot + i as f32 / 12.0 * std::f32::consts::TAU;
        let at = |ang: f32, r: f32| c + vec2(ang.cos(), ang.sin()) * r;
        draw_triangle(at(a - 0.28, radius - 5.0), at(a + 0.28, radius - 5.0), at(a + 0.22, radius + 5.0), FG);
    }
    draw_circle(c.x, c.y, radius - 4.0, FG);
    draw_circle(c.x, c.y, 4.0, MID);
}
