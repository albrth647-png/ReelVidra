//! Unit tests for `src/audio_report.rs`.

use std::f64::consts::TAU;

use nakkash_audio::{MIX_RATE, Sound, Speaker};
use nakkash_query::{Code, Report, Severity};

use super::{clipping, missing, voice};

/// `seconds` of stereo sound whose first channel follows `amplitude`, in
/// samples from `sample(n)`.
fn sound(seconds: f64, sample: impl Fn(usize) -> f32) -> Sound {
    let frames = (seconds * f64::from(MIX_RATE)) as usize;
    let channel: Vec<f32> = (0..frames).map(sample).collect();
    Sound::new(
        MIX_RATE,
        vec![channel.clone(), channel],
        vec![Speaker::FrontLeft, Speaker::FrontRight],
    )
    .unwrap()
}

fn tone(seconds: f64, amplitude: f64) -> Sound {
    sound(seconds, |n| {
        (amplitude * (TAU * 440.0 * n as f64 / f64::from(MIX_RATE)).sin()) as f32
    })
}

#[test]
fn a_tone_within_the_scene_has_nothing_to_report() {
    let mut report = Report::default();
    voice(&tone(1.5, 0.5), 2.0, 30.0, &mut report);
    clipping(&tone(1.5, 0.5), 30.0, &mut report);
    assert!(report.violations.is_empty(), "{report}");
}

#[test]
fn a_long_silence_in_the_voice_is_a_warning() {
    let mut report = Report::default();
    voice(&sound(2.5, |_| 0.0), 2.5, 10.0, &mut report);
    let silence: Vec<_> = report
        .violations
        .iter()
        .filter(|v| v.code == Code::AudioSilence)
        .collect();
    assert_eq!(silence.len(), 1, "{report}");
    assert_eq!(silence[0].severity, Severity::Warning);
    assert!(silence[0].last_frame > silence[0].first_frame);
}

#[test]
fn a_voice_longer_than_the_scene_is_an_error() {
    let mut report = Report::default();
    voice(&tone(3.0, 0.5), 2.0, 10.0, &mut report);
    let overrun: Vec<_> = report
        .violations
        .iter()
        .filter(|v| v.code == Code::AudioOverrun)
        .collect();
    assert_eq!(overrun.len(), 1, "{report}");
    assert_eq!(overrun[0].severity, Severity::Error);
}

#[test]
fn a_mix_over_full_scale_is_a_warning() {
    let mut report = Report::default();
    let loud = sound(0.5, |n| match n == 24_000 {
        true => 1.5,
        false => 0.0,
    });
    clipping(&loud, 10.0, &mut report);
    assert_eq!(report.violations.len(), 1, "{report}");
    let clip = &report.violations[0];
    assert_eq!(clip.code, Code::AudioClip);
    assert_eq!(clip.severity, Severity::Warning);
    assert_eq!((clip.first_frame, clip.last_frame), (5, 5));
}

#[test]
fn a_scene_with_sound_and_no_voice_is_a_warning_at_the_scene() {
    let missing = missing(29);
    assert_eq!(missing.code, Code::AudioMissing);
    assert_eq!(missing.severity, Severity::Warning);
    assert!(missing.address.is_scene());
    assert_eq!(missing.last_frame, 29);
}
