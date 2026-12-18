//! Landing-edge traps, the extra cruelty for Normal and Hard, and Nightmare's own levels (29-36).

use macroquad::math::{vec2, Rect};

use crate::level::*;
use crate::triggers::{Cond, TriggerAction as A, TriggerZone as Zone};

const IDS: [&str; 16] = [
    "p0", "p1", "p2", "p3", "p4", "p5", "p6", "p7", "p8", "p9", "p10", "p11", "p12", "p13", "p14", "p15",
];

fn hidden_spikes(l: &mut Level, x: f32, floor: f32, w: f32) -> &'static str {
    let id = IDS[l.spikes.iter().filter(|s| IDS.contains(&s.id)).count()];
    let mut s = spikes(x, floor - 24.0, w, 24.0, Dir::Up);
    s.id = id;
    s.active = false;
    l.spikes.push(s);
    id
}

/// Spikes that punch out of a ledge the moment you land on it.
fn lip(l: &mut Level, x: f32, floor: f32) {
    let id = hidden_spikes(l, x, floor, 40.0);
    l.triggers.push(Zone::new(
        Rect::new(x, floor - 60.0, 40.0, 70.0),
        Cond::Land,
        vec![A::PopSpikes { id, arm: 0.06 }],
    ));
}

/// Spikes that pop out of flat floor when you get close.
fn ambush(l: &mut Level, x: f32, lead: f32) {
    let id = hidden_spikes(l, x, 420.0, 46.0);
    l.triggers.push(Zone::new(
        Rect::new(x - lead, -200.0, 30.0, 700.0),
        Cond::Enter,
        vec![A::PopSpikes { id, arm: 0.16 }],
    ));
}

/// Cut a pit into the floor from `a` to `b`. `from_left` decides which tip is booby-trapped.
fn pit(l: &mut Level, a: f32, b: f32, from_left: bool) {
    let i = l
        .platforms
        .iter()
        .position(|p| p.id.is_empty() && p.rect.y == 420.0 && p.rect.x < a && p.rect.right() > b)
        .expect("pit must be cut into solid floor");
    let r = l.platforms[i].rect;
    l.platforms[i].rect.w = a - r.x;
    l.platforms.push(ground(b, 420.0, r.right() - b));
    lip(l, if from_left { b } else { a - 40.0 }, 420.0);
}

fn flat(name: &'static str, width: f32, door_x: f32) -> Level {
    let mut l = empty(name, width, vec2(70.0, 390.0), door(door_x, 420.0));
    l.platforms = vec![solid("", -60.0, -400.0, 60.0, 1300.0), ground(-400.0, 420.0, width + 900.0)];
    l
}

fn move_door(l: &mut Level, x: f32) {
    let y = l.door.rect.y;
    l.door = door(x, y + 74.0);
}

/// Extra traps layered onto levels 9-16.
pub fn harden(index: usize, l: &mut Level) {
    match index {
        8 => {
            l.width = 2000.0;
            move_door(l, 1860.0);
            if let Some(p) = l.platforms.iter_mut().find(|p| p.id.is_empty() && p.rect.x == 1060.0) {
                p.rect.w = 1900.0;
            }
            pit(l, 1270.0, 1360.0, true);
            pit(l, 1575.0, 1665.0, true);
        }
        10 => {
            lip(l, 690.0, 230.0);
            l.spikes.push(spikes(960.0, 208.0, 48.0, 22.0, Dir::Up));
        }
        11 => {
            lip(l, 1380.0, 420.0);
            ambush(l, 1910.0, 120.0);
        }
        12 => {
            l.width = 2450.0;
            move_door(l, 2310.0);
            pit(l, 1780.0, 1870.0, true);
            ambush(l, 2110.0, 115.0);
        }
        14 => {
            l.spikes.push(spikes(690.0, 100.0, 50.0, 22.0, Dir::Down));
            ambush(l, 1620.0, 112.0);
        }
        15 => {
            // The top of the stairs is not your friend either.
            let id = hidden_spikes(l, 1000.0, 220.0, 34.0);
            l.triggers.push(
                Zone::new(Rect::new(1000.0, 150.0, 34.0, 80.0), Cond::Land, vec![A::PopSpikes { id, arm: 0.06 }]).after(1),
            );
        }
        _ => {}
    }
}

/// Falling rocks are aimed at a runner, so when a tier speeds traps up they have to drop closer.
pub fn aim(index: usize, l: &mut Level, trap_speed: f32) {
    let lead = match index {
        12 => 185.0,
        30 => 180.0,
        _ => return,
    };
    for h in l.moving_hazards.iter_mut().filter(|h| matches!(h.look, HazardLook::Stone)) {
        h.rect.x -= lead - (lead / trap_speed - 25.0);
    }
}

/// Level 10, rebuilt so it's no longer a copy of level 1.
pub fn leap_of_faith() -> Level {
    let mut l = empty("Leap of Faith", 1650.0, vec2(70.0, 390.0), door(1510.0, 420.0));
    l.platforms = vec![
        solid("", -60.0, -400.0, 60.0, 1300.0),
        ground(-400.0, 420.0, 700.0),
        solid("", 390.0, 385.0, 120.0, 500.0),
        solid("", 600.0, 345.0, 120.0, 500.0),
        ground(810.0, 420.0, 1700.0),
    ];
    lip(&mut l, 810.0, 420.0);
    pit(&mut l, 1150.0, 1245.0, true);
    l
}

/// Level 14, rebuilt so it's no longer a second Personal Space.
pub fn left_is_right() -> Level {
    let mut l = flat("Left Is Right", 2150.0, 2010.0);
    pit(&mut l, 680.0, 770.0, true);
    pit(&mut l, 1070.0, 1160.0, true);
    ambush(&mut l, 1720.0, 118.0);
    l.triggers.push(Zone::new(Rect::new(400.0, -200.0, 40.0, 700.0), Cond::Enter, vec![A::InvertControls(true)]));
    l.triggers.push(Zone::new(Rect::new(1370.0, -200.0, 40.0, 700.0), Cond::Enter, vec![A::InvertControls(false)]));
    l
}

pub fn every_edge() -> Level {
    let mut l = flat("Every Edge", 2250.0, 2110.0);
    for a in [400.0, 740.0, 1080.0, 1420.0, 1760.0] {
        pit(&mut l, a, a + 88.0, true);
    }
    l
}

pub fn pop_quiz() -> Level {
    let mut l = flat("Pop Quiz", 2200.0, 2050.0);
    for (x, lead) in [(520.0, 125.0), (810.0, 110.0), (1120.0, 120.0), (1390.0, 105.0), (1720.0, 115.0)] {
        ambush(&mut l, x, lead);
    }
    l
}

pub fn the_press() -> Level {
    let mut l = flat("The Press", 2300.0, 2160.0);
    for (i, id) in ["press0", "press1", "press2"].into_iter().enumerate() {
        let z = 300.0 + i as f32 * 540.0;
        l.moving_hazards.push(hazard(id, Rect::new(z + 180.0, 50.0, 80.0, 50.0), HazardLook::Stone, true));
        l.triggers.push(Zone::new(
            Rect::new(z, -200.0, 40.0, 700.0),
            Cond::Enter,
            vec![A::DropPlatform { id, delay: 0.28, speed: 140.0, accel: 3400.0, to_y: 370.0 }],
        ));
    }
    pit(&mut l, 1900.0, 1988.0, true);
    l
}

pub fn hunted() -> Level {
    let mut l = flat("Hunted", 2350.0, 2200.0);
    l.platforms.remove(0);
    l.platforms[0].rect = Rect::new(-900.0, 420.0, 4200.0, 400.0);
    l.spawn = vec2(190.0, 390.0);
    pit(&mut l, 830.0, 915.0, true);
    pit(&mut l, 1290.0, 1375.0, true);
    ambush(&mut l, 1810.0, 120.0);
    let mut wall = spikes(-640.0, -400.0, 580.0, 830.0, Dir::Right);
    wall.id = "chaser";
    wall.active = false;
    l.spikes.push(wall);
    l.triggers.push(Zone::new(
        Rect::new(470.0, -200.0, 40.0, 700.0),
        Cond::Enter,
        vec![A::SpawnSpikes { id: "chaser", delay: 0.3, vel: vec2(188.0, 0.0) }],
    ));
    l
}

pub fn thin_ice() -> Level {
    let mut l = empty("Thin Ice", 1900.0, vec2(70.0, 390.0), door(1750.0, 420.0));
    l.platforms = vec![solid("", -60.0, -400.0, 60.0, 1300.0), ground(-400.0, 420.0, 680.0), ground(1400.0, 420.0, 1400.0)];
    for (i, id) in ["ice0", "ice1", "ice2", "ice3", "ice4"].into_iter().enumerate() {
        let x = 355.0 + i as f32 * 208.0;
        l.platforms.push(solid(id, x, 420.0, 135.0, 400.0));
        l.triggers.push(Zone::new(
            Rect::new(x, 280.0, 135.0, 150.0),
            Cond::StandOn(id),
            vec![A::DropPlatform { id, delay: 0.34, speed: 220.0, accel: 1900.0, to_y: 1100.0 }],
        ));
    }
    lip(&mut l, 1400.0, 420.0);
    l
}

pub fn crossfire() -> Level {
    let mut l = flat("Crossfire", 2300.0, 2150.0);
    for (i, (id, word)) in [("saw0", "NOPE"), ("saw1", "STILL NO"), ("saw2", "GO HOME")].into_iter().enumerate() {
        let z = 330.0 + i as f32 * 540.0;
        l.moving_hazards.push(hazard(id, Rect::new(z + 690.0, 388.0, 112.0, 32.0), HazardLook::SawText(word.into()), false));
        l.triggers.push(Zone::new(
            Rect::new(z, -200.0, 40.0, 700.0),
            Cond::Enter,
            vec![A::SlideEntity { id, path: vec![wp(0.12, -900.0, 388.0, 340.0, 0.0)] }],
        ));
    }
    ambush(&mut l, 1990.0, 115.0);
    l
}

pub fn wrong_hands() -> Level {
    let mut l = flat("Wrong Hands", 2100.0, 1960.0);
    ambush(&mut l, 640.0, 125.0);
    pit(&mut l, 980.0, 1068.0, true);
    ambush(&mut l, 1420.0, 115.0);
    l.triggers.push(Zone::new(Rect::new(330.0, -200.0, 40.0, 700.0), Cond::Enter, vec![A::InvertControls(true)]));
    l.triggers.push(Zone::new(Rect::new(1620.0, -200.0, 40.0, 700.0), Cond::Enter, vec![A::InvertControls(false)]));
    l
}

pub fn the_way_back() -> Level {
    let mut l = flat("The Way Back", 1800.0, 1620.0);
    l.spawn = vec2(190.0, 390.0);
    l.triggers.push(Zone::new(Rect::new(0.0, 0.0, 0.0, 0.0), Cond::TouchDoor, vec![]));
    // Both pits are safe on the way out. Their *left* tips bite on the way home.
    for (a, b) in [(1100.0, 1188.0), (600.0, 688.0)] {
        let i = l.platforms.iter().position(|p| p.id.is_empty() && p.rect.y == 420.0 && p.rect.x < a && p.rect.right() > b).unwrap();
        let r = l.platforms[i].rect;
        l.platforms[i].rect.w = a - r.x;
        l.platforms.push(ground(b, 420.0, r.right() - b));
        let id = hidden_spikes(&mut l, a - 40.0, 420.0, 40.0);
        l.triggers.push(Zone::new(Rect::new(a - 40.0, 360.0, 40.0, 70.0), Cond::Land, vec![A::PopSpikes { id, arm: 0.06 }]).after(0));
    }
    let mut wall = spikes(1805.0, -400.0, 520.0, 830.0, Dir::Left);
    wall.id = "wall";
    wall.active = false;
    l.spikes.push(wall);
    l.triggers[0].actions = vec![
        A::MoveDoor { to: vec2(30.0, 346.0), speed: 900.0 },
        A::SpawnSpikes { id: "wall", delay: 0.6, vel: vec2(-190.0, 0.0) },
    ];
    l
}

/// Nightmare 9. Long and fairly plain, because the danger is coming from above.
pub fn the_narrator() -> Level {
    let mut l = flat("The Narrator", 5200.0, 5020.0);
    for x in [1100.0, 1980.0, 3050.0, 4060.0] {
        l.spikes.push(spikes(x, 399.0, 38.0, 21.0, Dir::Up));
    }
    for a in [1500.0, 2720.0, 3600.0] {
        pit(&mut l, a, a + 84.0, true);
    }
    // One last thing, after he's said he's done.
    ambush(&mut l, 4780.0, 112.0);
    l.extras.boss = Some(crate::boss::Boss::default());
    l
}
