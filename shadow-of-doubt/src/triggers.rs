//! Data-driven traps: an invisible AABB `TriggerZone` + a condition + a list of `TriggerAction`s.

use macroquad::math::{Rect, Vec2};

use crate::level::{Level, Motion, Waypoint, World};
use crate::player::hits;

/// Everything a trap can do to the world. Entities are addressed by string id.
#[derive(Clone, Debug)]
pub enum TriggerAction {
    /// Make a platform or moving hazard fall until its top edge reaches `to_y`.
    DropPlatform { id: &'static str, delay: f32, speed: f32, accel: f32, to_y: f32 },
    /// Send a platform or moving hazard along a series of waypoints.
    SlideEntity { id: &'static str, path: Vec<Waypoint> },
    /// Turn left/right inversion on or off.
    InvertControls(bool),
    /// Invert the direction of gravity.
    FlipGravity,
    /// Activate a (hidden) spike group, which then travels at `vel` after `delay`.
    SpawnSpikes { id: &'static str, delay: f32, vel: Vec2 },
    /// Make the exit door run to a new position (top-left corner).
    MoveDoor { to: Vec2, speed: f32 },
    /// Rip a HUD label off the screen: it wobbles, then becomes the hazard `id`.
    DropHudElement { id: &'static str, wobble: f32, accel: f32, to_y: f32 },
    /// Make hidden spikes punch out of the floor. They become deadly after `arm` seconds.
    PopSpikes { id: &'static str, arm: f32 },
    /// Lock the player in place (traps keep moving). With `fake_death`, it plays dead.
    Freeze { delay: f32, secs: f32, fake_death: bool },
    /// Reveal that something which looked deadly was only scenery.
    FakeHazard { id: &'static str },
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Cond {
    /// Player's hitbox overlaps the zone.
    Enter,
    /// Player starts a jump while overlapping the zone.
    JumpIn,
    /// Player is standing on the platform with this id (and overlaps the zone).
    StandOn(&'static str),
    /// Player touches the exit door (the zone is ignored).
    TouchDoor,
    /// Player lands (was airborne, now grounded) inside the zone.
    Land,
}

#[derive(Clone, Debug)]
pub struct TriggerZone {
    pub rect: Rect,
    pub cond: Cond,
    pub actions: Vec<TriggerAction>,
    pub fired: bool,
    /// Index of another trigger that must have fired before this one is armed.
    pub after: Option<usize>,
}

impl TriggerZone {
    pub fn new(rect: Rect, cond: Cond, actions: Vec<TriggerAction>) -> Self {
        Self { rect, cond, actions, fired: false, after: None }
    }

    pub fn after(mut self, index: usize) -> Self {
        self.after = Some(index);
        self
    }
}

pub fn process(w: &mut World, jumped: bool) {
    let body = w.player.rect();
    let touching_door = w.level.door.touches(body);
    let mut pending = Vec::new();

    let fired: Vec<bool> = w.level.triggers.iter().map(|t| t.fired).collect();
    for t in w.level.triggers.iter_mut().filter(|t| !t.fired && t.after.is_none_or(|i| fired[i])) {
        let hit = match t.cond {
            Cond::Enter => hits(&t.rect, &body),
            Cond::JumpIn => jumped && hits(&t.rect, &body),
            Cond::StandOn(id) => w.player.standing_on == Some(id) && hits(&t.rect, &body),
            Cond::TouchDoor => touching_door,
            Cond::Land => w.landed && hits(&t.rect, &body),
        };
        if hit {
            t.fired = true;
            pending.extend(t.actions.iter().cloned());
        }
    }

    w.trap_fired |= !pending.is_empty();
    for a in pending {
        apply(w, a);
    }
}

fn set_motion(level: &mut Level, id: &str, motion: Motion) {
    for p in level.platforms.iter_mut().filter(|p| p.id == id) {
        p.motion = motion.clone();
    }
    for h in level.moving_hazards.iter_mut().filter(|h| h.id == id) {
        h.motion = motion.clone();
        h.active = true;
    }
}

fn apply(w: &mut World, action: TriggerAction) {
    match action {
        TriggerAction::DropPlatform { id, delay, speed, accel, to_y } => {
            let x = w
                .level
                .platforms
                .iter()
                .find(|p| p.id == id)
                .map(|p| p.rect.x)
                .or_else(|| w.level.moving_hazards.iter().find(|h| h.id == id).map(|h| h.rect.x));
            if let Some(x) = x {
                let path = vec![Waypoint { delay, to: Vec2::new(x, to_y), speed, accel }];
                set_motion(&mut w.level, id, Motion::new(path));
            }
            w.rumble = w.rumble.max(0.18);
        }
        TriggerAction::SlideEntity { id, path } => set_motion(&mut w.level, id, Motion::new(path)),
        TriggerAction::InvertControls(on) => w.player.inverted = on,
        TriggerAction::FlipGravity => {
            w.player.gravity_dir = -w.player.gravity_dir;
            w.player.vel.y = 0.0;
            w.player.jumping = false;
            w.player.coyote = 0.0;
            w.player.grounded = false;
            w.rumble = w.rumble.max(0.2);
        }
        TriggerAction::SpawnSpikes { id, delay, vel } => {
            for s in w.level.spikes.iter_mut().filter(|s| s.id == id) {
                s.active = true;
                s.delay = delay;
                s.vel = vel;
            }
            w.rumble = w.rumble.max(0.35);
        }
        TriggerAction::MoveDoor { to, speed } => {
            w.level.door.target = Some(to);
            w.level.door.speed = speed;
        }
        TriggerAction::DropHudElement { id, wobble, accel, to_y } => {
            for h in w.level.moving_hazards.iter_mut().filter(|h| h.id == id) {
                h.active = true;
                h.arming = wobble;
                h.arming_total = wobble;
                let to = Vec2::new(h.rect.x, to_y);
                h.motion = Motion::new(vec![Waypoint { delay: wobble, to, speed: 40.0, accel }]);
            }
        }
        TriggerAction::PopSpikes { id, arm } => {
            for s in w.level.spikes.iter_mut().filter(|s| s.id == id) {
                s.active = true;
                s.arm = arm;
                s.arm_total = arm;
            }
            w.rumble = w.rumble.max(0.15);
        }
        TriggerAction::Freeze { delay, secs, fake_death } => {
            w.freeze_delay = delay;
            w.freeze = secs;
            w.fake_death = fake_death;
        }
        TriggerAction::FakeHazard { id } => {
            for f in w.level.fake_elements.iter_mut().filter(|f| f.id == id) {
                f.revealed = true;
            }
        }
    }
}
