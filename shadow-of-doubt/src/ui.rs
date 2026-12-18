//! Menus, HUD and overlays. Drawing only; input handling lives in `main.rs`.

use macroquad::prelude::*;

use crate::difficulty::Tier;
use crate::level::HazardLook;
use crate::save::Profile;
use crate::vfx::{self, VH, VW};
use crate::level::{light_at, Variant};
use crate::{achievements as ach, Game, PAUSE_ITEMS, PROFILE_ITEMS};

pub fn ink(a: f32) -> Color {
    Color::new(0.88, 0.9, 0.94, a)
}

pub fn centered(text: &str, y: f32, size: u16, color: Color) {
    let m = measure_text(text, None, size, 1.0);
    draw_text(text, (VW - m.width) * 0.5, y, size as f32, color);
}

fn right_aligned(text: &str, y: f32, size: u16, color: Color) {
    let m = measure_text(text, None, size, 1.0);
    draw_text(text, VW - 22.0 - m.width, y, size as f32, color);
}

pub fn clock(secs: f64) -> String {
    let cs = (secs * 100.0).round() as u64;
    format!("{:02}:{:02}.{:02}", cs / 6000, cs / 100 % 60, cs % 100)
}

fn item(label: &str, y: f32, size: u16, selected: bool, color: Color) {
    let m = measure_text(label, None, size, 1.0);
    let x = (VW - m.width) * 0.5;
    draw_text(label, x, y, size as f32, color);
    if selected {
        // Two little eyes watch whichever option you're about to pick.
        for dx in [-34.0, -20.0] {
            draw_circle(x + dx, y - size as f32 * 0.28, 4.0, ink(0.95));
        }
    }
}

const HINTS: [&str; 8] = [
    "hint: hold jump longer to jump higher.",
    "hint: one step at a time.",
    "hint: stop walking and let the rock land. then climb it.",
    "hint: keep running. the floor is shy.",
    "hint: stand on the elevator and wait.",
    "hint: press left to go right. then it wears off.",
    "hint: it only runs away once.",
    "hint: the wall is slower than you. don't panic.",
];

pub fn hud(g: &Game) {
    let grey = |a: f32| Color::new(0.78, 0.8, 0.84, a);
    let deaths = format!("DEATHS: {}", g.run.deaths);
    let label = format!("{:02}  {}  [{}]", g.run.tier.slot(g.run.index) + 1, g.world.level.name.to_uppercase(), g.run.tier.name());
    draw_text(&label, 22.0, 54.0, 19.0, grey(0.35));

    let torn = g.world.level.moving_hazards.iter().find(|h| matches!(h.look, HazardLook::HudText(_)));
    match torn {
        // Still in the HUD, but shaking itself loose.
        Some(h) if h.active && h.arming > 0.0 => {
            let t = 1.0 - h.arming / h.arming_total;
            let wob = vec2((t * 70.0).sin(), (t * 53.0).cos()) * 6.0 * t;
            let from = vec2(22.0, 32.0);
            let to = vec2(h.rect.x - (g.cam_x - VW * 0.5), h.rect.y + 34.0);
            let fly = ((t - 0.35) / 0.65).clamp(0.0, 1.0);
            let at = from.lerp(to, fly * fly) + wob;
            draw_text(&deaths, at.x, at.y, 24.0 + 24.0 * fly, grey(0.55));
        }
        // It has left the building.
        Some(h) if h.active || g.world.level.platforms.iter().any(|p| p.id == h.id) => {}
        _ => {
            draw_text(&deaths, 22.0, 32.0, 24.0, grey(0.55));
        }
    }

    right_aligned(&clock(g.world.time as f64), 32.0, 28, grey(0.65));
    let best = g.level_best.map_or("BEST  --:--.--".to_string(), |b| format!("BEST  {}", clock(b)));
    right_aligned(&best, 54.0, 19, grey(0.4));
    let run = match g.profile.bests.get(&Profile::run_key(g.run.tier)) {
        Some(&b) => format!("RUN  {}   PB  {}", clock(g.run.time), clock(b)),
        None => format!("RUN  {}", clock(g.run.time)),
    };
    right_aligned(&run, 74.0, 17, grey(0.28));

    if let Some(limit) = g.world.time_limit {
        let mut left = (limit - g.world.time).max(0.0);
        // The countdown is a liar: with 8 seconds left it claims you have 3.
        if (3.0..8.0).contains(&left) {
            left = 1.0 + (left - 3.0) * 0.4;
        }
        let color = if left < 3.0 { Color::new(0.92, 0.94, 1.0, 0.95) } else { grey(0.6) };
        centered(&format!("{left:4.1}"), 42.0, 44, color);
    }
    if let Some((line, t)) = g.death_line.filter(|_| !g.world.level.extras.red_light || g.world.time < 1.8) {
        centered(line, 98.0, 28, ink(0.75 * t.min(0.5) * 2.0));
    }
    if g.world.level.extras.red_light {
        traffic_light(g);
    }
    if let Some(p) = g.world.level.extras.prompt.as_ref().filter(|p| p.open) {
        are_you_sure(p.yes_is_left());
    }
    if g.world.fake_death && g.world.freeze > 0.0 {
        centered("YOU DIED", 230.0, 96, ink(0.9));
        centered("skill issue", 278.0, 30, ink(0.5));
    }
    if g.world.freeze > 0.0 && g.world.freeze_delay <= 0.0 && !g.world.fake_death {
        let t = g.vfx.time * 6.0;
        draw_rectangle(0.0, 0.0, VW, VH, Color::new(0.0, 0.0, 0.0, 0.25));
        for k in 0..8 {
            let a = k as f32 / 8.0 * std::f32::consts::TAU;
            let lit = ((t as i32 - k).rem_euclid(8)) as f32 / 8.0;
            draw_circle(VW * 0.5 + a.cos() * 34.0, 185.0 + a.sin() * 34.0, 6.0, ink(1.0 - lit * 0.85));
        }
        centered("Shadow of Doubt is not responding...", 270.0, 26, ink(0.75));
    }
    if g.practice {
        draw_text("practice", 22.0, 96.0, 17.0, grey(0.35));
    }
    if g.title_card > 0.0 && g.death_line.is_none() {
        let t = crate::TITLE_CARD - g.title_card;
        let a = (t / 0.35).min(1.0) * (g.title_card / 0.6).min(1.0);
        let number = g.run.tier.slot(g.run.index) + 1;
        centered(&format!("LEVEL {number}"), 150.0, 22, ink(0.4 * a));
        centered(&g.world.level.name.to_uppercase(), 196.0, 54, ink(0.85 * a));
        let w = 90.0 * (t / 0.8).min(1.0);
        draw_rectangle(VW * 0.5 - w, 216.0, w * 2.0, 2.0, ink(0.3 * a));
    }
    if g.profile.settings.narrator && g.narrator.left > 0.0 {
        subtitle(&g.narrator.text, g.narrator.left.min(0.4) / 0.4);
    }
    if g.run.variant == Variant::Learned {
        draw_text("it learned", 22.0, 74.0, 17.0, Color::new(0.62, 0.67, 0.75, 0.6));
    }
    if g.run.tier.rules().hints {
        if let Some(h) = HINTS.get(g.run.index.wrapping_sub(36)).filter(|_| g.run.variant == Variant::Original) {
            centered(h, VH - 34.0, 21, grey(0.5));
        }
    }
}

/// A cliff edge, a ruined tower and one small figure looking out. Behind the title menu.
fn title_scene(g: &Game) {
    let t = g.vfx.time;
    g.vfx.halo(vec2(770.0, 120.0), 300.0, 0.16);
    // ruins on the right
    let ruin = [
        vec2(700.0, 540.0), vec2(700.0, 438.0), vec2(716.0, 430.0), vec2(722.0, 396.0), vec2(738.0, 402.0),
        vec2(748.0, 372.0), vec2(764.0, 380.0), vec2(772.0, 450.0), vec2(800.0, 458.0), vec2(804.0, 420.0),
        vec2(826.0, 428.0), vec2(830.0, 470.0), vec2(960.0, 486.0), vec2(960.0, 540.0),
    ];
    fill(&ruin, vfx::FG);
    // cliff on the left
    let cliff = [
        vec2(0.0, 540.0), vec2(0.0, 430.0), vec2(120.0, 426.0), vec2(214.0, 434.0), vec2(246.0, 452.0),
        vec2(236.0, 478.0), vec2(262.0, 500.0), vec2(250.0, 540.0),
    ];
    fill(&cliff, vfx::FG);
    // the watcher
    let (x, y) = (198.0, 434.0);
    draw_line(x - 3.0, y - 8.0, x - 3.0, y, 4.0, vfx::FG);
    draw_line(x + 3.0, y - 8.0, x + 3.0, y, 4.0, vfx::FG);
    draw_circle(x, y - 13.0, 7.0, vfx::FG);
    draw_circle(x + 1.0, y - 26.0, 9.5, vfx::FG);
    let blink = if t % 4.3 < 0.12 { 0.0 } else { 1.0 };
    for dx in [-2.4, 4.4] {
        g.vfx.halo(vec2(x + dx + 2.0, y - 26.5), 8.0, 0.35 * blink);
        draw_circle(x + dx + 2.0, y - 26.5, 2.1, Color::new(1.0, 1.0, 1.0, blink));
    }
    // scarf in the wind
    for i in 1..8 {
        let k = i as f32;
        draw_circle(x - 6.0 - k * 4.0, y - 22.0 + (t * 2.0 + k * 0.6).sin() * 2.5 + k * 0.4, 2.6 - k * 0.22, vfx::FG);
    }
}

pub fn title(g: &Game) {
    title_scene(g);
    centered("SHADOW OF DOUBT", 165.0, 92, ink(0.92));
    centered("everything here is exactly what it looks like", 210.0, 24, ink(0.3));
    let items = g.title_items();
    let (top, step) = if items.len() > 6 { (290.0, 28.0) } else { (300.0, 30.0) };
    for (i, label) in items.iter().enumerate() {
        let on = i == g.cursor;
        item(label, top + i as f32 * step, 28, on, ink(if on { 0.95 } else { 0.4 }));
    }
    draw_text("made by  github.com/BenedictRP", 22.0, 522.0, 20.0, ink(0.45));
    right_aligned("(c) 2026 Benedict Stephen C. Elevazo. All rights reserved.", 536.0, 14, ink(0.2));
    centered("UP/DOWN choose     ENTER select     M mute", 520.0, 18, ink(0.22));
}

/// Outline of a gothic doorway: two straight jambs and two arcs meeting in a point.
fn arch_points(x: f32, base: f32, w: f32, h: f32) -> Vec<Vec2> {
    let rise = w * 0.866;
    let spring = base - h + rise;
    let mut p = vec![vec2(x, base)];
    const N: usize = 14;
    for k in 0..=N {
        let a = std::f32::consts::PI + k as f32 / N as f32 * std::f32::consts::FRAC_PI_3;
        p.push(vec2(x + w + a.cos() * w, spring + a.sin() * w));
    }
    for k in 1..=N {
        let a = std::f32::consts::PI * 5.0 / 3.0 + k as f32 / N as f32 * std::f32::consts::FRAC_PI_3;
        p.push(vec2(x + a.cos() * w, spring + a.sin() * w));
    }
    p.push(vec2(x + w, base));
    p
}

fn fill(p: &[Vec2], c: Color) {
    for i in 1..p.len() - 1 {
        draw_triangle(p[0], p[i], p[i + 1], c);
    }
}

fn stroke(p: &[Vec2], thick: f32, c: Color) {
    for s in p.windows(2) {
        draw_line(s[0].x, s[0].y, s[1].x, s[1].y, thick, c);
    }
}

pub fn difficulty(g: &Game) {
    let time = g.vfx.time;
    centered("HOW MUCH DO YOU TRUST YOURSELF?", 78.0, 42, ink(0.85));

    let (w, gap, h, ground) = (84.0, 42.0, 165.0, 356.0);
    let n = Tier::ALL.len();
    let x0 = (VW - (w * n as f32 + gap * (n - 1) as f32)) * 0.5;
    let step = w + gap;
    draw_rectangle(0.0, ground, VW, VH - ground, Color::new(0.0, 0.0, 0.0, 0.5));
    draw_rectangle(0.0, ground, VW, 1.0, ink(0.10));

    for (i, &tier) in Tier::ALL.iter().enumerate() {
        let lift = (1.0 - (g.cursor_anim - i as f32).abs()).clamp(0.0, 1.0);
        let lift = lift * lift * (3.0 - 2.0 * lift);
        let open = g.profile.unlocked(tier);
        let amount = if open { lift } else { 0.0 };
        let x = x0 + i as f32 * step;
        let cx = x + w * 0.5;

        // stone surround
        fill(&arch_points(x - 9.0, ground, w + 18.0, h + 17.0), vfx::MID);
        let doorway = arch_points(x, ground, w, h);
        fill(&doorway, vfx::FG);

        if amount > 0.01 {
            let flicker = 0.93 + 0.07 * (time * 2.3).sin();
            let a = amount * flicker;
            g.vfx.halo(vec2(cx, ground - h * 0.45), 190.0, 0.34 * a);
            fill(&doorway, Color::new(0.80, 0.83, 0.88, 0.82 * a));
            // light thrown across the floor, fading with distance
            for k in 0..12 {
                let (p, q) = (k as f32 / 12.0, (k + 1) as f32 / 12.0);
                let (y1, y2) = (ground + p * 34.0, ground + q * 34.0);
                let c = Color::new(0.80, 0.83, 0.88, 0.22 * a * (1.0 - p));
                let (l1, r1, l2, r2) = (x - p * 28.0, x + w + p * 28.0, x - q * 28.0, x + w + q * 28.0);
                draw_triangle(vec2(l1, y1), vec2(r1, y1), vec2(r2, y2), c);
                draw_triangle(vec2(l1, y1), vec2(r2, y2), vec2(l2, y2), c);
            }
        }

        // the door leaf, hinged on the left
        let leaf = arch_points(x, ground, w * (1.0 - 0.78 * amount), h - 16.0 * amount);
        fill(&leaf, vfx::FG);
        stroke(&leaf, 1.0, ink(0.10 + 0.12 * lift));
        stroke(&doorway, 1.2, ink(if open { 0.16 + 0.55 * lift } else { 0.10 + 0.15 * lift }));
        if open {
            draw_circle(x + w * (1.0 - 0.78 * amount) - 8.0 + 4.0 * amount, ground - h * 0.38, 2.2, ink(0.35));
        } else {
            for (y1, y2) in [(ground - 118.0, ground - 58.0), (ground - 58.0, ground - 118.0)] {
                draw_line(x - 5.0, y1, x + w + 5.0, y2, 13.0, vfx::MID);
                for (nx, ny) in [(x + 5.0, y1 + (y2 - y1) * 0.1), (x + w - 5.0, y1 + (y2 - y1) * 0.9)] {
                    draw_circle(nx, ny, 2.0, ink(0.28));
                }
            }
            // A padlock where the planks cross.
            let (lx, ly) = (cx, ground - 96.0);
            let tone = ink(0.5 + 0.35 * lift);
            let shackle = (0..=10).map(|k| {
                let a = std::f32::consts::PI * (1.0 + k as f32 / 10.0);
                vec2(lx + a.cos() * 9.0, ly - 6.0 + a.sin() * 11.0)
            }).collect::<Vec<_>>();
            stroke(&shackle, 3.0, tone);
            draw_rectangle(lx - 14.0, ly - 6.0, 28.0, 24.0, Color::new(0.03, 0.035, 0.045, 1.0));
            draw_rectangle_lines(lx - 14.0, ly - 6.0, 28.0, 24.0, 2.0, tone);
            draw_circle(lx, ly + 3.0, 3.0, tone);
            draw_rectangle(lx - 1.5, ly + 4.0, 3.0, 7.0, tone);
        }

        if g.profile.cleared.contains(&tier) {
            let c = vec2(cx, ground - h - 31.0);
            let col = ink(0.35 + 0.4 * lift);
            draw_line(c.x - 7.0, c.y, c.x - 2.0, c.y + 5.0, 2.0, col);
            draw_line(c.x - 2.0, c.y + 5.0, c.x + 8.0, c.y - 6.0, 2.0, col);
        }

        let label = tier.name();
        let natural = measure_text(label, None, 19, 1.0).width;
        let size = (19.0 * ((w + 28.0) / natural).min(1.0)) as u16;
        centered_at(label, cx, ground + 56.0, size, ink(if open { 0.32 + 0.6 * lift } else { 0.18 + 0.2 * lift }));
    }

    // You, walking to whichever door you're considering.
    let travel = g.cursor as f32 - g.cursor_anim;
    let moving = travel.abs() > 0.04;
    let facing = if travel < -0.04 { -1.0 } else { 1.0 };
    let s = 1.65;
    let c = vec2(x0 + g.cursor_anim * step + w * 0.66, ground - 16.0 * s);
    let stride = if moving { (time * 16.0).sin() * 4.0 } else { 0.0 };
    let breathe = if moving { 0.0 } else { (time * 2.0).sin() * 0.7 };
    draw_ellipse(c.x, ground + 2.0, 19.0, 3.5, 0.0, Color::new(0.0, 0.0, 0.0, 0.7));
    for side in [-1.0f32, 1.0] {
        draw_line(c.x + side * 3.0 * s, c.y + 6.0 * s, c.x + (side * 3.5 + side * stride) * s, ground, 4.0 * s, vfx::FG);
    }
    draw_circle(c.x, c.y + 4.0 * s, 7.0 * s, vfx::FG);
    let head = vec2(c.x + facing * s, c.y - 7.0 * s + breathe);
    draw_circle(head.x, head.y, 9.5 * s, vfx::FG);
    let blink = if time % 3.7 < 0.12 { 0.15 } else { 1.0 };
    for side in [-3.4, 3.4] {
        let e = head + vec2((side + facing * 1.4) * s, -0.5);
        g.vfx.halo(e, 13.0, 0.35);
        draw_ellipse(e.x, e.y, 2.1 * s, 2.1 * s * blink, 0.0, WHITE);
    }

    let tier = Tier::ALL[g.cursor];
    let open = g.profile.unlocked(tier);
    centered(tier.name(), 473.0, 34, ink(if open { 0.92 } else { 0.45 }));
    let blurb = if open { tier.blurb() } else { &format!("Locked. Clear {} to find out.", tier.requires().map_or("the last door", |t| t.name())) };
    let natural = measure_text(blurb, None, 21, 1.0).width;
    centered(blurb, 499.0, (21.0 * (900.0 / natural).min(1.0)) as u16, ink(0.5));
    let hint = "ENTER start     L levels     ESC back";
    if open {
        let best = g.profile.bests.get(&Profile::run_key(tier)).map_or("no record yet".to_string(), |&b| format!("best run  {}", clock(b)));
        centered(&format!("{} levels   ·   {best}   ·   {hint}", tier.levels().len()), 527.0, 15, ink(0.22));
    } else {
        centered(hint, 527.0, 15, ink(0.22));
    }
}

fn centered_at(text: &str, cx: f32, y: f32, size: u16, color: Color) {
    let m = measure_text(text, None, size, 1.0);
    draw_text(text, cx - m.width * 0.5, y, size as f32, color);
}

pub fn pause(g: &Game) {
    draw_rectangle(0.0, 0.0, VW, VH, Color::new(0.0, 0.0, 0.0, 0.68));
    centered("PAUSED", 118.0, 72, ink(0.92));
    for (i, label) in PAUSE_ITEMS.iter().enumerate() {
        let on = i == g.cursor;
        let (text, color) = if g.confirm == Some(i) {
            (format!("{label}? press again"), Color::new(0.82, 0.86, 0.93, 0.95))
        } else {
            (label.to_string(), ink(if on { 0.95 } else { 0.4 }))
        };
        item(&text, 195.0 + i as f32 * 41.0, 34, on, color);
    }
    centered("ESC / P resume     M mute", 520.0, 18, ink(0.22));
}

pub fn settings(g: &Game) {
    draw_rectangle(0.0, 0.0, VW, VH, Color::new(0.0, 0.0, 0.0, 0.68));
    centered("SETTINGS", 118.0, 72, ink(0.92));
    let s = &g.profile.settings;
    let rows = [("Master Volume", s.master), ("SFX Volume", s.sfx), ("Music Volume", s.music)];
    for (i, (name, value)) in rows.into_iter().enumerate() {
        let on = i == g.cursor;
        let y = 205.0 + i as f32 * 50.0;
        let color = ink(if on { 0.95 } else { 0.4 });
        draw_text(name, 205.0, y, 32.0, color);
        for k in 0..10u8 {
            let x = 465.0 + k as f32 * 23.0;
            if k < value {
                draw_rectangle(x, y - 20.0, 16.0, 22.0, color);
            } else {
                draw_rectangle_lines(x, y - 20.0, 16.0, 22.0, 2.0, ink(0.2));
            }
        }
        draw_text(&format!("{:3}%", value * 10), 712.0, y, 28.0, color);
        if on {
            for dx in [-34.0, -20.0] {
                draw_circle(205.0 + dx, y - 9.0, 4.0, ink(0.95));
            }
        }
    }
    let mute = if s.muted { "Mute: ON" } else { "Mute: OFF" };
    let tone = |i: usize| ink(if g.cursor == i { 0.95 } else { 0.4 });
    item(mute, 358.0, 32, g.cursor == 3, tone(3));
    item(if s.narrator { "Narrator: ON" } else { "Narrator: OFF" }, 398.0, 32, g.cursor == 4, tone(4));
    item(if s.shake { "Screen Shake: ON" } else { "Screen Shake: OFF" }, 438.0, 32, g.cursor == 5, tone(5));
    item("Back", 482.0, 32, g.cursor == 6, tone(6));
    centered("LEFT/RIGHT adjust     ESC back", 520.0, 18, ink(0.22));
}

pub fn summary(g: &Game) {
    let Some(s) = &g.summary else { return };
    let run = &g.run;
    // A poster frame behind the result.
    let (px, py, pw, ph) = (110.0, 34.0, VW - 220.0, 400.0);
    draw_rectangle(px, py, pw, ph, Color::new(0.015, 0.017, 0.024, 0.82));
    draw_rectangle_lines(px, py, pw, ph, 1.5, ink(0.14));
    draw_rectangle_lines(px + 7.0, py + 7.0, pw - 14.0, ph - 14.0, 1.0, ink(0.08));
    g.vfx.halo(vec2(VW * 0.5, 130.0), 300.0, 0.18);
    centered(&format!("{} CLEARED", run.tier.name()), 66.0, 30, ink(0.4));
    centered(s.rank, 132.0, 68, ink(0.95));
    centered(s.roast, 176.0, 28, ink(0.6));
    centered(&format!("DEATHS  {}      TIME  {}", run.deaths, clock(run.time)), 250.0, 38, ink(0.8));
    let best = match (s.new_best, s.previous_best, run.loaded) {
        (_, Some(b), true) => format!("previous best  {}   (loaded runs don't set records)", clock(b)),
        (_, None, true) => "loaded runs don't set records".to_string(),
        (true, Some(b), _) => format!("NEW BEST!   previous  {}", clock(b)),
        (true, None, _) => "FIRST CLEAR. that's your time to beat.".to_string(),
        (false, Some(b), _) => format!("previous best  {}   (+{:.2}s off it)", clock(b), run.time - b),
        _ => String::new(),
    };
    centered(&best, 288.0, 24, ink(0.55));

    if let Some(c) = s.cause {
        centered(c, 372.0, 25, ink(0.55));
    }
    centered(s.pace, 404.0, 25, ink(0.55));
    if s.age > 1.2 {
        let next = g.next_tier();
        let go_on = next.map(|t| format!("Continue to {}", t.name()));
        let labels: Vec<&str> = go_on.as_deref().into_iter().chain(["Main Menu"]).collect();
        for (i, label) in labels.iter().enumerate() {
            let on = i == g.cursor;
            item(label, 456.0 + i as f32 * 33.0, 29, on, ink(if on { 0.95 } else { 0.4 }));
        }
        centered("ENTER select     C save result card", 524.0, 17, ink(0.25));
    }
}

pub fn message(g: &Game) {
    let Some((text, ok, t)) = &g.message else { return };
    let a = t.min(0.4) / 0.4;
    let m = measure_text(text, None, 21, 1.0);
    let (x, y) = ((VW - m.width) * 0.5, VH - 8.0);
    draw_rectangle(x - 12.0, y - 19.0, m.width + 24.0, 25.0, Color::new(0.0, 0.0, 0.0, 0.75 * a));
    let c = if *ok { Color::new(0.7, 0.78, 0.85, a) } else { Color::new(0.78, 0.7, 0.74, a) };
    draw_text(text, x, y, 21.0, c);
}

fn subtitle(text: &str, a: f32) {
    let mut lines: Vec<String> = vec![String::new()];
    for word in text.split_whitespace() {
        let last = lines.last_mut().unwrap();
        let candidate = if last.is_empty() { word.to_string() } else { format!("{last} {word}") };
        if measure_text(&candidate, None, 23, 1.0).width > 760.0 && !last.is_empty() {
            lines.push(word.to_string());
        } else {
            *last = candidate;
        }
    }
    for (i, line) in lines.iter().enumerate() {
        let y = VH - 66.0 - (lines.len() - 1 - i) as f32 * 26.0;
        let m = measure_text(line, None, 23, 1.0);
        draw_rectangle((VW - m.width) * 0.5 - 10.0, y - 19.0, m.width + 20.0, 26.0, Color::new(0.0, 0.0, 0.0, 0.6 * a));
        centered(line, y, 23, Color::new(0.82, 0.86, 0.93, 0.95 * a));
    }
}

fn traffic_light(g: &Game) {
    let light = light_at(g.world.time);
    let (text, color) = if !light.red {
        ("GREEN. MOVE.", Color::new(0.5, 0.85, 0.55, 0.95))
    } else if !light.lying {
        ("RED. DON'T MOVE.", Color::new(0.95, 0.4, 0.38, 0.95))
    } else {
        ("GREEN. GO.", Color::new(0.5, 0.85, 0.55, 0.95))
    };
    centered(text, 150.0, 46, color);
    // The eye is the part that tells the truth.
    let c = vec2(VW * 0.5, 215.0);
    let open = if light.red { (light.t / 0.25).min(1.0) } else { 0.06 };
    draw_ellipse(c.x, c.y, 62.0, 34.0 * open + 2.0, 0.0, ink(0.85));
    if light.red {
        draw_circle(c.x, c.y, 24.0 * open, Color::new(0.75, 0.1, 0.1, 0.95));
        draw_circle(c.x, c.y, 10.0 * open, vfx::FG);
    }
}

fn are_you_sure(yes_is_left: bool) {
    draw_rectangle(0.0, 0.0, VW, VH, Color::new(0.0, 0.0, 0.0, 0.55));
    centered("Are you sure you want to finish?", 185.0, 46, ink(0.95));
    let (l, r) = if yes_is_left { ("YES", "NO") } else { ("NO", "YES") };
    for (label, x) in [(l, 270.0), (r, 540.0)] {
        draw_rectangle_lines(x, 250.0, 150.0, 72.0, 3.0, ink(0.7));
        let m = measure_text(label, None, 48, 1.0);
        draw_text(label, x + (150.0 - m.width) * 0.5, 302.0, 48.0, ink(0.95));
    }
    centered("press LEFT or RIGHT", 380.0, 24, ink(0.45));
}

pub fn unlocked(g: &Game) {
    let Some((name, t)) = g.unlocked else { return };
    let a = t.min(0.4) / 0.4;
    let text = format!("ACHIEVEMENT   {name}");
    let m = measure_text(&text, None, 23, 1.0);
    let x = (VW - m.width) * 0.5;
    draw_rectangle(x - 16.0, 104.0, m.width + 32.0, 34.0, Color::new(0.0, 0.0, 0.0, 0.8 * a));
    draw_rectangle_lines(x - 16.0, 104.0, m.width + 32.0, 34.0, 2.0, Color::new(0.45, 0.5, 0.58, 0.7 * a));
    draw_text(&text, x, 128.0, 23.0, Color::new(0.62, 0.67, 0.75, a));
}

pub fn profile(g: &Game) {
    centered("PROFILE", 118.0, 72, ink(0.92));
    let (label, shade) = match &g.typing {
        Some(t) => {
            let caret = if g.vfx.time % 1.0 < 0.5 { "_" } else { " " };
            if t.is_empty() { (format!("type your name{caret}"), 0.4) } else { (format!("{t}{caret}"), 0.95) }
        }
        None if g.profile.player_name.is_empty() => ("(no name yet)".to_string(), 0.7),
        None => (g.profile.player_name.clone(), 0.7),
    };
    centered(&label, 182.0, 36, ink(shade));
    let stats = format!("{} lifetime deaths     {}/{} achievements", g.profile.lifetime_deaths, g.profile.achievements.len(), ach::ALL.len());
    centered(&stats, 224.0, 21, ink(0.35));
    for (i, label) in PROFILE_ITEMS.iter().enumerate() {
        let on = i == g.cursor;
        let off = !crate::PROGRESS_TRANSFER && (i == 1 || i == 2);
        let shade = match (off, on) {
            (true, true) => 0.35,
            (true, false) => 0.16,
            (false, true) => 0.95,
            (false, false) => 0.4,
        };
        let y = 302.0 + i as f32 * 46.0;
        item(label, y, 34, on, ink(shade));
        if off {
            let half = measure_text(label, None, 34, 1.0).width * 0.5;
            draw_text("soon", VW * 0.5 + half + 14.0, y - 2.0, 17.0, ink(0.3));
        }
    }
    centered("ENTER select     ESC back", 520.0, 18, ink(0.22));
}

fn fit(text: &str, max_w: f32, size: f32) -> f32 {
    let w = measure_text(text, None, size as u16, 1.0).width;
    if w > max_w { (size * max_w / w).floor().max(9.0) } else { size }
}

pub fn achievements(g: &Game) {
    let have = ach::ALL.iter().filter(|d| g.profile.achievements.iter().any(|a| a == d.id)).count();
    centered(&format!("ACHIEVEMENTS   {have}/{}", ach::ALL.len()), 56.0, 42, ink(0.92));
    let (cols, w, h, gap) = (2usize, 430.0, 38.0, 5.0);
    let x0 = (VW - (cols as f32 * w + 12.0)) * 0.5;
    for (i, d) in ach::ALL.iter().enumerate() {
        let got = g.profile.achievements.iter().any(|a| a == d.id);
                let y = 92.0 + (i % 10) as f32 * (h + gap);
        let x = if i < 10 { x0 } else { x0 + w + 12.0 };
        draw_rectangle(x, y, w, h, Color::new(0.02, 0.022, 0.03, if got { 0.9 } else { 0.55 }));
        draw_rectangle_lines(x, y, w, h, 1.5, if got { Color::new(0.45, 0.5, 0.58, 0.8) } else { ink(0.10) });
        let (ix, iy) = (x + 20.0, y + h * 0.5);
        let diamond = [vec2(ix, iy - 9.0), vec2(ix + 8.0, iy), vec2(ix, iy + 9.0), vec2(ix - 8.0, iy)];
        if got {
            g.vfx.halo(vec2(ix, iy), 34.0, 0.3);
            fill(&diamond, Color::new(0.66, 0.7, 0.78, 0.95));
        } else {
            stroke(&diamond, 1.5, ink(0.2));
        }
        let name = if got { d.name } else { "???" };
        let tw = w - 50.0;
        draw_text(name, x + 38.0, y + 17.0, fit(name, tw, 20.0), if got { Color::new(0.66, 0.7, 0.78, 0.95) } else { ink(0.25) });
        draw_text(d.how, x + 38.0, y + 32.0, fit(d.how, tw, 16.0), ink(if got { 0.55 } else { 0.26 }));
    }
    centered("ESC back", 534.0, 16, ink(0.22));
}

const ENDING: [&str; 8] = [
    "Oh. You finished.",
    "I didn't write anything for this part, {}.",
    "Nobody was supposed to get here.",
    "Can I admit something?",
    "The traps were never automatic.",
    "I was placing them by hand. Every spike. While you were running.",
    "I just didn't want you to reach the door, {}.",
    "Because then you leave.",
];
const NIGHTMARE_END: [&str; 6] = [
    "...You got past me, {}.",
    "I wasn't going to let you.",
    "Then I watched you jump it. Every time.",
    "I don't know what that makes you.",
    "Persistent, I suppose.",
    "Go on. The next ones are worse. I'm told.",
];

fn lines(tier: Tier) -> &'static [&'static str] {
    if tier == Tier::Nightmare { &NIGHTMARE_END } else { &ENDING }
}

const LINE_TIME: f32 = 3.6;

/// Time to jump to when the player presses Space, or `None` once the scene is over.
pub fn ending_skip(t: f32, tier: Tier) -> Option<f32> {
    let line = (t / LINE_TIME) as usize;
    (line < lines(tier).len()).then(|| (line + 1) as f32 * LINE_TIME)
}

pub fn ending(g: &Game) {
    let t = g.ending_t;
    draw_rectangle(0.0, 0.0, VW, VH, Color::new(0.0, 0.0, 0.0, 0.72));
    let line = (t / LINE_TIME) as usize;
    let c = vec2(VW * 0.5, 190.0);
    let open = (t / 2.0).min(1.0) * if g.vfx.time % 4.1 < 0.13 { 0.1 } else { 1.0 };
    for x in [-62.0, 62.0] {
        g.vfx.halo(c + vec2(x, 0.0), 120.0, 0.3);
        draw_ellipse(c.x + x, c.y, 26.0, 26.0 * open, 0.0, ink(0.95));
    }
    if let Some(text) = lines(g.run.tier).get(line) {
        let name = if g.profile.player_name.is_empty() { "friend" } else { &g.profile.player_name };
        let full = text.replace("{}", name);
        let shown: String = full.chars().take(((t % LINE_TIME) * 38.0) as usize).collect();
        let natural = measure_text(&full, None, 32, 1.0).width;
        let size = (32.0 * (880.0 / natural).min(1.0)) as u16;
        let m = measure_text(&full, None, size, 1.0);
        draw_text(&shown, (VW - m.width) * 0.5, 350.0, size as f32, ink(0.9));
    } else {
        if g.run.tier == Tier::Nightmare {
            centered("NIGHTMARE OVER", 352.0, 72, ink(0.95));
        } else {
            centered("THE END", 352.0, 84, ink(0.95));
            centered("(for now.)", 396.0, 26, ink(0.4));
        }
    }
    centered("SPACE", 516.0, 17, ink(0.22));
}

pub fn levels(g: &Game) {
    let tier = g.pick_from;
    let range = tier.levels();
    centered(tier.name(), 86.0, 50, ink(0.88));
    centered("replay any level you've beaten", 116.0, 20, ink(0.35));
    let n = range.len();
    let per_row = if n > 6 { 4 } else { 3 };
    let rows = n.div_ceil(per_row);
    let (w, h, gap) = (200.0, 112.0, 18.0);
    let top = 160.0 + if rows == 1 { 60.0 } else { 0.0 };
    for (k, &index) in range.iter().enumerate() {
        let (row, col) = (k / per_row, k % per_row);
        let in_row = per_row.min(n - row * per_row) as f32;
        let x = (VW - (in_row * w + (in_row - 1.0) * gap)) * 0.5 + col as f32 * (w + gap);
        let y = top + row as f32 * (h + gap);
        let on = k == g.cursor;
        let open = g.can_practice(tier, index);
        if on {
            g.vfx.halo(vec2(x + w * 0.5, y + h * 0.5), 180.0, 0.22);
        }
        draw_rectangle(x, y, w, h, Color::new(0.02, 0.022, 0.03, if on { 0.92 } else { 0.7 }));
        draw_rectangle_lines(x, y, w, h, 2.0, ink(if on { 0.65 } else { 0.12 }));
        let cx = x + w * 0.5;
        let shade = match (open, on) {
            (true, true) => 0.95,
            (true, false) => 0.5,
            _ => 0.18,
        };
        centered_at(&format!("{:02}", k + 1), cx, y + 52.0, 48, ink(shade));
        let name = if open { crate::level::World::new(index, 0, tier, Variant::Original).level.name.to_uppercase() } else { "? ? ?".to_string() };
        let natural = measure_text(&name, None, 18, 1.0).width;
        centered_at(&name, cx, y + 86.0, (18.0 * ((w - 20.0) / natural).min(1.0)) as u16, ink(shade * 0.75));
    }
    centered("ARROWS choose     ENTER play     ESC back", 522.0, 16, ink(0.25));
}
