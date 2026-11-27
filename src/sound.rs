//! 1-bit "beeper" style sound effects synthesised at start-up (no asset files).
use macroquad::audio::{load_sound_from_bytes, play_sound, PlaySoundParams, Sound};

const SR: u32 = 22050;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Sfx {
    Jump,
    Land,
    Thud,
    Swing,
    Clash,
    Hit,
    Hurt,
    Die,
    Pickup,
    Potion,
    Gate,
    Crash,
    Door,
    Victory,
    Tune,
    Blip,
    Thunder,
}

struct Synth {
    out: Vec<f32>,
    seed: u32,
}

impl Synth {
    fn new() -> Self {
        Synth { out: Vec::new(), seed: 0x1234_5678 }
    }
    /// Square wave sweeping linearly from f0 to f1.
    fn sweep(&mut self, f0: f32, f1: f32, dur: f32, vol: f32) -> &mut Self {
        let n = (dur * SR as f32) as usize;
        let mut ph = 0.0f32;
        for i in 0..n {
            let t = i as f32 / n.max(1) as f32;
            let f = f0 + (f1 - f0) * t;
            ph = (ph + f / SR as f32).fract();
            let env = 1.0 - t * 0.3;
            self.out.push(if ph < 0.5 { vol * env } else { -vol * env });
        }
        self
    }
    fn noise(&mut self, dur: f32, vol: f32, hold: usize) -> &mut Self {
        let n = (dur * SR as f32) as usize;
        let mut v = 0.0;
        for i in 0..n {
            if i % hold.max(1) == 0 {
                self.seed ^= self.seed << 13;
                self.seed ^= self.seed >> 17;
                self.seed ^= self.seed << 5;
                v = if self.seed & 1 == 0 { vol } else { -vol };
            }
            let env = 1.0 - i as f32 / n as f32;
            self.out.push(v * env);
        }
        self
    }
    fn rest(&mut self, dur: f32) -> &mut Self {
        let n = (dur * SR as f32) as usize;
        self.out.extend(std::iter::repeat(0.0).take(n));
        self
    }
    fn notes(&mut self, notes: &[(f32, f32)], vol: f32) -> &mut Self {
        for &(f, d) in notes {
            if f <= 0.0 {
                self.rest(d);
            } else {
                self.sweep(f, f, d * 0.88, vol);
                self.rest(d * 0.12);
            }
        }
        self
    }
    fn wav(&self) -> Vec<u8> {
        let data_len = (self.out.len() * 2) as u32;
        let mut b = Vec::with_capacity(44 + data_len as usize);
        b.extend_from_slice(b"RIFF");
        b.extend_from_slice(&(36 + data_len).to_le_bytes());
        b.extend_from_slice(b"WAVEfmt ");
        b.extend_from_slice(&16u32.to_le_bytes());
        b.extend_from_slice(&1u16.to_le_bytes()); // PCM
        b.extend_from_slice(&1u16.to_le_bytes()); // mono
        b.extend_from_slice(&SR.to_le_bytes());
        b.extend_from_slice(&(SR * 2).to_le_bytes());
        b.extend_from_slice(&2u16.to_le_bytes());
        b.extend_from_slice(&16u16.to_le_bytes());
        b.extend_from_slice(b"data");
        b.extend_from_slice(&data_len.to_le_bytes());
        for s in &self.out {
            let v = (s.clamp(-1.0, 1.0) * 32000.0) as i16;
            b.extend_from_slice(&v.to_le_bytes());
        }
        b
    }
}

// note frequencies
const A3: f32 = 220.0;
const C4: f32 = 261.6;
const D4: f32 = 293.7;
const E4: f32 = 329.6;
const F4: f32 = 349.2;
const G4: f32 = 392.0;
const GS4: f32 = 415.3;
const A4: f32 = 440.0;
const B4: f32 = 493.9;
const C5: f32 = 523.3;
const D5: f32 = 587.3;
const E5: f32 = 659.3;

fn build(s: Sfx) -> Vec<u8> {
    synth_of(s).wav()
}

fn synth_of(s: Sfx) -> Synth {
    let mut y = Synth::new();
    match s {
        Sfx::Jump => y.sweep(200.0, 700.0, 0.09, 0.22),
        Sfx::Land => y.noise(0.05, 0.25, 40),
        Sfx::Thud => y.noise(0.18, 0.35, 70),
        Sfx::Swing => y.noise(0.10, 0.18, 6),
        Sfx::Clash => y.sweep(2400.0, 1800.0, 0.04, 0.2).sweep(3000.0, 2600.0, 0.05, 0.15),
        Sfx::Hit => y.noise(0.06, 0.3, 12).sweep(300.0, 90.0, 0.10, 0.25),
        Sfx::Hurt => y.sweep(500.0, 150.0, 0.18, 0.25),
        Sfx::Die => y.sweep(400.0, 40.0, 0.9, 0.25),
        Sfx::Pickup => y.notes(&[(C5, 0.06), (E5, 0.06), (C5 * 1.5, 0.06), (C5 * 2.0, 0.1)], 0.18),
        Sfx::Potion => y.sweep(300.0, 900.0, 0.12, 0.18).sweep(300.0, 900.0, 0.12, 0.18),
        Sfx::Gate => y.noise(0.4, 0.15, 160),
        Sfx::Crash => y.noise(0.3, 0.35, 25),
        Sfx::Door => y.sweep(90.0, 60.0, 0.5, 0.25),
        Sfx::Blip => y.sweep(1200.0, 1200.0, 0.03, 0.15),
        Sfx::Thunder => y.noise(0.15, 0.4, 20).noise(1.3, 0.3, 140),
        Sfx::Victory => y.notes(
            &[(G4, 0.12), (C5, 0.12), (E5, 0.12), (G4 * 2.0, 0.36), (E5, 0.12), (G4 * 2.0, 0.6)],
            0.2,
        ),
        // Original short title melody in A minor.
        Sfx::Tune => y.notes(
            &[
                (A4, 0.18), (C5, 0.18), (E5, 0.36), (D5, 0.18), (C5, 0.18), (B4, 0.36),
                (A4, 0.18), (GS4, 0.18), (A4, 0.18), (B4, 0.18), (E4, 0.54), (0.0, 0.18),
                (F4, 0.18), (A4, 0.18), (C5, 0.36), (B4, 0.18), (A4, 0.18), (G4, 0.36),
                (F4, 0.18), (E4, 0.18), (D4, 0.18), (C4, 0.18), (A3, 0.18), (E4, 0.18), (A3, 0.72),
            ],
            0.16,
        ),
    };
    y
}

pub struct Audio {
    sounds: Vec<(Sfx, Sound)>,
    pub muted: bool,
}

impl Audio {
    pub async fn new() -> Audio {
        use Sfx::*;
        let all = [
            Jump, Land, Thud, Swing, Clash, Hit, Hurt, Die, Pickup, Potion, Gate, Crash, Door, Victory, Tune,
            Blip, Thunder,
        ];
        let mut sounds = Vec::new();
        for s in all {
            if let Ok(snd) = load_sound_from_bytes(&build(s)).await {
                sounds.push((s, snd));
            }
        }
        Audio { sounds, muted: false }
    }

    pub fn play(&self, s: Sfx) {
        if self.muted {
            return;
        }
        if let Some((_, snd)) = self.sounds.iter().find(|(k, _)| *k == s) {
            play_sound(snd, PlaySoundParams { looped: false, volume: 0.6 });
        }
    }
}

/// Soundtrack for the presentation video: the title tune softened and looped as a music bed,
/// a slow bass line under it, and the game's sound effects mixed in at their exact times.
#[allow(dead_code)]
pub fn soundtrack(duration: f32, events: &[(f32, Sfx)]) -> Vec<u8> {
    let n = (duration * SR as f32) as usize;
    let mut mix = vec![0.0f32; n];
    // music bed
    let tune = synth_of(Sfx::Tune).out;
    let mut pos = (SR as f32 * 0.5) as usize;
    while pos < n {
        for (i, v) in tune.iter().enumerate() {
            if pos + i < n {
                mix[pos + i] += v * 0.55;
            }
        }
        pos += tune.len() + SR as usize;
    }
    // bass: A - F - C - E, one note every two seconds
    let bass = [110.0f32, 87.3, 130.8, 82.4];
    for (k, chunk) in mix.chunks_mut(SR as usize * 2).enumerate() {
        let f = bass[k % 4];
        for (i, v) in chunk.iter_mut().enumerate() {
            let t = i as f32 / SR as f32;
            let env = (1.0 - t / 2.0).max(0.0) * 0.08;
            *v += (t * f * std::f32::consts::TAU).sin() * env;
        }
    }
    // sound effects
    for (t, s) in events {
        let fx = synth_of(*s).out;
        let start = (t * SR as f32) as usize;
        let vol = if *s == Sfx::Thunder { 0.9 } else { 0.7 };
        for (i, v) in fx.iter().enumerate() {
            if start + i < n {
                mix[start + i] += v * vol;
            }
        }
    }
    // soften the 1-bit harshness with a gentle low-pass, fade in/out
    let mut lp = 0.0;
    for (i, v) in mix.iter_mut().enumerate() {
        lp += (*v - lp) * 0.35;
        let fade = (i as f32 / SR as f32).min((n - i) as f32 / SR as f32 / 2.0).min(1.0);
        *v = (lp * fade).clamp(-1.0, 1.0);
    }
    Synth { out: mix, seed: 1 }.wav()
}
