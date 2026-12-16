//! Levels 9-16: Normal and Hard.

use macroquad::math::{vec2, Rect};

use crate::level::*;
use crate::triggers::{Cond, TriggerAction as A, TriggerZone as Zone};

fn left_wall() -> Platform {
    solid("", -60.0, -400.0, 60.0, 1300.0)
}

fn chaser(speed: f32, delay: f32) -> (Spikes, A) {
    let mut wall = spikes(-640.0, -400.0, 580.0, 830.0, Dir::Right);
    wall.id = "chaser";
    wall.active = false;
    (wall, A::SpawnSpikes { id: "chaser", delay, vel: vec2(speed, 0.0) })
}

pub fn keep_moving() -> Level {
    let mut l = empty("Keep Moving", 1400.0, vec2(70.0, 390.0), door(1240.0, 420.0));
    l.platforms = vec![left_wall(), ground(-400.0, 420.0, 660.0), ground(1060.0, 420.0, 900.0)];
    const IDS: [&str; 8] = ["t0", "t1", "t2", "t3", "t4", "t5", "t6", "t7"];
    for (i, id) in IDS.into_iter().enumerate() {
        if i == 4 {
            continue; // one honest gap, so you can't just hold right
        }
        let x = 260.0 + i as f32 * 100.0;
        l.platforms.push(solid(id, x, 420.0, 100.0, 400.0));
        l.triggers.push(Zone::new(
            Rect::new(x, 300.0, 100.0, 130.0),
            Cond::StandOn(id),
            vec![A::DropPlatform { id, delay: 0.58, speed: 160.0, accel: 1500.0, to_y: 1100.0 }],
        ));
    }
    l
}

pub fn deja_vu() -> Level {
    let mut l = empty("Deja Vu", 1250.0, vec2(90.0, 390.0), door(1080.0, 420.0));
    l.platforms = vec![
        solid("wall", 600.0, 428.0, 40.0, 400.0),
        ground(-400.0, 420.0, 900.0),
        ground(600.0, 420.0, 1100.0),
        solid("", 500.0, 510.0, 100.0, 300.0),
        left_wall(),
        solid("", 270.0, -400.0, 70.0, 540.0),
        solid("", 562.0, -400.0, 38.0, 540.0),
        solid("", 800.0, -400.0, 90.0, 525.0),
    ];
    l.spikes = vec![spikes(500.0, 482.0, 100.0, 28.0, Dir::Up)];
    // Same room as level 1. This time it's the short hop that gets punished.
    l.triggers = vec![Zone::new(
        Rect::new(522.0, 354.0, 46.0, 70.0),
        Cond::Enter,
        vec![A::SlideEntity { id: "wall", path: vec![wp(0.0, 600.0, 342.0, 5000.0, 0.0)] }],
    )];
    l
}

pub fn going_up() -> Level {
    let mut l = empty("Going Up", 1350.0, vec2(70.0, 390.0), door(1200.0, 230.0));
    l.platforms = vec![
        left_wall(),
        ground(-400.0, 420.0, 800.0),
        solid("lift", 400.0, 420.0, 160.0, 500.0),
        solid("", 690.0, 230.0, 1100.0, 700.0),
        solid("", -400.0, -400.0, 1100.0, 460.0),
    ];
    l.spikes = vec![spikes(390.0, 60.0, 190.0, 30.0, Dir::Down)];
    l.triggers = vec![Zone::new(
        Rect::new(400.0, 300.0, 160.0, 130.0),
        Cond::StandOn("lift"),
        vec![A::SlideEntity { id: "lift", path: vec![wp(0.3, 400.0, 92.0, 95.0, 0.0)] }],
    )];
    l
}

pub fn personal_space() -> Level {
    let mut l = empty("Personal Space", 2150.0, vec2(190.0, 390.0), door(1990.0, 420.0));
    l.platforms = vec![
        ground(-900.0, 420.0, 2190.0),
        ground(1380.0, 420.0, 1300.0),
        solid("", 880.0, 374.0, 54.0, 46.0),
        solid("", 1670.0, 366.0, 54.0, 54.0),
    ];
    let (wall, spawn) = chaser(205.0, 0.35);
    l.spikes = vec![wall];
    l.triggers = vec![Zone::new(Rect::new(520.0, -200.0, 40.0, 700.0), Cond::Enter, vec![spawn])];
    l
}

pub fn rain_check() -> Level {
    let mut l = empty("Rain Check", 1950.0, vec2(70.0, 390.0), door(1800.0, 420.0));
    l.platforms = vec![
        left_wall(),
        ground(-400.0, 420.0, 2800.0),
        solid("", -400.0, -400.0, 2800.0, 450.0),
    ];
    const IDS: [&str; 3] = ["rain0", "rain1", "rain2"];
    for (i, id) in IDS.into_iter().enumerate() {
        let z = 300.0 + i as f32 * 470.0;
        l.moving_hazards.push(hazard(id, Rect::new(z + 185.0, 50.0, 78.0, 50.0), HazardLook::Stone, true));
        l.triggers.push(Zone::new(
            Rect::new(z, -200.0, 40.0, 700.0),
            Cond::Enter,
            vec![A::DropPlatform { id, delay: 0.32, speed: 120.0, accel: 3200.0, to_y: 370.0 }],
        ));
    }
    l
}

pub fn left_is_right() -> Level {
    let mut l = empty("Left Is Right", 2100.0, vec2(190.0, 390.0), door(1940.0, 420.0));
    l.platforms = vec![
        ground(-900.0, 420.0, 1830.0),
        ground(1020.0, 420.0, 1700.0),
        solid("", 1450.0, 372.0, 54.0, 48.0),
    ];
    l.spikes = vec![spikes(650.0, 398.0, 54.0, 22.0, Dir::Up)];
    let (wall, spawn) = chaser(195.0, 0.6);
    l.spikes.push(wall);
    l.triggers = vec![Zone::new(
        Rect::new(430.0, -200.0, 40.0, 700.0),
        Cond::Enter,
        vec![A::InvertControls(true), spawn],
    )];
    l
}

pub fn upside_downer() -> Level {
    let mut d = door(1760.0, 440.0);
    d.rect.y = 366.0;
    let mut l = empty("Upside Downer", 1920.0, vec2(70.0, 410.0), d);
    l.platforms = vec![
        left_wall(),
        solid("", -400.0, 440.0, 2800.0, 500.0),
        solid("", -400.0, -400.0, 2800.0, 500.0),
        solid("", 1870.0, -400.0, 500.0, 1300.0),
    ];
    l.spikes = vec![
        spikes(520.0, 418.0, 360.0, 22.0, Dir::Up),
        spikes(1090.0, 100.0, 780.0, 22.0, Dir::Down),
        spikes(1430.0, 418.0, 60.0, 22.0, Dir::Up),
    ];
    l.triggers = vec![
        Zone::new(Rect::new(310.0, 95.0, 208.0, 350.0), Cond::JumpIn, vec![A::FlipGravity]),
        Zone::new(Rect::new(890.0, 95.0, 198.0, 350.0), Cond::JumpIn, vec![A::FlipGravity]).after(0),
    ];
    l
}

pub fn trust_issues() -> Level {
    let mut l = empty("Trust Issues", 1550.0, vec2(470.0, 390.0), door(1390.0, 420.0));
    l.platforms = vec![
        left_wall(),
        solid("s1", 720.0, 428.0, 90.0, 400.0),
        solid("s2", 860.0, 428.0, 90.0, 400.0),
        solid("s3", 1000.0, 428.0, 250.0, 400.0),
        ground(-400.0, 420.0, 2400.0),
    ];
    let rise = |id, x, y| A::SlideEntity { id, path: vec![wp(0.0, x, y, 520.0, 0.0)] };
    l.triggers = vec![
        Zone::new(Rect::new(0.0, 0.0, 0.0, 0.0), Cond::TouchDoor, vec![A::MoveDoor { to: vec2(30.0, 346.0), speed: 700.0 }]),
        Zone::new(
            Rect::new(0.0, -200.0, 270.0, 700.0),
            Cond::Enter,
            vec![
                A::MoveDoor { to: vec2(1150.0, 146.0), speed: 820.0 },
                rise("s1", 720.0, 350.0),
                rise("s2", 860.0, 285.0),
                rise("s3", 1000.0, 220.0),
            ],
        )
        .after(0),
    ];
    l
}
