//! Extra ragebait for Normal, Hard, Nightmare, Liars and Paranoia: every one of their levels
//! gets its own run of traps bolted onto the front. The original level is shifted right, untouched.

use macroquad::math::{vec2, Rect};

use crate::level::*;
use crate::triggers::{Cond, TriggerAction as A, TriggerZone as Zone};

const IDS: [&str; 24] = [
    "g0", "g1", "g2", "g3", "g4", "g5", "g6", "g7", "g8", "g9", "g10", "g11", "g12", "g13", "g14", "g15",
    "g16", "g17", "g18", "g19", "g20", "g21", "g22", "g23",
];

#[derive(Clone, Copy)]
enum Trap {
    /// A pit whose far edge bites when you land on it.
    Pit,
    /// Spikes that punch out of the floor as you run up to them.
    PopUp,
    /// The floor in front of you stops existing.
    Vanish,
    /// An honest, visible spike. The obvious place to land after it is not honest.
    Decoy,
    /// Floor that lets go shortly after you step on it.
    Crumble,
    /// A spike that comes sliding down the floor at you.
    Charger,
    /// Spikes pop up in your way. Jumping them is what summons the second set, where you'll land.
    Bluff,
    /// Just a pit. Easy and Story get these.
    Gap,
    /// Just a spike. Easy and Story get these.
    Hop,
}
use Trap::*;

/// (traps before the checkpoint, traps after it)
fn counts(index: usize) -> (usize, usize) {
    match index {
        crate::boss::INDEX => (0, 0),
        0..=7 => (3, 3),
        8..=11 => (5, 4),
        12..=15 => (6, 4),
        16..=27 => (5, 4),
        28..=35 => (7, 4),
        _ => (2, 2),
    }
}

/// Some levels end their new stretch with a second "checkpoint". It is not one.
fn fake_flag(index: usize) -> bool {
    (8..36).contains(&index) && index != crate::boss::INDEX && index % 4 == 3
}

const LEAD: f32 = 230.0;
const REST: f32 = 260.0;

pub fn checkpoint_x(index: usize) -> f32 {
    LEAD + counts(index).0 as f32 * SEG + 100.0
}

/// How far the original level is pushed right.
pub fn length(index: usize) -> f32 {
    let (a, b) = counts(index);
    LEAD + REST + (a + b + fake_flag(index) as usize) as f32 * SEG + 120.0
}

/// Added to the countdown on the tiers that have one.
pub fn extra_time(index: usize) -> f32 {
    if index == crate::boss::INDEX {
        return 0.0;
    }
    let (a, b) = counts(index);
    (a + b + fake_flag(index) as usize) as f32 * 2.6 + 2.0
}

/// Seconds you are guaranteed from the moment you reach the checkpoint.
pub fn time_after_checkpoint(index: usize) -> f32 {
    if index == crate::boss::INDEX {
        return 0.0;
    }
    (counts(index).1 + fake_flag(index) as usize) as f32 * 2.6 + 2.0
}

fn gentle(index: usize) -> bool {
    index < 8 || index >= 36
}

const SEG: f32 = 400.0;

struct Build<'a> {
    l: &'a mut Level,
    next: usize,
    /// Left edge of the floor that hasn't been laid yet.
    floor_from: f32,
}

impl Build<'_> {
    fn id(&mut self) -> &'static str {
        self.next += 1;
        IDS[self.next - 1]
    }

    fn gap(&mut self, a: f32, b: f32) {
        self.l.platforms.push(ground(self.floor_from, 420.0, a - self.floor_from));
        self.floor_from = b;
    }

    fn hidden(&mut self, x: f32, w: f32) -> &'static str {
        let id = self.id();
        let mut s = spikes(x, 396.0, w, 24.0, Dir::Up);
        s.id = id;
        s.active = false;
        self.l.spikes.push(s);
        id
    }

    fn lip(&mut self, x: f32) {
        let id = self.hidden(x, 40.0);
        self.l.triggers.push(Zone::new(Rect::new(x, 360.0, 40.0, 70.0), Cond::Land, vec![A::PopSpikes { id, arm: 0.06 }]));
    }

    fn add(&mut self, trap: Trap, x: f32) {
        match trap {
            Gap => self.gap(x + 150.0, x + 232.0),
            Hop => self.l.spikes.push(spikes(x + 190.0, 399.0, 38.0, 21.0, Dir::Up)),
            Pit => {
                self.gap(x + 130.0, x + 218.0);
                self.lip(x + 218.0);
            }
            PopUp => {
                let id = self.hidden(x + 230.0, 46.0);
                self.l.triggers.push(Zone::new(Rect::new(x + 115.0, -200.0, 30.0, 700.0), Cond::Enter, vec![A::PopSpikes { id, arm: 0.16 }]));
            }
            Vanish => {
                let (a, b) = (x + 210.0, x + 300.0);
                self.gap(a, b);
                let id = self.id();
                self.l.platforms.push(solid(id, a, 420.0, b - a, 400.0));
                self.l.triggers.push(Zone::new(
                    Rect::new(a - 95.0, -200.0, 30.0, 700.0),
                    Cond::Enter,
                    vec![A::DropPlatform { id, delay: 0.0, speed: 1500.0, accel: 3000.0, to_y: 1100.0 }],
                ));
            }
            Decoy => {
                self.l.spikes.push(spikes(x + 120.0, 399.0, 38.0, 21.0, Dir::Up));
                let id = self.hidden(x + 236.0, 52.0);
                self.l.triggers.push(Zone::new(Rect::new(x + 226.0, 360.0, 72.0, 70.0), Cond::Land, vec![A::PopSpikes { id, arm: 0.06 }]));
            }
            Charger => {
                let id = self.id();
                let mut s = spikes(x + 385.0, 399.0, 34.0, 21.0, Dir::Up);
                s.id = id;
                s.active = false;
                self.l.spikes.push(s);
                self.l.triggers.push(Zone::new(Rect::new(x + 70.0, -200.0, 30.0, 700.0), Cond::Enter, vec![A::SpawnSpikes { id, delay: 0.12, vel: vec2(-215.0, 0.0) }]));
            }
            Bluff => {
                let first = self.hidden(x + 185.0, 34.0);
                self.l.triggers.push(Zone::new(Rect::new(x + 45.0, -200.0, 30.0, 700.0), Cond::Enter, vec![A::PopSpikes { id: first, arm: 0.2 }]));
                let second = self.hidden(x + 286.0, 46.0);
                self.l.triggers.push(Zone::new(Rect::new(x + 80.0, -200.0, 100.0, 700.0), Cond::JumpIn, vec![A::PopSpikes { id: second, arm: 0.22 }]));
            }
            Crumble => {
                let (a, b) = (x + 100.0, x + 320.0);
                self.gap(a, b);
                for k in 0..2 {
                    let id = self.id();
                    let tx = a + k as f32 * 110.0;
                    self.l.platforms.push(solid(id, tx, 420.0, 110.0, 400.0));
                    self.l.triggers.push(Zone::new(
                        Rect::new(tx, 280.0, 110.0, 150.0),
                        Cond::StandOn(id),
                        vec![A::DropPlatform { id, delay: 0.33, speed: 200.0, accel: 1900.0, to_y: 1100.0 }],
                    ));
                }
            }
        }
    }
}

fn shift(l: &mut Level, d: f32) {
    // Whatever the level had to the left of its own start would cover the new traps.
    for p in &mut l.platforms {
        if p.rect.x < 0.0 {
            let right = p.rect.right();
            p.rect.x = 0.0;
            p.rect.w = right.max(0.0);
        }
    }
    l.platforms.retain(|p| p.rect.w > 0.0);
    for p in &mut l.platforms {
        p.rect.x += d;
    }
    for s in &mut l.spikes {
        s.rect.x += d;
    }
    for h in &mut l.moving_hazards {
        h.rect.x += d;
        h.motion.shift(d);
    }
    for f in &mut l.fake_elements {
        f.rect.x += d;
    }
    for t in &mut l.triggers {
        t.rect.x += d;
        for a in &mut t.actions {
            match a {
                A::SlideEntity { path, .. } => path.iter_mut().for_each(|w| w.to.x += d),
                A::MoveDoor { to, .. } => to.x += d,
                _ => {}
            }
        }
    }
    for f in &mut l.extras.flags {
        f.rect.x += d;
    }
    for r in &mut l.extras.teeth {
        r.x += d;
    }
    l.door.rect.x += d;
    l.width += d;
}

pub fn apply(index: usize, shuffle: u32, l: &mut Level) {
    let (first, second) = counts(index);
    let d = length(index);
    shift(l, d);
    l.spawn = vec2(70.0, 390.0);
    l.platforms.push(solid("", -60.0, -400.0, 60.0, 1300.0));

    // Each level draws its own order, so no two neighbours open the same way.
    let kinds: &[Trap] = match index {
        0..=7 => &[Gap, Hop, Crumble, PopUp],
        36.. => &[Hop, Gap],
        _ => &[Pit, PopUp, Vanish, Decoy, Crumble],
    };
    let stride = if gentle(index) { 1 } else { [1, 2, 3, 4][index / 5 % 4] };
    let mut b = Build { l, next: 0, floor_from: -400.0 };
    for k in 0..first + second {
        let after = k >= first;
        let turn = if after { shuffle as usize } else { 0 };
        let x = LEAD + k as f32 * SEG + if after { REST } else { 0.0 };
        let trap = if after && !gentle(index) {
            // The second stretch always has both of the nastier traps, plus two familiar ones.
            // Not on the red light level: you can't dodge a charger while you're not allowed to move.
            let charger = if index == 16 { PopUp } else { Charger };
            let pool = [charger, kinds[index % 5], Bluff, kinds[(index + 2) % 5]];
            pool[(index + k + turn) % 4]
        } else {
            kinds[(index + k * stride + turn) % kinds.len()]
        };
        b.add(trap, x);
    }
    if fake_flag(index) {
        let x = LEAD + REST + (first + second) as f32 * SEG;
        b.l.extras.flags.push(Flag { rect: Rect::new(x + 210.0, 358.0, 22.0, 62.0), fuse: None, boom: 0.0 });
    }
    let from = b.floor_from;
    b.l.platforms.push(ground(from, 420.0, d - from));
}
