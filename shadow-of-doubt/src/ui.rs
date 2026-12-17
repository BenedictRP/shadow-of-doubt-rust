//! Menus, HUD and overlays. Drawing only; input handling lives in `main.rs`.

use macroquad::prelude::*;

use crate::difficulty::Tier;
use crate::level::HazardLook;
use crate::save::Profile;
use crate::vfx::{self, VH, VW};
use crate::level::{light_at, Variant};
use crate::{achievements as ach, Game, PAUSE_ITEMS, PROFILE_ITEMS, TITLE_ITEMS};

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
    "hint: tap jump. don't hold it.",
    "hint: when it comes at you, get on top of it.",
    "hint: the sign is telling the truth.",
    "hint: if left is wrong, try the other left.",
    "hint: board the block while it's still falling.",
    "hint: touch the door, then run home.",
    "hint: jump just before the long spikes. trust the ceiling.",
    "hint: when your deaths start shaking, stop walking.",
];

pub fn hud(g: &Game) {
    let grey = |a: f32| Color::new(0.78, 0.8, 0.84, a);
    let deaths = format!("DEATHS: {}", g.run.deaths);
    let label = format!("{:02}  {}  [{}]", g.run.index + 1, g.world.level.name.to_uppercase(), g.run.tier.name());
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
        let color = if left < 3.0 { Color::new(0.95, 0.45, 0.42, 0.9) } else { grey(0.6) };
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
    if g.profile.settings.narrator && g.narrator.left > 0.0 {
        subtitle(&g.narrator.text, g.narrator.left.min(0.4) / 0.4);
    }
    if g.run.variant == Variant::Learned {
        draw_text("it learned", 22.0, 74.0, 17.0, Color::new(0.95, 0.55, 0.5, 0.6));
    }
    if g.run.tier.rules().hints {
        if let Some(h) = HINTS.get(g.run.index).filter(|_| g.run.variant == Variant::Original) {
            centered(h, VH - 34.0, 21, grey(0.5));
        }
    }
}

pub fn title(g: &Game) {
    let t = g.vfx.time;
    centered("SHADOW OF DOUBT", 165.0, 92, ink(0.92));
    centered("everything here is exactly what it looks like", 210.0, 24, ink(0.3));
    let blink = if (t % 3.7) < 0.12 { 0.0 } else { 1.0 };
    let c = vec2(VW * 0.5, 262.0);
    draw_circle(c.x, c.y, 25.0, vfx::FG);
    for x in [-9.0, 9.0] {
        draw_circle(c.x + x + (t * 0.7).sin() * 3.0, c.y - 2.0, 5.0, ink(blink));
    }
    for (i, label) in TITLE_ITEMS.iter().enumerate() {
        let on = i == g.cursor;
        item(label, 322.0 + i as f32 * 28.0, 28, on, ink(if on { 0.95 } else { 0.4 }));
    }
    centered("made by  github.com/BenedictRP", 494.0, 22, ink(0.5));
    centered("UP/DOWN choose     ENTER select     M mute", 520.0, 18, ink(0.22));
}

pub fn difficulty(g: &Game) {
    centered("HOW MUCH DO YOU TRUST YOURSELF?", 100.0, 48, ink(0.9));
    for (i, &tier) in Tier::ALL.iter().enumerate() {
        let on = i == g.cursor;
        let open = g.profile.unlocked(tier);
        let label = if open { tier.name().to_string() } else { format!("{}  [LOCKED]", tier.name()) };
        let a = match (on, open) {
            (true, true) => 0.95,
            (true, false) => 0.45,
            (false, true) => 0.4,
            (false, false) => 0.16,
        };
        item(&label, 162.0 + i as f32 * 39.0, 32, on, ink(a));
    }
    let tier = Tier::ALL[g.cursor];
    let blurb = if g.profile.unlocked(tier) { tier.blurb() } else { "Clear Hard to find out." };
    centered(blurb, 452.0, 23, ink(0.55));
    if let Some(&b) = g.profile.bests.get(&Profile::run_key(tier)) {
        centered(&format!("best run  {}", clock(b)), 480.0, 21, ink(0.35));
    }
    centered("ENTER start     ESC back", 520.0, 18, ink(0.22));
}

pub fn pause(g: &Game) {
    draw_rectangle(0.0, 0.0, VW, VH, Color::new(0.0, 0.0, 0.0, 0.68));
    centered("PAUSED", 118.0, 72, ink(0.92));
    for (i, label) in PAUSE_ITEMS.iter().enumerate() {
        let on = i == g.cursor;
        let (text, color) = if g.confirm == Some(i) {
            (format!("{label}? press again"), Color::new(0.95, 0.55, 0.5, 0.95))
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
    item(mute, 382.0, 32, g.cursor == 3, tone(3));
    item(if s.narrator { "Narrator: ON" } else { "Narrator: OFF" }, 426.0, 32, g.cursor == 4, tone(4));
    item("Back", 476.0, 32, g.cursor == 5, tone(5));
    centered("LEFT/RIGHT adjust     ESC back", 520.0, 18, ink(0.22));
}

pub fn summary(g: &Game) {
    let Some(s) = &g.summary else { return };
    let run = &g.run;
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

    let start = run.tier.levels().start;
    let cells: Vec<String> = run.level_deaths.iter().enumerate().map(|(i, d)| format!("L{}: {d}", start + i + 1)).collect();
    for (row, chunk) in cells.chunks(8).enumerate() {
        centered(&chunk.join("   "), 342.0 + row as f32 * 28.0, 22, ink(0.38));
    }
    if let Some(c) = s.cause {
        centered(c, 428.0, 25, ink(0.55));
    }
    centered(s.pace, 460.0, 25, ink(0.55));
    if s.age > 1.2 {
        centered("SPACE continue     C save result card", 516.0, 24, ink(0.4 + 0.3 * (g.vfx.time * 2.2).sin()));
    }
}

pub fn message(g: &Game) {
    let Some((text, ok, t)) = &g.message else { return };
    let a = t.min(0.4) / 0.4;
    let m = measure_text(text, None, 21, 1.0);
    let (x, y) = ((VW - m.width) * 0.5, VH - 8.0);
    draw_rectangle(x - 12.0, y - 19.0, m.width + 24.0, 25.0, Color::new(0.0, 0.0, 0.0, 0.75 * a));
    let c = if *ok { Color::new(0.72, 0.9, 0.76, a) } else { Color::new(0.97, 0.58, 0.54, a) };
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
        centered(line, y, 23, Color::new(0.93, 0.88, 0.7, 0.95 * a));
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
    draw_rectangle_lines(x - 16.0, 104.0, m.width + 32.0, 34.0, 2.0, Color::new(0.93, 0.82, 0.5, 0.8 * a));
    draw_text(&text, x, 128.0, 23.0, Color::new(0.93, 0.82, 0.5, a));
}

pub fn profile(g: &Game) {
    centered("PROFILE", 112.0, 66, ink(0.92));
    let name = if g.profile.name.is_empty() { "(no name yet)".to_string() } else { g.profile.name.clone() };
    match &g.typing {
        Some(t) => {
            let caret = if g.vfx.time % 1.0 < 0.5 { "_" } else { " " };
            centered("What should the Narrator call you?", 210.0, 28, ink(0.5));
            centered(&format!("{t}{caret}"), 278.0, 54, ink(0.95));
            centered("ENTER save     ESC cancel", 520.0, 18, ink(0.22));
            return;
        }
        None => centered(&name, 182.0, 36, ink(0.7)),
    }
    let stats = format!("{} lifetime deaths     {}/{} achievements", g.profile.lifetime_deaths, g.profile.achievements.len(), ach::ALL.len());
    centered(&stats, 224.0, 21, ink(0.35));
    for (i, label) in PROFILE_ITEMS.iter().enumerate() {
        let on = i == g.cursor;
        item(label, 302.0 + i as f32 * 46.0, 34, on, ink(if on { 0.95 } else { 0.4 }));
    }
    centered("ENTER select     ESC back", 520.0, 18, ink(0.22));
}

pub fn achievements(g: &Game) {
    let have = ach::ALL.iter().filter(|d| g.profile.achievements.iter().any(|a| a == d.id)).count();
    centered(&format!("ACHIEVEMENTS   {have}/{}", ach::ALL.len()), 66.0, 48, ink(0.92));
    for (i, d) in ach::ALL.iter().enumerate() {
        let got = g.profile.achievements.iter().any(|a| a == d.id);
        let x = if i < 10 { 62.0 } else { 508.0 };
        let y = 122.0 + (i % 10) as f32 * 39.0;
        let color = if got { Color::new(0.93, 0.82, 0.5, 0.95) } else { ink(0.25) };
        draw_text(if got { d.name } else { "???" }, x, y, 24.0, color);
        draw_text(d.how, x, y + 16.0, 17.0, ink(if got { 0.55 } else { 0.28 }));
    }
    centered("ESC back", 524.0, 18, ink(0.22));
}
