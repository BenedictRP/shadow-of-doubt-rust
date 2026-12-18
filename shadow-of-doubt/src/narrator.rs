//! The Narrator: sarcastic subtitles that react to what you do. Occasionally, he lies.

use macroquad::rand::gen_range;

use crate::level::{Variant, World};

pub struct Narrator {
    pub text: String,
    pub left: f32,
    idle: f32,
    quiet: f32,
    fake_death_stage: u8,
}

fn pick<'a>(lines: &[&'a str]) -> &'a str {
    lines[gen_range(0, lines.len())]
}

/// Opening line per level. `{}` is the player's name.
const OPENERS: [&str; 45] = [
    "Welcome, {}. It's a gap. You've seen a gap before.",
    "Three platforms. Very normal. I counted them myself.",
    "Read the sign, {}. I worked hard on that sign.",
    "Stairs. Even you can do stairs.",
    "I installed a helpful bridge for you. You're welcome.",
    "The door is right there, {}. I don't know what else you want.",
    "Floor. Ceiling. Try not to confuse them.",
    "An empty hallway. Truly, nothing to report.",
    "Keep moving, {}. That's not motivational. It's structural.",
    "It's only a few jumps, {}. Land wherever feels natural.",
    "I got you an elevator. Relax. Enjoy the ride.",
    "Take your time, {}. Nobody is behind you.",
    "Forecast says clear.",
    "Controls are completely normal today.",
    "Up, down. It's more of a social construct.",
    "That door has been through a lot, {}. Be gentle.",
    "I'll tell you when it's safe to move. Trust me.",
    "Oh look, a checkpoint. You should go touch it.",
    "I forgot to pay the electric bill.",
    "This is the tutorial, {}. Do what the sign says.",
    "Listen. I've been thinking. I owe you an apology.",
    "One of these doors loves you.",
    "They're a little shy. Don't stare. Or do.",
    "Your cameraman called in sick. I'm filling in.",
    "Sorry, {}, I think your computer is struggling.",
    "An easy one. I promise nothing will happen after you die.",
    "Are you sure about this level, {}?",
    "This is it, {}. The last one. I already wrote the credits.",
    "Watch your step. No, the other part of your step.",
    "Surprise quiz, {}. I hope you studied the floor.",
    "Low ceiling today.",
    "There's someone here to see you, {}.",
    "I wouldn't linger.",
    "I wrote you some encouraging messages. They're coming now.",
    "Whose hands are those, {}? Not yours.",
    "Getting there is easy, {}. I'd think about getting back.",
    "Good morning, {}. I made this one nice.",
    "Just some rocks, {}. Decorative.",
    "I'll warn you about this one. Character growth.",
    "I built the floor myself. On a budget.",
    "A real elevator, {}. I checked twice.",
    "This one wasn't my idea.",
    "The door's a bit anxious around new people.",
    "Last one, {}. Then bed.",
    "No more employees, {}. I'll do this one myself.",
];

impl Narrator {
    pub fn new() -> Self {
        Self { text: String::new(), left: 0.0, idle: 0.0, quiet: 0.0, fake_death_stage: 0 }
    }

    pub fn say(&mut self, line: &str, name: &str) {
        self.text = line.replace("{}", if name.is_empty() { "friend" } else { name });
        self.left = 2.6 + self.text.len() as f32 * 0.035;
        self.quiet = 6.0;
    }

    pub fn level_started(&mut self, index: usize, variant: Variant, first_attempt: bool, name: &str) {
        self.idle = 0.0;
        self.fake_death_stage = 0;
        match variant {
            Variant::Handmade => self.say("Fifty times, {}. FIFTY. I deleted it. Look what you made me do. I drew this by hand.", name),
            Variant::Learned if first_attempt => self.say("You looked comfortable here, {}. I fixed that.", name),
            _ if first_attempt => self.say(OPENERS[index], name),
            _ => {}
        }
    }

    pub fn died(&mut self, on_this_level: u32, name: &str) {
        match on_this_level {
            5 => self.say("Five. I'm not judging. I am writing it down.", name),
            10 => self.say("Ten deaths, {}. Should I call someone?", name),
            20 => self.say("Twenty. At this point it's performance art.", name),
            30 => self.say("Thirty. {}, I'm starting to take this personally.", name),
            40 => self.say("Forty. I'm warning you. Ten more and I do something drastic.", name),
            49 => self.say("Do NOT die again, {}. I mean it.", name),
            _ if gen_range(0, 100) < 22 => self.say(
                pick(&[
                    "Bold strategy.",
                    "I felt that from here.",
                    "Try jumping earlier. (I have no idea if that's true.)",
                    "Pro tip: hold right the entire time. Trust me.",
                    "That trap has a family, {}.",
                    "Again. But this time, with talent.",
                    "I'm saving that one for the highlight reel.",
                    "Have you considered chess?",
                    "The spikes send their regards.",
                    "It's safe now. I disabled it. (I did not disable it.)",
                ]),
                name,
            ),
            _ => {}
        }
    }

    pub fn won(&mut self, name: &str) {
        self.say(pick(&["Fine.", "That was luck, {}.", "I let you have that one.", "Ugh.", "Don't get used to it.", "Who told you?"]), name);
    }

    pub fn update(&mut self, dt: f32, w: &World, moving: bool, name: &str) {
        self.left = (self.left - dt).max(0.0);
        self.quiet -= dt;
        self.idle = if moving || w.freeze > 0.0 { 0.0 } else { self.idle + dt };
        if self.idle > 7.0 && self.quiet <= 0.0 && !w.level.extras.red_light {
            self.idle = 0.0;
            self.say(pick(&["Take your time. The spikes are salaried.", "Are you still there, {}?", "I can wait. I'm a subroutine.", "If you're waiting for it to be safe, I have news."]), name);
        }
        if w.fake_death {
            if self.fake_death_stage == 0 {
                self.fake_death_stage = 1;
                self.say("Oh no. {}? ...{}?", name);
            } else if self.fake_death_stage == 1 && w.freeze <= 0.05 {
                self.fake_death_stage = 2;
                self.say("kidding.", name);
            }
        }
    }
}
