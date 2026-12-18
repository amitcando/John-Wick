//! Original one-shot cues. Silence between events, including in menus.
use john_wick::Cue::{self, *};
use macroquad::audio::*;
use std::{collections::HashMap, f32::consts::TAU};
const RATE: usize = 44100;
const CUES: [Cue; 15] = [
    Outcry,
    Shot(0),
    Shot(1),
    Shot(2),
    Shot(3),
    Shot(4),
    Reload,
    Switch,
    Impact,
    Strike,
    Blast,
    Step,
    Menu,
    Boss,
    Victory,
];

// Exponentially decaying pitch, integrated to keep the oscillator phase continuous.
fn hit(t: f32, hz: f32, drop: f32, decay: f32) -> f32 {
    if t < 0. {
        return 0.;
    }
    let phase = hz * t + drop * (1. - (-60. * t).exp()) / 60.;
    (TAU * phase).sin() * (-decay * t).exp()
}
fn metal(t: f32, f: f32) -> f32 {
    0.34 * hit(t, f, 500., 91.)
        + 0.19 * hit(t, 2.37 * f, 70., 54.)
        + 0.11 * hit(t, 4.6 * f, 0., 32.)
}
fn chord(t: f32, hz: f32) -> f32 {
    if t < 0. {
        return 0.;
    }
    (1. - (-36. * t).exp()) * (hit(t, hz, 0., 2.5) + 0.37 * hit(t, hz * 2.006, 0., 3.7))
}
fn render(cue: Cue) -> Vec<i16> {
    let ms = match cue {
        Shot(w) => [430, 640, 230, 780, 490][w],
        Reload => 820,
        Switch => 210,
        Step => 135,
        Menu => 180,
        Blast => 1400,
        Boss | Victory => 2100,
        Outcry => 1720,
        _ => 370,
    };
    let mut voice = Voice::default();
    let mut seed = 0x91ab05du32;
    let mut body = 0.;
    let mut air = 0.;
    let n = RATE * ms / 1000;
    let mut samples = Vec::with_capacity(n);
    for i in 0..n {
        let t = i as f32 / RATE as f32;
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        let white = seed as i32 as f32 / 2147483648.;
        body += 0.034 * (white - body);
        air += 0.33 * (white - air);
        let x = match cue {
            Outcry => voice.sample(t, white),
            Shot(w) => {
                let base = [109., 74., 146., 54., 91.][w];
                let d = [29., 17., 44., 12., 22.][w];
                let crack = 0.72 * (white - air) * (-185. * t).exp();
                let punch =
                    0.67 * hit(t, base, 350., d) + 0.28 * hit(t, base * 1.83, 618., d * 1.6);
                let tail = (1.55 * body + 0.36 * air) * (-d * 0.65 * t).exp();
                let bolt = 0.28 * metal(t - 0.042, 811.);
                (crack + punch + tail + bolt) * [0.86, 1., 0.64, 1., 0.9][w]
            }
            Reload => {
                metal(t, 473.)
                    + 0.7 * metal(t - 0.078, 921.)
                    + metal(t - 0.39, 330.)
                    + 0.52 * hit(t - 0.39, 128., 255., 38.)
                    + metal(t - 0.63, 689.)
                    + metal(t - 0.71, 441.)
            }
            Switch => 0.68 * metal(t, 570.) + 0.78 * metal(t - 0.086, 320.),
            Impact => {
                0.72 * hit(t, 68., 238., 16.)
                    + 0.31 * hit(t, 158., 420., 36.)
                    + body * (-27. * t).exp()
            }
            Strike => {
                air * (1. - (-55. * t).exp()) * (-22. * t).exp()
                    + 0.6 * hit(t - 0.074, 94., 316., 29.)
            }
            Blast => {
                0.84 * hit(t, 46., 197., 5.7)
                    + body * 2.5 * (-4. * t).exp()
                    + air * 0.8 * (-16. * t).exp()
                    + 0.27 * hit(t - 0.109, 68., 170., 9.)
            }
            Step => 0.23 * hit(t, 114., 75., 39.) + 0.48 * body * (-30. * t).exp(),
            Menu => 0.27 * metal(t, 630.) + 0.24 * hit(t, 190., 130., 32.),
            Boss => {
                0.55 * hit(t, 58., 105., 4.)
                    + 0.23 * (chord(t, 116.54) + chord(t - 0.16, 123.47) + chord(t - 0.43, 87.31))
            }
            Victory => {
                0.28 * (chord(t, 146.83)
                    + chord(t - 0.14, 220.)
                    + chord(t - 0.28, 293.66)
                    + chord(t - 0.48, 369.99))
            }
        };
        // Early reflections follow the transient, then fade into silence.
        let reflect = |delay| {
            if i >= delay {
                samples[i - delay] as f32 / 32768.
            } else {
                0.
            }
        };
        let room = match cue {
            Shot(_) | Blast | Boss | Victory => 0.22 * reflect(2257) + 0.13 * reflect(3889),
            _ => 0.,
        };
        let fade = (i as f32 / 14.).min(1.) * ((n - 1 - i) as f32 / 800.).min(1.);
        samples.push(((0.74 * x.tanh() + room) * fade * 30000.).round() as i16)
    }
    samples
}
fn wave(pcm: &[i16]) -> Vec<u8> {
    let size = pcm.len() as u32 * 2;
    let mut out = b"RIFF".to_vec();
    for word in [
        size + 36,
        u32::from_le_bytes(*b"WAVE"),
        u32::from_le_bytes(*b"fmt "),
        16,
        65537,
        RATE as u32,
        2 * RATE as u32,
        1048578,
        u32::from_le_bytes(*b"data"),
        size,
    ] {
        out.extend(word.to_le_bytes())
    }
    for sample in pcm {
        out.extend(sample.to_le_bytes())
    }
    out
}
pub struct Mixer(HashMap<Cue, Sound>);
impl Mixer {
    pub async fn new() -> Self {
        let mut sounds = HashMap::new();
        for cue in CUES {
            if let Ok(sound) = load_sound_from_bytes(&wave(&render(cue))).await {
                sounds.insert(cue, sound);
            }
        }
        Self(sounds)
    }
    pub fn play(&self, cue: Cue, settings: &[u8; 20]) {
        let volume = cue.volume(settings);
        if volume > 0.
            && let Some(s) = self.0.get(&cue)
        {
            play_sound(
                s,
                PlaySoundParams {
                    looped: false,
                    volume,
                },
            )
        }
    }
}
// A strained open vowel. Two separate pitch contours share a single non-looping clip.
#[derive(Default)]
struct Voice {
    phase: f32,
    filters: [[f32; 2]; 4],
}
impl Voice {
    fn sample(&mut self, t: f32, noise: f32) -> f32 {
        let Some((index, &(start, end))) = john_wick::CRY_TIMES
            .iter()
            .enumerate()
            .find(|(_, span)| t >= span.0 && t < span.1)
        else {
            return 0.;
        };
        let u = (t - start) / (end - start);
        let lift = (u * 15.).min(1.);
        let pitch = if index == 0 {
            162. + lift * 124. - u * u * 119.
        } else {
            145. + lift * 113. - u * u * 148.
        };
        self.phase += pitch * (1. + 0.042 * (TAU * 6.3 * t).sin() + noise * 0.07) / RATE as f32;
        let phase = self.phase.fract();
        let source = if phase < 0.38 {
            (TAU * phase / 0.76).sin()
        } else {
            0.
        };
        let rasp = 0.24 * (self.phase * std::f32::consts::PI).sin();
        let pulse = (source - 0.24) * (1. + rasp) + noise * 0.095;
        let mut out = 0.;
        for (state, (freq, width, gain)) in self.filters.iter_mut().zip([
            (840. - u * 200., 120., 1.),
            (1240. + u * 90., 155., 0.83),
            (2620., 240., 0.58),
            (3430., 310., 0.33),
        ]) {
            let radius = (-std::f32::consts::PI * width / RATE as f32).exp();
            let next = (1. - radius) * pulse
                + 2. * radius * (TAU * freq / RATE as f32).cos() * state[0]
                - radius * radius * state[1];
            *state = [next, state[0]];
            out += next * gain;
        }
        let envelope = (u * 24.).min(1.) * ((1. - u) * 4.2).min(1.);
        (out * 2.6).tanh() * 0.86 * envelope
    }
}
#[cfg(test)]
#[test]
fn two_distinct_cries() {
    let samples = render(Outcry);
    let mut audible = false;
    let mut count = 0;
    for block in samples.chunks(RATE / 50) {
        let active = block.iter().any(|x| x.unsigned_abs() > 300);
        if active && !audible {
            count += 1
        }
        audible = active;
    }
    assert_eq!(count, 2);
    std::fs::write("target/outcry.wav", wave(&samples)).unwrap();
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn clips_are_bounded_and_fade_out() {
        for cue in CUES {
            let pcm = render(cue);
            assert!(pcm.len() < RATE * 3);
            assert_eq!(pcm.first(), Some(&0));
            assert_eq!(pcm.last(), Some(&0));
            let peak = pcm.iter().map(|v| v.unsigned_abs()).max().unwrap();
            assert!((1000..30000).contains(&peak), "{cue:?} {peak}");
            assert_eq!(wave(&pcm).len(), 44 + pcm.len() * 2);
        }
    }
    #[test]
    fn independent_mutes() {
        for c in CUES {
            assert_eq!(c.volume(&[0; 20]), 0.);
        }
        let mut v = [10; 20];
        v[1] = 0;
        v[3] = 0;
        assert_eq!(Victory.volume(&v), 0.);
        assert_eq!(Step.volume(&v), 0.);
        assert_eq!(Shot(1).volume(&v), 1.);
        v[0] = 0;
        assert_eq!(Blast.volume(&v), 0.);
    }
    #[test]
    fn preview() {
        let mut pcm = vec![];
        for cue in [
            Menu,
            Switch,
            Shot(0),
            Shot(1),
            Shot(2),
            Shot(3),
            Shot(4),
            Reload,
            Strike,
            Impact,
            Blast,
            Victory,
        ] {
            pcm.extend(render(cue));
            pcm.extend(vec![0; RATE / 8]);
        }
        std::fs::write("target/effects-preview.wav", wave(&pcm)).unwrap();
    }
}
