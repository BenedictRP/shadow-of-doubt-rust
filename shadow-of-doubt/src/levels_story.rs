//! Levels 37-44: Story mode's own eight levels. Gentle, mostly honest.

use macroquad::math::{vec2, Rect};

use crate::level::*;
use crate::triggers::{Cond, TriggerAction as A, TriggerZone as Zone};

fn flat(name: &'static str, width: f32, door_x: f32) -> Level {
    let mut l = empty(name, width, vec2(70.0, 390.0), door(door_x, 420.0));
    l.platforms = vec![solid("", -60.0, -400.0, 60.0, 1300.0), ground(-400.0, 420.0, width + 900.0)];
    l
}

fn sign(l: &mut Level, x: f32, w: f32, text: &'static str) {
    l.fake_elements.push(Fake { id: "", rect: Rect::new(x, 175.0, w, 58.0), look: FakeLook::Sign(text), revealed: false, fade: 0.0 });
}

fn spike(l: &mut Level, x: f32) {
    l.spikes.push(spikes(x, 399.0, 40.0, 21.0, Dir::Up));
}

fn zone(x: f32, actions: Vec<A>) -> Zone {
    Zone::new(Rect::new(x, -200.0, 40.0, 700.0), Cond::Enter, actions)
}

pub fn build(n: usize) -> Level {
    match n {
        0 => {
            let mut l = flat("Good Morning", 1750.0, 1600.0);
            sign(&mut l, 330.0, 330.0, "those are spikes.");
            for x in [620.0, 980.0, 1310.0] {
                spike(&mut l, x);
            }
            l
        }
        1 => {
            let mut l = flat("Stepping Stones", 1850.0, 1700.0);
            for (x, h) in [(450.0, 42.0), (610.0, 84.0), (770.0, 126.0), (930.0, 84.0), (1090.0, 42.0)] {
                l.platforms.push(solid("", x, 420.0 - h, 110.0, h));
            }
            spike(&mut l, 1420.0);
            sign(&mut l, 1220.0, 330.0, "look how far you've come.");
            l
        }
        2 => {
            let mut l = flat("Heads Up", 1900.0, 1750.0);
            sign(&mut l, 300.0, 370.0, "a rock will fall. wait for it.");
            for (i, id) in ["rock0", "rock1"].into_iter().enumerate() {
                let z = 620.0 + i as f32 * 560.0;
                l.moving_hazards.push(hazard(id, Rect::new(z + 210.0, -60.0, 78.0, 50.0), HazardLook::Stone, true));
                l.triggers.push(zone(z, vec![A::DropPlatform { id, delay: 0.15, speed: 120.0, accel: 1900.0, to_y: 370.0 }]));
            }
            l
        }
        3 => {
            let mut l = empty("Weak Floor", 1900.0, vec2(70.0, 390.0), door(1750.0, 420.0));
            l.platforms = vec![solid("", -60.0, -400.0, 60.0, 1300.0), ground(-400.0, 420.0, 1000.0), ground(1200.0, 420.0, 1600.0)];
            sign(&mut l, 270.0, 300.0, "don't loiter.");
            for (i, id) in ["weak0", "weak1", "weak2", "weak3", "weak4"].into_iter().enumerate() {
                let x = 600.0 + i as f32 * 120.0;
                l.platforms.push(solid(id, x, 420.0, 120.0, 400.0));
                l.triggers.push(Zone::new(
                    Rect::new(x, 280.0, 120.0, 150.0),
                    Cond::StandOn(id),
                    vec![A::DropPlatform { id, delay: 0.65, speed: 160.0, accel: 1500.0, to_y: 1100.0 }],
                ));
            }
            spike(&mut l, 1470.0);
            l
        }
        4 => {
            let mut l = empty("Short Commute", 1650.0, vec2(70.0, 390.0), door(1500.0, 210.0));
            l.platforms = vec![
                solid("", -60.0, -400.0, 60.0, 1300.0),
                ground(-400.0, 420.0, 1100.0),
                solid("lift", 700.0, 420.0, 170.0, 500.0),
                solid("", 960.0, 210.0, 1500.0, 700.0),
            ];
            sign(&mut l, 250.0, 380.0, "the elevator is real this time.");
            spike(&mut l, 480.0);
            l.triggers.push(Zone::new(
                Rect::new(700.0, 300.0, 170.0, 130.0),
                Cond::StandOn("lift"),
                vec![A::SlideEntity { id: "lift", path: vec![wp(0.3, 700.0, 190.0, 105.0, 0.0)] }],
            ));
            l
        }
        5 => {
            let mut l = flat("Backwards Day", 1800.0, 1650.0);
            sign(&mut l, 220.0, 400.0, "left is right for a bit. sorry.");
            l.triggers.push(zone(640.0, vec![A::InvertControls(true)]));
            spike(&mut l, 930.0);
            l.triggers.push(zone(1240.0, vec![A::InvertControls(false)]));
            spike(&mut l, 1430.0);
            l
        }
        6 => {
            let mut l = flat("Catch", 2150.0, 900.0);
            sign(&mut l, 260.0, 330.0, "the door is nervous.");
            spike(&mut l, 600.0);
            l.triggers.push(zone(780.0, vec![A::MoveDoor { to: vec2(2009.0, 346.0), speed: 700.0 }]));
            spike(&mut l, 1220.0);
            spike(&mut l, 1630.0);
            l
        }
        _ => {
            let mut l = empty("Goodnight", 2050.0, vec2(190.0, 390.0), door(1900.0, 420.0));
            l.platforms = vec![ground(-900.0, 420.0, 3800.0)];
            sign(&mut l, 280.0, 360.0, "bedtime. don't dawdle.");
            let mut wall = spikes(-640.0, -400.0, 580.0, 830.0, Dir::Right);
            wall.id = "chaser";
            wall.active = false;
            l.spikes.push(wall);
            l.triggers.push(zone(560.0, vec![A::SpawnSpikes { id: "chaser", delay: 0.6, vel: vec2(135.0, 0.0) }]));
            for x in [880.0, 1270.0, 1600.0] {
                spike(&mut l, x);
            }
            l
        }
    }
}
