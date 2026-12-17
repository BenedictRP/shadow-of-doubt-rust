//! Levels 17-28 (Liars + Paranoia), the learned variants, and the Narrator's handmade level.

use macroquad::math::{vec2, Rect};

use crate::level::*;
use crate::triggers::{Cond, TriggerAction as A, TriggerZone as Zone};

fn flat(name: &'static str, width: f32, door_x: f32) -> Level {
    let mut l = empty(name, width, vec2(70.0, 390.0), door(door_x, 420.0));
    l.platforms = vec![solid("", -60.0, -400.0, 60.0, 1300.0), ground(-400.0, 420.0, width + 900.0)];
    l
}

fn block(x: f32, h: f32) -> Platform {
    solid("", x, 420.0 - h, 54.0, h)
}

fn with_gaps(name: &'static str, width: f32, door_x: f32, gaps: &[(f32, f32)]) -> Level {
    let mut l = empty(name, width, vec2(70.0, 390.0), door(door_x, 420.0));
    l.platforms = vec![solid("", -60.0, -400.0, 60.0, 1300.0)];
    let mut x = -400.0;
    for &(a, b) in gaps {
        l.platforms.push(ground(x, 420.0, a - x));
        x = b;
    }
    l.platforms.push(ground(x, 420.0, width + 900.0 - x));
    l
}

fn sign(x: f32, y: f32, w: f32, text: &'static str) -> Fake {
    Fake { id: "", rect: Rect::new(x, y, w, 58.0), look: FakeLook::Sign(text), revealed: false, fade: 0.0 }
}

fn zone_at(x: f32, actions: Vec<A>) -> Zone {
    Zone::new(Rect::new(x, -200.0, 40.0, 700.0), Cond::Enter, actions)
}

pub fn red_light() -> Level {
    let mut l = flat("Red Light", 1950.0, 1800.0);
    l.platforms.push(block(700.0, 42.0));
    l.platforms.push(block(1270.0, 48.0));
    l.extras.red_light = true;
    l
}

pub fn fake_checkpoint() -> Level {
    let mut l = with_gaps("Checkpoint", 1700.0, 1540.0, &[(900.0, 985.0)]);
    for x in [590.0, 1260.0] {
        l.extras.flags.push(Flag { rect: Rect::new(x, 358.0, 22.0, 62.0), fuse: None, boom: 0.0 });
    }
    l
}

pub fn lights_out() -> Level {
    let mut l = with_gaps("Lights Out", 1700.0, 1530.0, &[(500.0, 585.0), (900.0, 990.0)]);
    l.spikes.push(spikes(1240.0, 398.0, 56.0, 22.0, Dir::Up));
    l.extras.dark = true;
    l
}

pub fn tutorial() -> Level {
    let mut l = flat("Tutorial", 1700.0, 1540.0);
    l.fake_elements.push(sign(430.0, 190.0, 430.0, "PRESS F TO SHIELD"));
    l.extras.shield_bait = true;
    l.moving_hazards.push(hazard("saw", Rect::new(1750.0, 386.0, 150.0, 34.0), HazardLook::SawText("SHIELD!".into()), false));
    l.triggers.push(zone_at(520.0, vec![A::SlideEntity { id: "saw", path: vec![wp(0.2, -500.0, 386.0, 310.0, 0.0)] }]));
    l
}

pub fn apology() -> Level {
    let mut l = with_gaps("The Apology", 2350.0, 2200.0, &[(2010.0, 2110.0)]);
    l.platforms.push(solid("lid", 2010.0, 420.0, 100.0, 60.0));
    l.platforms.push(solid("", 2010.0, 510.0, 100.0, 400.0));
    l.spikes.push(spikes(2010.0, 482.0, 100.0, 28.0, Dir::Up));
    l.fake_elements.push(sign(520.0, 170.0, 500.0, "sorry about all that."));
    l.fake_elements.push(sign(1250.0, 170.0, 540.0, "this hallway is safe. promise."));
    l.triggers.push(zone_at(1915.0, vec![A::DropPlatform { id: "lid", delay: 0.0, speed: 2600.0, accel: 0.0, to_y: 1400.0 }]));
    l
}

pub fn imposters() -> Level {
    let mut l = flat("Imposters", 1900.0, 1700.0);
    l.extras.teeth = vec![Rect::new(749.0, 346.0, 28.0, 74.0), Rect::new(1219.0, 346.0, 28.0, 74.0)];
    l
}

pub fn shy() -> Level {
    let mut l = flat("Shy", 1800.0, 1620.0);
    l.spawn = vec2(470.0, 390.0);
    l.platforms.push(solid("gate", 1210.0, -480.0, 56.0, 900.0));
    l.platforms.push(solid("", -400.0, -400.0, 2900.0, 450.0));
    let mut s = spikes(330.0, 368.0, 72.0, 52.0, Dir::Up);
    s.id = "shy";
    s.active = false;
    l.spikes.push(s);
    l.fake_elements.push(sign(850.0, 150.0, 290.0, "please wait."));
    l.triggers.push(zone_at(880.0, vec![
        A::SpawnSpikes { id: "shy", delay: 0.0, vel: vec2(235.0, 0.0) },
        A::SlideEntity { id: "gate", path: vec![wp(4.6, 1210.0, -560.0, 240.0, 0.0)] },
    ]));
    l
}

pub fn wrong_way() -> Level {
    let mut l = with_gaps("Wrong Way", 1950.0, 1780.0, &[(560.0, 650.0), (1010.0, 1105.0)]);
    l.spikes.push(spikes(1430.0, 398.0, 56.0, 22.0, Dir::Up));
    l.extras.camera_liar = true;
    l
}

pub fn technical_difficulties() -> Level {
    let mut l = flat("Technical Difficulties", 1950.0, 1800.0);
    const IDS: [&str; 3] = ["lag0", "lag1", "lag2"];
    for (i, id) in IDS.into_iter().enumerate() {
        let z = 300.0 + i as f32 * 470.0;
        l.moving_hazards.push(hazard(id, Rect::new(z + 135.0, 50.0, 84.0, 50.0), HazardLook::Stone, true));
        l.triggers.push(zone_at(z, vec![
            A::Freeze { delay: 0.6, secs: 0.95, fake_death: false },
            A::DropPlatform { id, delay: 0.75, speed: 120.0, accel: 3200.0, to_y: 370.0 },
        ]));
    }
    l
}

pub fn still_alive() -> Level {
    let mut l = flat("Still Alive", 1700.0, 1540.0);
    l.moving_hazards.push(hazard("kidding", Rect::new(835.0, -130.0, 120.0, 50.0), HazardLook::Stone, true));
    l.triggers.push(zone_at(900.0, vec![
        A::Freeze { delay: 0.0, secs: 2.3, fake_death: true },
        A::DropPlatform { id: "kidding", delay: 2.75, speed: 500.0, accel: 4200.0, to_y: 370.0 },
    ]));
    l
}

pub fn are_you_sure() -> Level {
    let mut l = with_gaps("Are You Sure?", 1500.0, 1330.0, &[(780.0, 870.0)]);
    l.platforms.push(block(460.0, 46.0));
    l.extras.prompt = Some(Prompt::default());
    l
}

pub fn the_end() -> Level {
    let mut l = flat("The End", 2500.0, 880.0);
    let mut first = vec![A::MoveDoor { to: vec2(2300.0, -260.0), speed: 1100.0 }];
    const CREDITS: [(&str, &str); 4] = [
        ("c0", "DIRECTED BY SPIKES"),
        ("c1", "STUNTS: YOU"),
        ("c2", "CATERING: GRAVITY"),
        ("c3", "BEST BOY: THE FLOOR"),
    ];
    let mut drops = Vec::new();
    for (i, (id, text)) in CREDITS.into_iter().enumerate() {
        let z = 990.0 + i as f32 * 275.0;
        l.moving_hazards.push(hazard(id, Rect::new(z + 165.0, -90.0, 112.0, 46.0), HazardLook::HudText(text.into()), true));
        drops.push(zone_at(z, vec![A::DropPlatform { id, delay: 0.30, speed: 160.0, accel: 3100.0, to_y: 374.0 }]).after(0));
    }
    first.push(A::FakeHazard { id: "credits" });
    l.triggers.push(Zone::new(Rect::new(0.0, 0.0, 0.0, 0.0), Cond::TouchDoor, first));
    l.triggers.extend(drops);
    l.triggers.push(zone_at(2110.0, vec![A::MoveDoor { to: vec2(2300.0, 346.0), speed: 900.0 }]).after(0));
    l
}

/// What the Narrator builds after you die 50 times on one level.
pub fn handmade() -> Level {
    let mut l = flat("fine. i made you a new one", 1650.0, 1500.0);
    for x in [480.0, 790.0, 1130.0] {
        l.spikes.push(spikes(x, 399.0, 40.0, 21.0, Dir::Up));
    }
    l.fake_elements.push(sign(330.0, 250.0, 350.0, "spike. i drew this."));
    l.fake_elements.push(sign(700.0, 170.0, 300.0, "another spike."));
    l.fake_elements.push(sign(1000.0, 250.0, 360.0, "i don't get paid."));
    l.fake_elements.push(sign(1370.0, 190.0, 270.0, "door. go."));
    l
}

/// "Traps that learn": once you've beaten a level enough times, it rearranges itself.
/// Returns false for levels that have no learned version.
pub fn learn(index: usize, l: &mut Level) -> bool {
    match index {
        0 => {
            // You learned to short-hop. Now the short hop is what gets punished.
            l.platforms.insert(0, solid("wall", 600.0, 428.0, 40.0, 400.0));
            l.triggers = vec![Zone::new(
                Rect::new(522.0, 354.0, 46.0, 70.0),
                Cond::Enter,
                vec![A::SlideEntity { id: "wall", path: vec![wp(0.0, 600.0, 342.0, 5000.0, 0.0)] }],
            )];
        }
        5 => {
            // Faster wall, and the step you memorised has moved.
            if let Some(p) = l.platforms.iter_mut().find(|p| p.rect.x == 610.0) {
                p.rect.x = 780.0;
            }
            for t in &mut l.triggers {
                for a in &mut t.actions {
                    if let A::SpawnSpikes { vel, .. } = a {
                        vel.x = -228.0;
                    }
                }
            }
        }
        6 => {
            // The ceiling spikes are not where you left them.
            l.spikes[3].rect.x = 1010.0;
            l.spikes[4].rect.x = 1260.0;
        }
        7 => {
            // You know where to stop. So it all happens earlier.
            l.triggers[0].rect.x -= 330.0;
            l.moving_hazards[0].rect.x -= 330.0;
        }
        11 => {
            // It starts chasing before you expect it to.
            l.triggers[0].rect.x = 370.0;
            l.platforms[2].rect.x = 1020.0;
            l.platforms[3].rect.x = 1770.0;
        }
        _ => return false,
    }
    true
}

pub const LEARNABLE: [usize; 5] = [0, 5, 6, 7, 11];
