//! Achievement definitions and unlock rules.

use crate::difficulty::Tier;
use crate::level::{Cause, Variant};

pub struct Def {
    pub id: &'static str,
    pub name: &'static str,
    pub how: &'static str,
}

const fn a(id: &'static str, name: &'static str, how: &'static str) -> Def {
    Def { id, name, how }
}

pub const ALL: [Def; 20] = [
    a("first_blood", "Welcome to the Family", "Die for the first time"),
    a("sign", "It Literally Said", "Die on Do Not Touch"),
    a("liar", "Media Literacy", "Believe a lying green light"),
    a("boom", "Progress Saved", "Touch a fake checkpoint"),
    a("gullible", "F", "Press F to shield"),
    a("teeth", "Open Wide", "Walk into a door with teeth"),
    a("quitter", "Strategic Retreat", "Restart with R"),
    a("slow", "Sightseer", "Run out of time"),
    a("deaths100", "Frequent Flyer", "Die 100 times in total"),
    a("broke_him", "You Broke Him", "Die 50 times on one level"),
    a("learned", "Adaptive Difficulty", "Beat a trap that learned from you"),
    a("flawless", "Suspicious", "Clear any level without dying on it"),
    a("speed", "Blink", "Clear any level in under 20 seconds"),
    a("story", "Tourist", "Finish Story"),
    a("easy", "Betrayed", "Finish Easy"),
    a("normal", "Still Trusting", "Finish Normal"),
    a("hard", "Hardened", "Finish Hard"),
    a("nightmare", "Sleep Is Cancelled", "Finish Nightmare"),
    a("liars", "Lie Detector", "Finish Liars"),
    a("paranoia", "They Were Out to Get You", "Finish Paranoia"),
];

pub fn for_death(cause: Cause, level: usize, on_this_level: u32, lifetime: u32) -> Vec<&'static str> {
    let mut out = vec!["first_blood"];
    match cause {
        Cause::Liar => out.push("liar"),
        Cause::Explosion => out.push("boom"),
        Cause::Gullible => out.push("gullible"),
        Cause::Teeth => out.push("teeth"),
        Cause::GaveUp => out.push("quitter"),
        Cause::TimeUp => out.push("slow"),
        _ => {}
    }
    if level == 2 && cause == Cause::Crushed {
        out.push("sign");
    }
    if lifetime >= 100 {
        out.push("deaths100");
    }
    if on_this_level >= 50 {
        out.push("broke_him");
    }
    out
}

pub fn for_clear(variant: Variant, on_this_level: u32, secs: f32) -> Vec<&'static str> {
    let mut out = vec![];
    if variant == Variant::Learned {
        out.push("learned");
    }
    if on_this_level == 0 && variant != Variant::Handmade {
        out.push("flawless");
    }
    if secs < 20.0 && variant != Variant::Handmade {
        out.push("speed");
    }
    out
}

pub fn for_tier(t: Tier) -> &'static str {
    match t {
        Tier::Story => "story",
        Tier::Easy => "easy",
        Tier::Normal => "normal",
        Tier::Hard => "hard",
        Tier::Nightmare => "nightmare",
        Tier::Liars => "liars",
        Tier::Paranoia => "paranoia",
    }
}
