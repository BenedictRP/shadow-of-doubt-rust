//! Music and sound effects.
//!
//! Every sound has a synthesized default, so the game needs no asset files. To replace one,
//! drop a .ogg, .wav or .mp3 into `assets/audio/` named music, jump, death, trap, click or win.
//!
//! Synthesis and file decoding run on a background thread; the game loop only polls.

use std::fs::File;
use std::path::{Path, PathBuf};
use std::sync::mpsc::{channel, Receiver};

use macroquad::audio::{load_sound_from_bytes, play_sound, set_sound_volume, stop_sound, PlaySoundParams, Sound};

use crate::save::Settings;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Sfx {
    Jump,
    Death,
    Trap,
    Click,
    Win,
}

const NAMES: [&str; 6] = ["music", "jump", "death", "trap", "click", "win"];
const RATE: u32 = 44_100;

pub struct Audio {
    rx: Receiver<(usize, Vec<u8>)>,
    sounds: [Option<Sound>; 6],
    music_started: bool,
}

impl Audio {
    pub fn new() -> Self {
        let (tx, rx) = channel();
        std::thread::spawn(move || {
            // Effects first (they're tiny), music last.
            for i in [1, 2, 3, 4, 5, 0] {
                let wav = find_override(NAMES[i])
                    .and_then(|p| match decode_to_wav(&p) {
                        Ok(w) => Some(w),
                        Err(e) => {
                            eprintln!("audio: couldn't use {} ({e}); using the built-in sound", p.display());
                            None
                        }
                    })
                    .unwrap_or_else(|| wav_bytes(&synth(i), 1));
                if tx.send((i, wav)).is_err() {
                    return;
                }
            }
        });
        Self { rx, sounds: Default::default(), music_started: false }
    }

    /// Call once per frame. Picks up at most one finished sound.
    pub async fn poll(&mut self, s: &Settings) {
        if let Ok((i, wav)) = self.rx.try_recv() {
            if let Ok(sound) = load_sound_from_bytes(&wav).await {
                if i == 0 && !self.music_started {
                    // Always running; mute is just volume 0, so unmuting is seamless.
                    play_sound(&sound, PlaySoundParams { looped: true, volume: s.music_gain() });
                    self.music_started = true;
                }
                self.sounds[i] = Some(sound);
            }
        }
    }

    pub fn play(&self, sfx: Sfx, s: &Settings) {
        let volume = s.sfx_gain();
        if volume <= 0.0 {
            return;
        }
        if let Some(sound) = &self.sounds[sfx as usize + 1] {
            play_sound(sound, PlaySoundParams { looped: false, volume });
        }
    }

    /// Push new volumes to everything, including sounds that are already playing.
    pub fn apply(&self, s: &Settings) {
        for (i, sound) in self.sounds.iter().enumerate() {
            if let Some(sound) = sound {
                set_sound_volume(sound, if i == 0 { s.music_gain() } else { s.sfx_gain() });
            }
        }
    }

    pub fn silence_effects(&self) {
        for sound in self.sounds.iter().skip(1).flatten() {
            stop_sound(sound);
        }
    }
}

fn find_override(name: &str) -> Option<PathBuf> {
    let mut roots = vec![PathBuf::from("assets/audio"), Path::new(env!("CARGO_MANIFEST_DIR")).join("assets/audio")];
    if let Some(dir) = std::env::current_exe().ok().and_then(|p| p.parent().map(Path::to_path_buf)) {
        roots.push(dir.join("assets/audio"));
    }
    roots
        .iter()
        .flat_map(|r| ["ogg", "wav", "mp3"].map(|ext| r.join(format!("{name}.{ext}"))))
        .find(|p| p.is_file())
}

fn decode_to_wav(path: &Path) -> Result<Vec<u8>, String> {
    use symphonia::core::{audio::SampleBuffer, errors::Error, io::MediaSourceStream, probe::Hint};
    let err = |e: &dyn std::fmt::Display| e.to_string();
    let file = File::open(path).map_err(|e| err(&e))?;
    let mut hint = Hint::new();
    if let Some(ext) = path.extension().and_then(|e| e.to_str()) {
        hint.with_extension(ext);
    }
    let mut format = symphonia::default::get_probe()
        .format(&hint, MediaSourceStream::new(Box::new(file), Default::default()), &Default::default(), &Default::default())
        .map_err(|e| err(&e))?
        .format;
    let track = format.default_track().ok_or("no audio track")?;
    let id = track.id;
    let mut decoder = symphonia::default::get_codecs()
        .make(&track.codec_params, &Default::default())
        .map_err(|e| err(&e))?;

    let mut stereo: Vec<f32> = Vec::new();
    let mut rate = 0;
    loop {
        let packet = match format.next_packet() {
            Ok(p) => p,
            Err(Error::IoError(e)) if e.kind() == std::io::ErrorKind::UnexpectedEof => break,
            Err(e) => return Err(err(&e)),
        };
        if packet.track_id() != id {
            continue;
        }
        let decoded = match decoder.decode(&packet) {
            Ok(d) => d,
            Err(Error::DecodeError(_)) => continue,
            Err(e) => return Err(err(&e)),
        };
        let spec = *decoded.spec();
        rate = spec.rate;
        let ch = spec.channels.count();
        let mut buf = SampleBuffer::<f32>::new(decoded.capacity() as u64, spec);
        buf.copy_interleaved_ref(decoded);
        for frame in buf.samples().chunks_exact(ch.max(1)) {
            stereo.push(frame[0]);
            stereo.push(*frame.get(1).unwrap_or(&frame[0]));
        }
    }
    if stereo.is_empty() || rate == 0 {
        return Err("no audio in file".into());
    }

    // Linear resample to the mixer's rate.
    let frames = stereo.len() / 2;
    let out_frames = (frames as u64 * RATE as u64 / rate as u64) as usize;
    let mut out = Vec::with_capacity(out_frames * 2);
    for n in 0..out_frames {
        let t = n as f64 * rate as f64 / RATE as f64;
        let (a, f) = (t as usize, t.fract() as f32);
        let b = (a + 1).min(frames - 1);
        for c in 0..2 {
            out.push(stereo[a * 2 + c] * (1.0 - f) + stereo[b * 2 + c] * f);
        }
    }
    Ok(wav_bytes(&out, 2))
}

fn wav_bytes(samples: &[f32], channels: u16) -> Vec<u8> {
    let data_len = (samples.len() * 2) as u32;
    let mut v = Vec::with_capacity(44 + data_len as usize);
    v.extend(b"RIFF");
    v.extend((36 + data_len).to_le_bytes());
    v.extend(b"WAVEfmt ");
    v.extend(16u32.to_le_bytes());
    v.extend(1u16.to_le_bytes());
    v.extend(channels.to_le_bytes());
    v.extend(RATE.to_le_bytes());
    v.extend((RATE * channels as u32 * 2).to_le_bytes());
    v.extend((channels * 2).to_le_bytes());
    v.extend(16u16.to_le_bytes());
    v.extend(b"data");
    v.extend(data_len.to_le_bytes());
    for s in samples {
        v.extend(((s.clamp(-1.0, 1.0) * 32767.0) as i16).to_le_bytes());
    }
    v
}

fn synth(which: usize) -> Vec<f32> {
    use std::f32::consts::TAU;
    let sr = RATE as f32;
    let mut seed = 0x2545F491u32;
    let mut noise = move || {
        seed ^= seed << 13;
        seed ^= seed >> 17;
        seed ^= seed << 5;
        seed as f32 / u32::MAX as f32 * 2.0 - 1.0
    };
    let render = |secs: f32, f: &mut dyn FnMut(f32) -> f32| -> Vec<f32> {
        (0..(secs * sr) as usize).map(|i| f(i as f32 / sr)).collect()
    };
    match NAMES[which] {
        "jump" => render(0.16, &mut |t| (TAU * (260.0 * t + 900.0 * t * t)).sin() * (-t * 22.0).exp() * 0.22),
        "death" => render(0.55, &mut |t| {
            let thud = (TAU * (150.0 * t - 95.0 * t * t)).sin() * (-t * 7.0).exp() * 0.55;
            thud + noise() * (-t * 18.0).exp() * 0.35
        }),
        "trap" => {
            let mut low = 0.0f32;
            render(0.5, &mut |t| {
                low += (noise() - low) * 0.05;
                low * (t * 40.0).min(1.0) * (-t * 6.0).exp() * 1.6 + (TAU * 62.0 * t).sin() * (-t * 9.0).exp() * 0.3
            })
        }
        "click" => render(0.06, &mut |t| (TAU * 720.0 * t).sin() * (-t * 85.0).exp() * 0.25),
        "win" => render(1.3, &mut |t| {
            [220.0, 329.63, 440.0, 523.25]
                .iter()
                .enumerate()
                .map(|(k, hz)| {
                    let u = t - k as f32 * 0.13;
                    if u < 0.0 { 0.0 } else { (TAU * hz * u).sin() * (-u * 3.2).exp() * (u * 80.0).min(1.0) * 0.13 }
                })
                .sum()
        }),
        _ => {
            // 32-second loop: a low minor drone and a sparse music-box line.
            // All drone frequencies complete whole cycles in 32s, so the loop is seamless.
            let notes = [440.0, 523.25, 493.88, 329.63, 349.23, 440.0, 415.30, 329.63];
            render(32.0, &mut |t| {
                let snap = |hz: f32| (hz * 32.0).round() / 32.0;
                let swell = 0.65 + 0.35 * (TAU * t / 16.0).sin();
                let drone = [(55.0, 0.16), (82.41, 0.09), (110.3, 0.06), (130.81, 0.035)]
                    .iter()
                    .map(|&(hz, a)| (TAU * snap(hz) * t).sin() * a)
                    .sum::<f32>()
                    * swell;
                let beat = (t / 4.0) as usize;
                let u = t % 4.0;
                let hz = notes[beat % 8];
                let bell = ((TAU * hz * u).sin() + 0.3 * (TAU * hz * 2.76 * u).sin() * (-u * 4.0).exp())
                    * (-u * 1.9).exp()
                    * (u * 200.0).min(1.0)
                    * 0.085;
                drone + bell
            })
        }
    }
}
