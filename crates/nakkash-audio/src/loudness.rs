//! EBU R128 programme loudness and true peak, and a lookahead limiter
//! ([D229]).
//!
//! [`measure`] gives a sound's integrated loudness in LUFS, gated as
//! ITU-R BS.1770-4 says, and its largest true peak in dBTP, found with 4x
//! oversampling. [`normalize`] scales a sound to a target loudness and
//! limits its peaks to a ceiling.
//!
//! [D229]: https://github.com/lefinehq/nakkash/blob/main/docs/design/decisions/D229-loudness-is-measured-and-limited-in-rust.md

use std::collections::VecDeque;
use std::f64::consts::PI;

use crate::{Sound, Speaker};

/// The silence gate of EBU R128, in LUFS.
const ABSOLUTE_GATE: f64 = -70.0;
/// Blocks quieter than this many LU below the programme are left out.
const RELATIVE_GATE: f64 = -10.0;
/// Phases between samples the true-peak meter looks at.
const OVERSAMPLING: usize = 4;
/// Half-width of the interpolation kernel, in samples.
const TAPS: i32 = 8;
/// How far before a peak the limiter starts to pull the gain down.
const LOOKAHEAD_SECONDS: f64 = 0.005;
/// The time constant the gain recovers with after a peak.
const RELEASE_SECONDS: f64 = 0.08;

/// How loud a sound is: its integrated loudness and its largest true peak.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Loudness {
    /// Programme loudness in LUFS (ITU-R BS.1770-4, EBU R128); negative
    /// infinity for silence or a sound shorter than one 400 ms block.
    pub integrated: f64,
    /// Largest true peak in dBTP, found with 4x oversampling; negative
    /// infinity for silence.
    pub true_peak: f64,
}

/// A second-order section, run as a direct form II transposed filter.
#[derive(Clone, Copy)]
struct Biquad {
    /// Numerator coefficients.
    b: [f64; 3],
    /// Denominator coefficients, without the leading 1.
    a: [f64; 2],
}

impl Biquad {
    /// `input` through the section.
    fn run<T: Copy + Into<f64>>(&self, input: &[T]) -> Vec<f64> {
        let mut out = Vec::with_capacity(input.len());
        let (mut z1, mut z2) = (0.0_f64, 0.0_f64);
        for &sample in input {
            let x: f64 = sample.into();
            let y = self.b[0] * x + z1;
            z1 = self.b[1] * x - self.a[0] * y + z2;
            z2 = self.b[2] * x - self.a[1] * y;
            out.push(y);
        }
        out
    }
}

/// The two K-weighting sections of BS.1770 at `rate` samples a second: the
/// high shelf and the RLB high-pass.
fn k_weighting(rate: f64) -> [Biquad; 2] {
    let shelf = {
        let (f0, g, q) = (
            1_681.974_450_955_533,
            3.999_843_853_973_347,
            0.707_175_236_955_419_6,
        );
        let k = (PI * f0 / rate).tan();
        let vh = 10.0_f64.powf(g / 20.0);
        let vb = vh.powf(0.499_666_774_154_541_6);
        let a0 = 1.0 + k / q + k * k;
        Biquad {
            b: [
                (vh + vb * k / q + k * k) / a0,
                2.0 * (k * k - vh) / a0,
                (vh - vb * k / q + k * k) / a0,
            ],
            a: [2.0 * (k * k - 1.0) / a0, (1.0 - k / q + k * k) / a0],
        }
    };
    let high_pass = {
        let (f0, q) = (38.135_470_876_024_44, 0.500_327_037_323_877_3);
        let k = (PI * f0 / rate).tan();
        let a0 = 1.0 + k / q + k * k;
        Biquad {
            b: [1.0 / a0, -2.0 / a0, 1.0 / a0],
            a: [2.0 * (k * k - 1.0) / a0, (1.0 - k / q + k * k) / a0],
        }
    };
    [shelf, high_pass]
}

/// The loudness in LUFS of a channel-summed mean square `energy`.
fn lufs(energy: f64) -> f64 {
    match energy > 0.0 {
        true => -0.691 + 10.0 * energy.log10(),
        false => f64::NEG_INFINITY,
    }
}

/// How much one channel of `speaker` counts in the loudness sum.
fn weight(speaker: Speaker) -> f64 {
    match speaker {
        Speaker::LowFrequency => 0.0,
        Speaker::BackLeft | Speaker::BackRight | Speaker::SideLeft | Speaker::SideRight => 1.41,
        _ => 1.0,
    }
}

/// One phase of the interpolation kernel: `2 * TAPS` weights whose sum is
/// 1, so a constant stays constant.
fn interpolation(phase: usize) -> [f64; (2 * TAPS) as usize] {
    let frac = phase as f64 / OVERSAMPLING as f64;
    let mut weights = [0.0_f64; (2 * TAPS) as usize];
    let mut total = 0.0;
    for (i, tap) in (-TAPS + 1..=TAPS).enumerate() {
        let d = frac - f64::from(tap);
        let sinc = match d == 0.0 {
            true => 1.0,
            false => (PI * d).sin() / (PI * d),
        };
        let window = 0.5 * (1.0 + (PI * d / f64::from(TAPS)).cos());
        weights[i] = sinc * window;
        total += weights[i];
    }
    for w in &mut weights {
        *w /= total;
    }
    weights
}

/// The largest true peak of `sound`, as a linear amplitude: every sample
/// and every phase between samples, through a Hann-windowed sinc.
fn true_peak_linear(sound: &Sound) -> f64 {
    let phases: Vec<[f64; (2 * TAPS) as usize]> = (1..OVERSAMPLING).map(interpolation).collect();
    let mut peak = 0.0_f64;
    for channel in sound.channels() {
        let frames = channel.len();
        for i in 0..frames {
            peak = peak.max(f64::from(channel[i]).abs());
            for weights in &phases {
                let mut acc = 0.0_f64;
                for (j, w) in weights.iter().enumerate() {
                    let idx = i as isize - (TAPS - 1) as isize + j as isize;
                    if idx >= 0 && (idx as usize) < frames {
                        acc += f64::from(channel[idx as usize]) * w;
                    }
                }
                peak = peak.max(acc.abs());
            }
        }
    }
    peak
}

/// Measures `sound`: integrated loudness in LUFS and true peak in dBTP.
#[must_use]
pub fn measure(sound: &Sound) -> Loudness {
    let rate = f64::from(sound.rate());
    let frames = sound.frames();
    let block = (0.4 * rate).round() as usize;
    let hop = (0.1 * rate).round() as usize;
    let filters = k_weighting(rate);
    let mut energies: Vec<f64> = Vec::new();
    if block > 0 && hop > 0 && frames >= block {
        let count = (frames - block) / hop + 1;
        energies = vec![0.0_f64; count];
        for (channel, speaker) in sound.channels().iter().zip(sound.speakers()) {
            let w = weight(*speaker);
            if w == 0.0 {
                continue;
            }
            let filtered = filters[1].run(&filters[0].run(channel));
            let mut prefix = Vec::with_capacity(filtered.len() + 1);
            prefix.push(0.0_f64);
            let mut sum = 0.0_f64;
            for y in filtered {
                sum += y * y;
                prefix.push(sum);
            }
            for (i, energy) in energies.iter_mut().enumerate() {
                let start = i * hop;
                *energy += w * (prefix[start + block] - prefix[start]) / block as f64;
            }
        }
    }
    let integrated = integrated(&energies);
    Loudness {
        integrated,
        true_peak: 20.0 * true_peak_linear(sound).log10(),
    }
}

/// The gated integrated loudness of the block `energies`.
fn integrated(energies: &[f64]) -> f64 {
    let kept: Vec<f64> = energies
        .iter()
        .copied()
        .filter(|e| lufs(*e) > ABSOLUTE_GATE)
        .collect();
    if kept.is_empty() {
        return f64::NEG_INFINITY;
    }
    let mean = kept.iter().sum::<f64>() / kept.len() as f64;
    let threshold = mean * 10.0_f64.powf(RELATIVE_GATE / 10.0);
    let gated: Vec<f64> = kept.iter().copied().filter(|e| *e > threshold).collect();
    match gated.is_empty() {
        true => f64::NEG_INFINITY,
        false => lufs(gated.iter().sum::<f64>() / gated.len() as f64),
    }
}

/// `sound`'s channels, each sample scaled by `gain`.
fn gained(sound: &Sound, gain: f64) -> Sound {
    let channels = sound
        .channels()
        .iter()
        .map(|channel| {
            channel
                .iter()
                .map(|s| (f64::from(*s) * gain) as f32)
                .collect()
        })
        .collect();
    Sound {
        rate: sound.rate(),
        channels,
        speakers: sound.speakers().to_vec(),
    }
}

/// `sound` with sample peaks above `ceiling` (linear) brought under it:
/// the required gain of every frame is smoothed over a lookahead window
/// and recovers with a release time constant after each peak.
fn limited(sound: &Sound, ceiling: f64) -> Sound {
    let frames = sound.frames();
    if frames == 0 {
        return sound.clone();
    }
    let window = ((f64::from(sound.rate()) * LOOKAHEAD_SECONDS).round() as usize).max(1);
    let mut required = vec![1.0_f64; frames];
    let mut over = false;
    for (n, need) in required.iter_mut().enumerate() {
        let peak = sound
            .channels()
            .iter()
            .map(|c| f64::from(c[n]).abs())
            .fold(0.0_f64, f64::max);
        if peak > ceiling {
            *need = ceiling / peak;
            over = true;
        }
    }
    if !over {
        return sound.clone();
    }
    // Minimum of `required` over the next `window` frames: the gain is
    // already down before a peak arrives.
    let mut padded = vec![1.0_f64; frames + window];
    padded[..frames].copy_from_slice(&required);
    let mut look = vec![1.0_f64; frames];
    let mut queue: VecDeque<usize> = VecDeque::new();
    for (i, value) in padded.iter().enumerate() {
        while let Some(&back) = queue.back() {
            if padded[back] >= *value {
                queue.pop_back();
            } else {
                break;
            }
        }
        queue.push_back(i);
        while let Some(&front) = queue.front() {
            if front + window <= i {
                queue.pop_front();
            } else {
                break;
            }
        }
        if i + 1 >= window && i + 1 - window < frames {
            look[i + 1 - window] = padded[*queue.front().expect("the window just pushed")];
        }
    }
    // Average the minimum over the window for a smooth attack, then let
    // the gain recover with the release time constant.
    let mut prefix = Vec::with_capacity(frames + 1);
    prefix.push(0.0_f64);
    let mut sum = 0.0_f64;
    for g in &look {
        sum += *g;
        prefix.push(sum);
    }
    let coeff = 1.0 - (-1.0 / (RELEASE_SECONDS * f64::from(sound.rate()))).exp();
    let mut gains = vec![1.0_f64; frames];
    let mut previous = 1.0_f64;
    for n in 0..frames {
        let first = (n + 1).saturating_sub(window);
        let counted = (n + 1 - first) as f64;
        let missing = window as f64 - counted;
        let attack = (prefix[n + 1] - prefix[first] + missing) / window as f64;
        let gain = match attack < previous {
            true => attack,
            false => previous + (attack - previous) * coeff,
        };
        gains[n] = gain;
        previous = gain;
    }
    let channels = sound
        .channels()
        .iter()
        .map(|channel| {
            channel
                .iter()
                .zip(&gains)
                .map(|(s, g)| (f64::from(*s) * g) as f32)
                .collect()
        })
        .collect();
    Sound {
        rate: sound.rate(),
        channels,
        speakers: sound.speakers().to_vec(),
    }
}

/// `sound` brought to `target_lufs` and limited under `ceiling_dbtp`, a
/// true-peak ceiling. A silent or too-short sound is returned as it is.
#[must_use]
pub fn normalize(sound: &Sound, target_lufs: f64, ceiling_dbtp: f64) -> Sound {
    let measured = measure(sound);
    if !measured.integrated.is_finite() || !measured.true_peak.is_finite() {
        return sound.clone();
    }
    let ceiling = 10.0_f64.powf(ceiling_dbtp / 20.0);
    let gain = 10.0_f64.powf((target_lufs - measured.integrated) / 20.0);
    let base = gained(sound, gain);
    let mut sample_ceiling = ceiling;
    let mut out = limited(&base, sample_ceiling);
    for _ in 0..3 {
        let peak = true_peak_linear(&out);
        if peak <= ceiling * 1.000_001 {
            break;
        }
        sample_ceiling *= ceiling / peak;
        out = limited(&base, sample_ceiling);
    }
    out
}

#[cfg(test)]
#[path = "../tests/unit/loudness.rs"]
mod tests;
