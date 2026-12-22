//! The sound effects and the music, computed here and played through PulseAudio.
//!
//! A thread mixes them. It keeps a stream open only while something sounds, and sleeps
//! the rest of the time.

use std::cell::Cell;
use std::f32::consts::TAU;
use std::sync::mpsc::{self, Receiver, Sender, TryRecvError};
use std::thread;

use gtk::glib;
use pulse::def::BufferAttr;
use pulse::error::PAErr;
use pulse::sample::{Format, Spec};
use pulse::stream::Direction;
use pulse_simple::Simple;

const RATE: u32 = 24_000;
/// Samples mixed at once, 20 ms.
const CHUNK: usize = 480;
const MUSIC_VOLUME: f32 = 0.5;
/// The music comes and goes over this many samples, so that it never clicks.
const FADE: f32 = 1_200.0;

#[derive(Clone, Copy, Debug)]
pub enum Sound {
    Rotate,
    Land,
    /// One to four lines at once.
    Lines(usize),
    Blast,
    Power,
    Panic,
    Achievement,
    GameOver,
}

enum Message {
    Play(Sound),
    Music(bool),
}

pub struct Speaker {
    messages: Sender<Message>,
    music: Cell<bool>,
}

impl Speaker {
    pub fn new() -> Self {
        let (messages, received) = mpsc::channel();
        thread::spawn(move || run(&received));
        Self {
            messages,
            music: Cell::new(false),
        }
    }

    pub fn play(&self, sound: Sound) {
        self.send(Message::Play(sound));
    }

    pub fn set_music(&self, on: bool) {
        if self.music.replace(on) != on {
            self.send(Message::Music(on));
        }
    }

    /// The thread ends, once it has said why, when there is no sound server: the game
    /// goes on in silence.
    fn send(&self, message: Message) {
        drop(self.messages.send(message));
    }
}

fn run(received: &Receiver<Message>) {
    let mut mixer = Mixer::default();
    while let Ok(message) = received.recv() {
        mixer.take(message);
        if mixer.is_silent() {
            continue;
        }
        let stream = match open() {
            Ok(stream) => stream,
            Err(error) => {
                glib::g_warning!("bigblocks", "No sound: {error}");
                return;
            }
        };
        // The server may be restarting: the next message opens another stream.
        if let Err(error) = sound(&stream, &mut mixer, received) {
            glib::g_warning!("bigblocks", "Sound interrupted: {error}");
        }
    }
}

fn open() -> Result<Simple, PAErr> {
    let spec = Spec {
        format: Format::S16le,
        channels: 1,
        rate: RATE,
    };
    let chunk_bytes = (CHUNK * 2) as u32;
    let buffer = BufferAttr {
        maxlength: u32::MAX,
        tlength: chunk_bytes * 3,
        prebuf: u32::MAX,
        minreq: chunk_bytes,
        fragsize: u32::MAX,
    };
    Simple::new(
        None,
        "Big Blocks",
        Direction::Playback,
        None,
        "Big Blocks",
        &spec,
        None,
        Some(&buffer),
    )
}

/// Plays until there is nothing left to hear, or the speaker is gone.
fn sound(stream: &Simple, mixer: &mut Mixer, received: &Receiver<Message>) -> Result<(), PAErr> {
    while !mixer.is_silent() {
        loop {
            match received.try_recv() {
                Ok(message) => mixer.take(message),
                Err(TryRecvError::Empty) => break,
                Err(TryRecvError::Disconnected) => return Ok(()),
            }
        }
        stream.write(&mixer.mix())?;
    }
    stream.drain()
}

#[derive(Default)]
struct Mixer {
    /// The effects still sounding, each with the next sample to play.
    effects: Vec<(Vec<f32>, usize)>,
    music: Vec<i16>,
    music_at: usize,
    music_on: bool,
    /// From 0 to 1.
    music_level: f32,
}

impl Mixer {
    fn take(&mut self, message: Message) {
        match message {
            Message::Play(sound) => self.effects.push((effect(sound), 0)),
            Message::Music(on) => {
                self.music_on = on;
                if on && self.music.is_empty() {
                    self.music = music();
                }
            }
        }
    }

    fn is_silent(&self) -> bool {
        self.effects.is_empty() && !self.music_on && self.music_level <= 0.0
    }

    fn mix(&mut self) -> [u8; CHUNK * 2] {
        let mut mixed = [0.0; CHUNK];
        if self.music_on || self.music_level > 0.0 {
            let step = if self.music_on { 1.0 } else { -1.0 } / FADE;
            for sample in &mut mixed {
                self.music_level = (self.music_level + step).clamp(0.0, 1.0);
                *sample = f32::from(self.music[self.music_at]) / f32::from(i16::MAX)
                    * self.music_level
                    * MUSIC_VOLUME;
                self.music_at = (self.music_at + 1) % self.music.len();
            }
        }
        self.effects.retain_mut(|(samples, at)| {
            for (sum, sample) in mixed.iter_mut().zip(&samples[*at..]) {
                *sum += sample;
            }
            *at = (*at + CHUNK).min(samples.len());
            *at < samples.len()
        });
        let mut bytes = [0; CHUNK * 2];
        for (pair, sample) in bytes.as_chunks_mut::<2>().0.iter_mut().zip(mixed) {
            // `tanh` rounds off a peak where several sounds meet.
            *pair = to_i16(sample.tanh()).to_le_bytes();
        }
        bytes
    }
}

fn to_i16(sample: f32) -> i16 {
    (sample * f32::from(i16::MAX)) as i16
}

/// Adds a note that starts at `start` seconds. `overtones` is how many odd harmonics
/// follow the fundamental: none is a flute, a few an old console.
fn note(track: &mut [f32], start: f32, seconds: f32, pitch: f32, volume: f32, overtones: u8) {
    let rate = RATE as f32;
    let frequency = 440.0 * ((pitch - 69.0) / 12.0).exp2();
    let first = (start * rate) as usize;
    let length = (seconds * rate) as usize;
    for (index, sample) in track.iter_mut().skip(first).take(length).enumerate() {
        let time = index as f32 / rate;
        let left = 1.0 - index as f32 / length as f32;
        let attack = (time * 200.0).min(1.0);
        let wave: f32 = (0..=overtones)
            .map(|step| f32::from(step * 2 + 1))
            .map(|harmonic| (TAU * (frequency * harmonic * time).fract()).sin() / harmonic)
            .sum();
        *sample += wave * volume * attack * left * left;
    }
}

/// Adds a rumble: noise that gets duller as it fades.
fn rumble(track: &mut [f32], volume: f32) {
    let length = track.len() as f32;
    let mut state = 0x02F6_E2B1_u32;
    let mut level = 0.0;
    for (index, sample) in track.iter_mut().enumerate() {
        state ^= state << 13;
        state ^= state >> 17;
        state ^= state << 5;
        let white = state as f32 / u32::MAX as f32 * 2.0 - 1.0;
        let left = 1.0 - index as f32 / length;
        level += (white - level) * (0.04 + 0.3 * left * left);
        *sample += level * volume * left * left;
    }
}

fn silence(seconds: f32) -> Vec<f32> {
    vec![0.0; (seconds * RATE as f32) as usize]
}

fn effect(sound: Sound) -> Vec<f32> {
    match sound {
        Sound::Rotate => tune(&[76.0], 0.05, 0.05, 0.10),
        Sound::Land => {
            let mut track = silence(0.12);
            note(&mut track, 0.0, 0.12, 40.0, 0.45, 1);
            rumble(&mut track, 0.25);
            track
        }
        Sound::Lines(count) => {
            const CHORD: [f32; 5] = [72.0, 76.0, 79.0, 84.0, 88.0];
            tune(&CHORD[..=count.min(4)], 0.07, 0.25, 0.22)
        }
        Sound::Blast => {
            let mut track = silence(0.9);
            rumble(&mut track, 1.1);
            note(&mut track, 0.0, 0.5, 33.0, 0.6, 1);
            track
        }
        Sound::Power => {
            let rising: [f32; 12] = std::array::from_fn(|step| 60.0 + step as f32 * 2.0);
            let mut track = tune(&rising, 0.04, 0.3, 0.16);
            rumble(&mut track, 0.7);
            track
        }
        Sound::Panic => tune(&[57.0, 51.0, 57.0, 51.0], 0.14, 0.14, 0.28),
        Sound::Achievement => tune(&[79.0, 84.0, 83.0, 84.0, 91.0], 0.09, 0.35, 0.18),
        Sound::GameOver => tune(&[67.0, 64.0, 60.0, 55.0, 48.0], 0.18, 0.5, 0.25),
    }
}

/// Notes `gap` seconds apart, each ringing for `ring`.
fn tune(pitches: &[f32], gap: f32, ring: f32, volume: f32) -> Vec<f32> {
    let mut track = silence(gap * (pitches.len() - 1) as f32 + ring);
    for (index, &pitch) in pitches.iter().enumerate() {
        note(&mut track, index as f32 * gap, ring, pitch, volume, 2);
    }
    track
}

/// A loop of sixteen bars: the melody, then the accompaniment alone with an answer in
/// its last bars. Pitches are MIDI numbers, one for each eighth note, 0 for a rest.
fn music() -> Vec<i16> {
    const EIGHTH: f32 = 0.23;
    /// The root of each bar, and whether its chord is minor.
    const CHORDS: [(u8, bool); 8] = [
        (45, true),
        (41, false),
        (48, false),
        (43, false),
        (45, true),
        (41, false),
        (50, true),
        (40, false),
    ];
    const MELODY: [[u8; 8]; 16] = [
        [76, 0, 72, 74, 76, 0, 81, 0],
        [79, 77, 0, 72, 77, 0, 76, 74],
        [72, 0, 76, 79, 84, 0, 79, 76],
        [74, 0, 71, 74, 79, 0, 74, 0],
        [76, 0, 72, 74, 76, 81, 83, 84],
        [81, 0, 77, 0, 81, 79, 77, 76],
        [74, 77, 81, 0, 77, 74, 72, 74],
        [71, 0, 74, 71, 68, 0, 71, 0],
        [69, 0, 0, 0, 0, 0, 0, 0],
        [0; 8],
        [0; 8],
        [0, 0, 0, 0, 74, 76, 77, 79],
        [81, 0, 0, 76, 0, 0, 72, 0],
        [77, 0, 0, 72, 0, 0, 69, 0],
        [74, 0, 77, 0, 81, 0, 77, 74],
        [76, 0, 74, 0, 71, 0, 68, 71],
    ];
    let mut track = silence(EIGHTH * 8.0 * MELODY.len() as f32);
    for (bar, melody) in MELODY.iter().enumerate() {
        let (root, minor) = CHORDS[bar % CHORDS.len()];
        let third = if minor { 3 } else { 4 };
        let arpeggio = [0, 7, 12, 12 + third, 19, 12 + third, 12, 7];
        for (beat, (&pitch, step)) in melody.iter().zip(arpeggio).enumerate() {
            let start = (bar * 8 + beat) as f32 * EIGHTH;
            if pitch > 0 {
                note(&mut track, start, EIGHTH * 1.8, pitch.into(), 0.26, 2);
            }
            let chord = f32::from(root + 12 + step);
            note(&mut track, start, EIGHTH * 1.4, chord, 0.13, 1);
            if beat % 4 == 0 {
                note(&mut track, start, EIGHTH * 3.0, root.into(), 0.34, 1);
            }
        }
    }
    track
        .into_iter()
        .map(|sample| to_i16(sample.tanh()))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mixer_falls_silent() {
        let mut mixer = Mixer::default();
        mixer.take(Message::Play(Sound::Rotate));
        mixer.take(Message::Music(true));
        assert!((0..50).any(|_| mixer.mix().iter().any(|&byte| byte != 0)));
        assert!(!mixer.is_silent());
        mixer.take(Message::Music(false));
        for _ in 0..4 {
            mixer.mix();
        }
        assert!(mixer.is_silent());
    }
}
