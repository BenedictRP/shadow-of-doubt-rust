//! Difficulty tiers: which levels each one plays, and how forgiving the rules are.

#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum Tier {
    Story,
    Easy,
    Normal,
    Hard,
    Nightmare,
    Liars,
    Paranoia,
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
    pub const ALL: [Tier; 7] = [Tier::Story, Tier::Easy, Tier::Normal, Tier::Hard, Tier::Nightmare, Tier::Liars, Tier::Paranoia];

    pub fn name(self) -> &'static str {
        match self {
            Tier::Story => "STORY",
            Tier::Easy => "EASY",
            Tier::Normal => "NORMAL",
            Tier::Hard => "HARD",
            Tier::Nightmare => "NIGHTMARE",
            Tier::Liars => "LIARS",
            Tier::Paranoia => "PARANOIA",
        }
    }

    pub fn blurb(self) -> &'static str {
        match self {
            Tier::Story => "Levels 1-8. Slow traps, generous jumps, hints. For sightseeing.",
            Tier::Easy => "Levels 1-8. The original betrayal, as intended.",
            Tier::Normal => "Levels 9-12. Faster traps, and the floor bites back when you land.",
            Tier::Hard => "Levels 13-16. Much faster traps, almost no coyote time, no mercy.",
            Tier::Nightmare => "Levels 29-36. Eight levels found nowhere else. Frame-tight, on a countdown.",
            Tier::Liars => "Levels 17-22. Nothing on screen is obligated to tell you the truth.",
            Tier::Paranoia => "Levels 23-28. It's not paranoia if the game is actually out to get you.",
        }
    }

    /// Indices into `level::build` that make up a run of this tier.
    pub fn levels(self) -> std::ops::Range<usize> {
        match self {
            Tier::Story | Tier::Easy => 0..8,
            Tier::Normal => 8..12,
            Tier::Hard => 12..16,
            Tier::Nightmare => 28..36,
            Tier::Liars => 16..22,
            Tier::Paranoia => 22..28,
        }
    }

    pub fn rules(self) -> Rules {
        let r = |coyote, buffer, trap_speed| Rules { coyote, buffer, trap_speed, time_limited: false, hints: false };
        match self {
            Tier::Story => Rules { hints: true, ..r(0.18, 0.16, 0.75) },
            Tier::Easy => r(0.10, 0.10, 1.0),
            Tier::Normal => r(0.06, 0.06, 1.15),
            Tier::Hard => r(0.045, 0.05, 1.22),
            Tier::Nightmare => Rules { time_limited: true, ..r(0.035, 0.04, 1.25) },
            Tier::Liars | Tier::Paranoia => Rules { time_limited: true, ..r(0.09, 0.09, 1.0) },
        }
    }
}
