//! Ranks and roasts.

use macroquad::rand::gen_range;

use crate::level::Cause;

fn pick<'a>(lines: &[&'a str]) -> &'a str {
    lines[gen_range(0, lines.len())]
}

pub fn rank(deaths: u32) -> (&'static str, &'static str) {
    match deaths {
        0 => ("CERTIFIED MENACE", pick(&["Zero deaths. Show us the hacks.", "The traps have filed a complaint against you.", "Untouchable. Insufferable."])),
        1..=3 => ("SUSPICIOUSLY COMPETENT", pick(&["You've played this before and we don't like it.", "A professional hazard dodger. Get a real job.", "Who snitched on the traps?"])),
        4..=9 => ("GIFTED PARANOIAC", pick(&["You trust nothing and no one. Healthy.", "Your therapist will love this run.", "You looked at a floor and said 'prove it'."])),
        10..=19 => ("CERTIFIED SPIKE MAGNET", pick(&["Questionable life choices, consistently executed.", "Gravity knows you by name.", "You saw the trap. You respected the trap. You hugged the trap."])),
        20..=39 => ("FULL-TIME RAGEBAIT VICTIM", pick(&["At this point the spikes are paying you rent.", "You took the bait, the hook, the line and the boat.", "Fool me once, shame on you. Fool me 27 times."])),
        40..=74 => ("FLOOR INSPECTION SPECIALIST", pick(&["You have personally verified that every floor is hard.", "OSHA would like a word.", "Your keyboard has requested a restraining order."])),
        75..=149 => ("ORGAN DONOR OF THE YEAR", pick(&["The respawn button needs a vacation.", "Historians will study this as a warning.", "You died so many times the ghost got tired."])),
        _ => ("ONE WITH THE SPIKES", pick(&["You are no longer playing the game. You are the content.", "Legally, you are now terrain.", "We added your name to the foundation. It's load-bearing."])),
    }
}

/// Short line shown right after a single death.
pub fn death_line(cause: Cause) -> &'static str {
    match cause {
        Cause::Spikes => pick(&["pointy.", "acupuncture, but committed", "those were sharp. who knew.", "you have been perforated", "kebab'd"]),
        Cause::Fall => pick(&["gravity: 1, you: 0", "that was not floor", "bold of you to assume ground", "see you downstairs", "skill issue (vertical)"]),
        Cause::Crushed => pick(&["you are now 2D. more 2D.", "flattened", "compressed to .zip", "pancake arc", "read the room. and the ceiling."]),
        Cause::Object => pick(&["killed by set dressing", "that had your name on it", "look up sometimes", "defeated by an object", "it wasn't even alive"]),
        Cause::TimeUp => pick(&["too slow", "the clock got you", "were you sightseeing?", "buffering..."]),
        Cause::GaveUp => pick(&["pressed R. we saw that.", "strategic surrender", "rage reset detected", "that one didn't count (it did)"]),
        Cause::Liar => pick(&["that was a lie :)", "it said green. it was not green.", "you believed text?", "trust issues loading..."]),
        Cause::Explosion => pick(&["progress saved!", "checkpoint reached (violently)", "that flag had plans"]),
        Cause::Gullible => pick(&["shield activated", "you pressed it. you actually pressed it.", "reading is dangerous"]),
        Cause::Teeth => pick(&["that was not a door", "wrong door. mouth.", "chomp"]),
    }
}

/// Extra observation for the summary screen, based on what killed them most.
pub fn cause_line(counts: &[(Cause, u32)]) -> Option<&'static str> {
    let &(cause, n) = counts.iter().max_by_key(|(_, n)| *n)?;
    if n == 0 {
        return None;
    }
    Some(match cause {
        Cause::Spikes => "Cause of death: an unresolved romance with spikes.",
        Cause::Fall => "Cause of death: a fundamental misunderstanding of floors.",
        Cause::Crushed => "Cause of death: poor ceiling awareness.",
        Cause::Object => "Cause of death: losing fights to inanimate objects.",
        Cause::TimeUp => "Cause of death: taking in the scenery.",
        Cause::GaveUp => "Cause of death: the R key. That was self-inflicted.",
        Cause::Liar => "Cause of death: believing what you read.",
        Cause::Explosion => "Cause of death: optimism about checkpoints.",
        Cause::Gullible => "Cause of death: following instructions.",
        Cause::Teeth => "Cause of death: walking into a mouth.",
    })
}

pub fn pace_line(secs: f64, levels: usize) -> &'static str {
    match secs / levels as f64 {
        t if t < 12.0 => "Pace: did you even blink?",
        t if t < 30.0 => "Pace: brisk, like someone fleeing a crime.",
        t if t < 75.0 => "Pace: a scenic tour of your own failures.",
        t if t < 180.0 => "Pace: glaciers have filed for copyright.",
        _ => "Pace: we assumed you had moved away.",
    }
}
