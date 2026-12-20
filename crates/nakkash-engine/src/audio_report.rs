//! The audio report of `check` ([D231]): the voice layer missing, the voice
//! running past the scene, long silences in the voice, and the mix going
//! over full scale before mastering.
//!
//! [D231]: https://github.com/lefinehq/nakkash/blob/main/docs/design/decisions/D231-check-reports-audio-problems.md

use nakkash_audio::Sound;
use nakkash_format::{Address, Id};
use nakkash_query::{Code, Measure, Report, Severity, Unit, Violation};

/// The layer id the report takes as the voice.
pub const VOICE: &str = "voice";

/// How much longer than the scene a voice file may play before it is an
/// error, in seconds.
const OVERRUN_SECONDS: f64 = 0.05;

/// A silence in the voice longer than this is a warning, in seconds.
const SILENCE_SECONDS: f64 = 1.0;

/// The width of the windows the voice's level is measured in, in seconds.
const WINDOW_SECONDS: f64 = 0.05;

/// Level below which the voice counts as silent, in dBFS RMS.
const SILENT_DB: f64 = -50.0;

/// The address of the layer with `id`.
fn layer(id: &str) -> Address {
    Address::layer([id.parse::<Id>().expect("a validated layer id")])
}

/// The violation a warning about `address` makes over `first..=last`.
fn warning(code: Code, address: Address, first: u32, last: u32, measure: Measure) -> Violation {
    Violation {
        severity: Severity::Warning,
        code,
        address,
        first_frame: first,
        last_frame: last,
        measure,
        fix: None,
        with: None,
        copies: Vec::new(),
    }
}

/// The warning when the scene plays sound and no audio layer is `voice`.
pub(crate) fn missing(last: u32) -> Violation {
    warning(
        Code::AudioMissing,
        Address::scene(),
        0,
        last,
        Measure::Below {
            value: 0.0,
            limit: 1.0,
            unit: Unit::Number,
        },
    )
}

/// The error when the voice file of `sound` plays longer than the scene's
/// `scene_seconds`, and the warning for each silence of it longer than a
/// second, both added to `report`.
pub(crate) fn voice(sound: &Sound, scene_seconds: f64, fps: f64, report: &mut Report) {
    let seconds = sound.frames() as f64 / f64::from(sound.rate());
    if seconds > scene_seconds + OVERRUN_SECONDS {
        report.violations.push(Violation {
            severity: Severity::Error,
            code: Code::AudioOverrun,
            address: layer(VOICE),
            first_frame: (scene_seconds * fps) as u32,
            last_frame: (seconds * fps) as u32,
            measure: Measure::Above {
                value: seconds,
                limit: scene_seconds,
                unit: Unit::Seconds,
            },
            fix: None,
            with: None,
            copies: Vec::new(),
        });
    }
    let rate = f64::from(sound.rate());
    let window = (WINDOW_SECONDS * rate).round().max(1.0) as usize;
    let threshold = 10.0_f64.powf(SILENT_DB / 20.0);
    let frames = sound.frames();
    let channels = sound.channels();
    let rms = |from: usize, to: usize| -> f64 {
        let mut sum = 0.0_f64;
        let count = (to - from) * channels.len();
        for channel in channels {
            for s in &channel[from..to] {
                sum += f64::from(*s) * f64::from(*s);
            }
        }
        match count > 0 {
            true => (sum / count as f64).sqrt(),
            false => 0.0,
        }
    };
    let mut start = 0;
    let mut silent_from: Option<usize> = None;
    while start < frames {
        let end = (start + window).min(frames);
        let silent = rms(start, end) < threshold;
        match (silent, silent_from) {
            (true, None) => silent_from = Some(start),
            (false, Some(begin)) => {
                silence(begin, start, rate, fps, report);
                silent_from = None;
            }
            _ => {}
        }
        start = end;
    }
    if let Some(begin) = silent_from {
        silence(begin, frames, rate, fps, report);
    }
}

/// The warning for a silence from `begin` to `end` samples long enough to
/// report, when it is.
fn silence(begin: usize, end: usize, rate: f64, fps: f64, report: &mut Report) {
    let seconds = (end - begin) as f64 / rate;
    if seconds <= SILENCE_SECONDS {
        return;
    }
    let first = ((begin as f64 / rate) * fps) as u32;
    let last = ((end as f64 / rate) * fps) as u32;
    report.violations.push(warning(
        Code::AudioSilence,
        layer(VOICE),
        first,
        last,
        Measure::Above {
            value: seconds,
            limit: SILENCE_SECONDS,
            unit: Unit::Seconds,
        },
    ));
}

/// The warning when the mix `sound` goes over full scale, at the first
/// frame where it does.
pub(crate) fn clipping(sound: &Sound, fps: f64, report: &mut Report) {
    let mut peak = 0.0_f64;
    let mut at = usize::MAX;
    for channel in sound.channels() {
        for (n, s) in channel.iter().enumerate() {
            let value = f64::from(*s).abs();
            if value > 1.0 && value > peak {
                peak = value;
                at = at.min(n);
            }
        }
    }
    if at == usize::MAX {
        return;
    }
    let frame = (at as f64 / f64::from(sound.rate()) * fps) as u32;
    report.violations.push(warning(
        Code::AudioClip,
        Address::scene(),
        frame,
        frame,
        Measure::Above {
            value: peak,
            limit: 1.0,
            unit: Unit::Number,
        },
    ));
}

#[cfg(test)]
#[path = "../tests/unit/audio_report.rs"]
mod tests;
