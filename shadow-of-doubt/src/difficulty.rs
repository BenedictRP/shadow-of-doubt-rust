//! Difficulty tiers: which levels each one plays, and how forgiving the rules are.

#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum Tier {
    Story,
    Easy,
    Normal,
    Hard,
    Nightmare,
}

#[derive(Clone, Copy, Debug)]
pub struct Rules {
    pub coyote: f32,
    pub buffer: f32,
    /// Multiplier on how fast traps and hazards move.
    pub trap_speed: f32,
    pub time_limited: bool,
    pub hints: bool,
}

impl Tier {
    pub const ALL: [Tier; 5] = [Tier::Story, Tier::Easy, Tier::Normal, Tier::Hard, Tier::Nightmare];

    pub fn name(self) -> &'static str {
        match self {
            Tier::Story => "STORY",
            Tier::Easy => "EASY",
            Tier::Normal => "NORMAL",
            Tier::Hard => "HARD",
            Tier::Nightmare => "NIGHTMARE",
        }
    }

    pub fn blurb(self) -> &'static str {
        match self {
            Tier::Story => "Levels 1-8. Slow traps, generous jumps, hints. For sightseeing.",
            Tier::Easy => "Levels 1-8. The original betrayal, as intended.",
            Tier::Normal => "Levels 9-12. New traps. They have learned from you.",
            Tier::Hard => "Levels 13-16. Faster traps, less coyote time, no mercy.",
            Tier::Nightmare => "All 16. Faster again, frame-tight jumps, and a countdown on every level.",
        }
    }

    /// Indices into `level::build` that make up a run of this tier.
    pub fn levels(self) -> std::ops::Range<usize> {
        match self {
            Tier::Story | Tier::Easy => 0..8,
            Tier::Normal => 8..12,
            Tier::Hard => 12..16,
            Tier::Nightmare => 0..16,
        }
    }

    pub fn rules(self) -> Rules {
        let r = |coyote, buffer, trap_speed| Rules { coyote, buffer, trap_speed, time_limited: false, hints: false };
        match self {
            Tier::Story => Rules { hints: true, ..r(0.18, 0.16, 0.75) },
            Tier::Easy => r(0.10, 0.10, 1.0),
            Tier::Normal => r(0.09, 0.09, 1.0),
            Tier::Hard => r(0.07, 0.08, 1.12),
            Tier::Nightmare => Rules { time_limited: true, ..r(0.05, 0.06, 1.18) },
        }
    }
}
