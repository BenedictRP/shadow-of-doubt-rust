//! The shareable result card: drawn on screen for one frame, captured, saved as a PNG.

use std::path::PathBuf;

use macroquad::prelude::*;

use crate::ui::{centered, clock, ink};
use crate::vfx::{self, VH, VW};
use crate::Game;

pub fn draw(g: &Game) {
    let Some(s) = &g.summary else { return };
    let run = &g.run;
    draw_rectangle_lines(18.0, 18.0, VW - 36.0, VH - 36.0, 2.0, ink(0.25));
    centered("SHADOW OF DOUBT", 80.0, 44, ink(0.55));
    let name = if g.profile.player_name.is_empty() { "somebody" } else { g.profile.player_name.as_str() };
    centered(&format!("{name} survived {}", run.tier.name()), 132.0, 30, ink(0.45));
    centered(s.rank, 232.0, 72, ink(0.97));
    centered(s.roast, 280.0, 29, ink(0.65));

    let c = vec2(VW * 0.5, 340.0);
    draw_circle(c.x, c.y, 28.0, vfx::FG);
    for x in [-10.0, 10.0] {
        draw_circle(c.x + x, c.y - 2.0, 5.5, ink(1.0));
    }
    centered(&format!("{} DEATHS     {}", run.deaths, clock(run.time)), 426.0, 46, ink(0.9));
    if let Some(cause) = s.cause {
        centered(cause, 468.0, 24, ink(0.5));
    }
    centered("think you can do better?   github.com/BenedictRP", 508.0, 21, ink(0.35));
}

fn folder(g: &Game) -> PathBuf {
    if std::env::var_os("SHADOW_DATA_DIR").is_some() {
        return g.data_dir.clone();
    }
    dirs::picture_dir().filter(|p| p.is_dir()).unwrap_or_else(|| g.data_dir.clone())
}

/// Call right after the card has been drawn, before `next_frame`.
pub fn capture(g: &Game) -> Result<PathBuf, String> {
    let screen = get_screen_data();
    let (sw, sh) = (screen.width as usize, screen.height as usize);
    let scale = (sw as f32 / VW).min(sh as f32 / VH);
    let (w, h) = (((VW * scale) as usize).min(sw), ((VH * scale) as usize).min(sh));
    let (x0, y0) = ((sw - w) / 2, (sh - h) / 2);
    let mut bytes = Vec::with_capacity(w * h * 4);
    for y in y0..y0 + h {
        for px in screen.bytes[(y * sw + x0) * 4..(y * sw + x0 + w) * 4].chunks_exact(4) {
            bytes.extend_from_slice(&[px[0], px[1], px[2], 255]);
        }
    }
    let img = Image { bytes, width: w as u16, height: h as u16 };
    let dir = folder(g);
    std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    let stamp = macroquad::miniquad::date::now() as u64;
    let path = dir.join(format!("shadow-of-doubt-{stamp}.png"));
    // macroquad's exporter panics on an unwritable path, so probe it first.
    std::fs::write(&path, []).map_err(|e| e.to_string())?;
    img.export_png(&path.to_string_lossy());
    Ok(path)
}
