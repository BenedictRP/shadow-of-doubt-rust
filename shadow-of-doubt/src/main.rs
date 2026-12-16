//! SHADOW OF DOUBT - a ragebait puzzle-platformer.
//!
//! Move: A/D or Left/Right   Jump: Space/W/Up   Restart: R   Title: Esc

mod level;
mod player;
mod triggers;
mod vfx;

use level::{HazardLook, Outcome, World, DT, LEVEL_COUNT};
use macroquad::prelude::*;
use player::Input;
use vfx::{Vfx, VH, VW};

const DEATH_TIME: f32 = 0.25;
const CLEAR_TIME: f32 = 0.7;

#[derive(PartialEq)]
enum Screen {
    Title,
    Playing,
    Victory,
}

struct Game {
    screen: Screen,
    index: usize,
    world: World,
    vfx: Vfx,
    deaths: u32,
    run_time: f64,
    accumulator: f32,
    /// Latched between render frames so a tap is never lost by the fixed-step loop.
    jump_pressed: bool,
    dying: f32,
    clearing: f32,
    cam_x: f32,
    look_ahead: f32,
}

impl Game {
    fn new() -> Self {
        Self {
            screen: Screen::Title,
            index: 0,
            world: World::new(0, 0),
            vfx: Vfx::new(),
            deaths: 0,
            run_time: 0.0,
            accumulator: 0.0,
            jump_pressed: false,
            dying: 0.0,
            clearing: 0.0,
            cam_x: VW * 0.5,
            look_ahead: 0.0,
        }
    }

    fn load(&mut self, index: usize) {
        self.index = index;
        self.world = World::new(index, self.deaths);
        self.vfx.reset_player(&self.world);
        self.accumulator = 0.0;
        self.jump_pressed = false;
        self.dying = 0.0;
        self.clearing = 0.0;
        self.look_ahead = 0.0;
        self.cam_x = self.camera_goal();
    }

    fn die(&mut self) {
        self.world.outcome = Outcome::Dead;
        self.deaths += 1;
        self.dying = DEATH_TIME;
        self.vfx.shake = DEATH_TIME;
        let mut at = self.world.player.center();
        at.y = at.y.clamp(10.0, VH - 10.0);
        self.vfx.splatter(at);
    }

    fn camera_goal(&self) -> f32 {
        let max = (self.world.level.width - VW * 0.5).max(VW * 0.5);
        (self.world.player.center().x + self.look_ahead).clamp(VW * 0.5, max)
    }

    fn update(&mut self, dt: f32) {
        let start = is_key_pressed(KeyCode::Space) || is_key_pressed(KeyCode::Enter);
        match self.screen {
            Screen::Title => {
                if start {
                    self.deaths = 0;
                    self.run_time = 0.0;
                    self.load(0);
                    self.screen = Screen::Playing;
                }
            }
            Screen::Victory => {
                if start || is_key_pressed(KeyCode::Escape) {
                    self.screen = Screen::Title;
                }
            }
            Screen::Playing => self.update_playing(dt),
        }
        let w = (self.screen == Screen::Playing).then_some(&self.world);
        self.vfx.update(dt, w);
    }

    fn update_playing(&mut self, dt: f32) {
        if is_key_pressed(KeyCode::Escape) {
            self.screen = Screen::Title;
            return;
        }
        self.run_time += get_frame_time() as f64;

        if self.dying > 0.0 {
            self.dying -= dt;
            if self.dying <= 0.0 || is_key_pressed(KeyCode::R) {
                self.load(self.index);
            }
            return;
        }
        if self.clearing > 0.0 {
            self.clearing -= dt;
            if self.clearing <= 0.0 {
                if self.index + 1 == LEVEL_COUNT {
                    self.screen = Screen::Victory;
                } else {
                    self.load(self.index + 1);
                }
            }
            return;
        }
        if is_key_pressed(KeyCode::R) {
            // A manual restart is still a death. Nice try.
            self.deaths += 1;
            self.load(self.index);
            return;
        }

        let down = |keys: &[KeyCode]| keys.iter().any(|&k| is_key_down(k));
        let jump_keys = [KeyCode::Space, KeyCode::W, KeyCode::Up];
        self.jump_pressed |= jump_keys.iter().any(|&k| is_key_pressed(k));
        let held = Input {
            left: down(&[KeyCode::A, KeyCode::Left]),
            right: down(&[KeyCode::D, KeyCode::Right]),
            jump_held: down(&jump_keys),
            jump_pressed: false,
        };

        self.accumulator += dt;
        while self.accumulator >= DT {
            self.accumulator -= DT;
            let input = Input { jump_pressed: std::mem::take(&mut self.jump_pressed), ..held };
            self.world.step(input);
            match self.world.outcome {
                Outcome::Playing => {}
                Outcome::Dead => {
                    self.die();
                    break;
                }
                Outcome::Won => {
                    self.clearing = CLEAR_TIME;
                    break;
                }
            }
        }

        self.vfx.shake = self.vfx.shake.max(std::mem::take(&mut self.world.rumble));

        let p = &self.world.player;
        let wanted = (p.vel.x / 260.0) * 90.0;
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

        match self.screen {
            Screen::Title => {
                set_camera(&screen_cam);
                self.vfx.background(self.vfx.time * 18.0);
                self.vfx.overlay();
                self.draw_title();
            }
            Screen::Victory => {
                set_camera(&screen_cam);
                self.vfx.background(self.vfx.time * 18.0);
                self.vfx.overlay();
                self.draw_victory();
            }
            Screen::Playing => {
                set_camera(&screen_cam);
                self.vfx.background(self.cam_x);

                let s = self.vfx.shake.min(0.35) * 34.0;
                let t = self.vfx.time;
                let shake = vec2((t * 91.0).sin(), (t * 127.0).cos()) * s;
                set_camera(&camera(vec2(self.cam_x.round(), VH * 0.5) + shake));
                self.vfx.world(&self.world, self.dying <= 0.0);

                set_camera(&screen_cam);
                self.vfx.overlay();
                self.draw_hud();
                if self.clearing > 0.0 {
                    let a = 1.0 - (self.clearing / CLEAR_TIME);
                    draw_rectangle(0.0, 0.0, VW, VH, Color::new(0.0, 0.0, 0.0, a));
                }
            }
        }
        set_default_camera();
    }

    fn draw_hud(&self) {
        let ink = Color::new(0.78, 0.8, 0.84, 0.55);
        let deaths = format!("DEATHS: {}", self.deaths);
        let label = format!("{:02}  {}", self.index + 1, self.world.level.name.to_uppercase());
        draw_text(&label, 22.0, 54.0, 19.0, Color::new(0.78, 0.8, 0.84, 0.35));

        let torn = self.world.level.moving_hazards.iter().find(|h| matches!(h.look, HazardLook::HudText(_)));
        match torn {
            // Still in the HUD, but shaking itself loose.
            Some(h) if h.active && h.arming > 0.0 => {
                let t = 1.0 - h.arming / h.arming_total;
                let wob = vec2((t * 70.0).sin(), (t * 53.0).cos()) * 6.0 * t;
                let from = vec2(22.0, 32.0);
                let to = vec2(h.rect.x - (self.cam_x - VW * 0.5), h.rect.y + 34.0);
                let fly = ((t - 0.35) / 0.65).clamp(0.0, 1.0);
                let at = from.lerp(to, fly * fly) + wob;
                draw_text(&deaths, at.x, at.y, 24.0 + 24.0 * fly, ink);
            }
            // It has left the building.
            Some(h) if h.active || self.world.level.platforms.iter().any(|p| p.id == h.id) => {}
            _ => {
                draw_text(&deaths, 22.0, 32.0, 24.0, ink);
            }
        }
    }

    fn draw_title(&self) {
        let t = self.vfx.time;
        let ink = |a: f32| Color::new(0.88, 0.9, 0.94, a);
        centered("SHADOW OF DOUBT", 205.0, 92, ink(0.92));
        centered("everything here is exactly what it looks like", 252.0, 24, ink(0.3));
        centered("Press SPACE", 372.0, 34, ink(0.4 + 0.35 * (t * 2.2).sin()));
        centered("A/D move     SPACE jump     R restart     ESC title", 500.0, 19, ink(0.25));
        let blink = if (t % 3.7) < 0.12 { 0.0 } else { 1.0 };
        let c = vec2(VW * 0.5, 304.0);
        draw_circle(c.x, c.y, 25.0, vfx::FG);
        for x in [-9.0, 9.0] {
            draw_circle(c.x + x + (t * 0.7).sin() * 3.0, c.y - 2.0, 5.0, ink(blink));
        }
    }

    fn draw_victory(&self) {
        let ink = |a: f32| Color::new(0.88, 0.9, 0.94, a);
        let secs = self.run_time;
        let time = format!("{:02}:{:05.2}", (secs / 60.0) as u32, secs % 60.0);
        centered("YOU MADE IT OUT", 180.0, 82, ink(0.92));
        centered("(probably)", 224.0, 26, ink(0.3));
        centered(&format!("TOTAL DEATHS   {}", self.deaths), 318.0, 42, ink(0.75));
        centered(&format!("TIME   {time}"), 372.0, 42, ink(0.75));
        centered("Press SPACE to doubt again", 476.0, 26, ink(0.4 + 0.3 * (self.vfx.time * 2.2).sin()));
    }
}

fn centered(text: &str, y: f32, size: u16, color: Color) {
    let m = measure_text(text, None, size, 1.0);
    draw_text(text, (VW - m.width) * 0.5, y, size as f32, color);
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
        // Clamp so a dragged window or a hitch can't teleport the player through a trap.
        game.update(get_frame_time().min(0.05));
        game.draw();
        next_frame().await;
    }
}
