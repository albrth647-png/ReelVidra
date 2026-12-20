//! Unit tests for `src/loudness.rs`: known tone levels, gating, true peak
//! between samples, the limiter and accounting of channel weights.

use super::*;
use pretty_assertions::assert_eq;

const RATE: u32 = 48_000;

/// A sine of `amplitude` at `frequency` for `seconds`, at [`RATE`].
fn sine(seconds: f64, amplitude: f64, frequency: f64) -> Vec<f32> {
    let frames = (seconds * f64::from(RATE)).round() as usize;
    (0..frames)
        .map(|i| {
            let t = i as f64 / f64::from(RATE);
            (amplitude * (PI * 2.0 * frequency * t).sin()) as f32
        })
        .collect()
}

/// Every channel the same samples.
fn channels(samples: &[f32], count: usize) -> Sound {
    Sound::new(
        RATE,
        vec![samples.to_vec(); count],
        Speaker::default_layout(count),
    )
    .unwrap()
}

/// Stereo with `left` on the left and `right` on the right.
fn stereo(left: Vec<f32>, right: Vec<f32>) -> Sound {
    Sound::new(
        RATE,
        vec![left, right],
        vec![Speaker::FrontLeft, Speaker::FrontRight],
    )
    .unwrap()
}

#[test]
fn a_stereo_sine_reads_its_peak_level_less_a_twentieth() {
    let sound = channels(&sine(2.0, 0.1, 1000.0), 2);
    let loudness = measure(&sound);
    // A 1000 Hz stereo sine at -20 dBFS peak reads about -20 LUFS.
    assert!(
        (loudness.integrated + 20.05).abs() < 0.25,
        "{loudness:?}"
    );
    assert!((loudness.true_peak + 20.0).abs() < 0.2, "{loudness:?}");
}

#[test]
fn silence_empty_and_short_sounds_have_no_integrated_loudness() {
    let silence = channels(&vec![0.0; RATE as usize], 2);
    let measured = measure(&silence);
    assert_eq!(measured.integrated, f64::NEG_INFINITY);
    assert_eq!(measured.true_peak, f64::NEG_INFINITY);

    let empty = Sound::new(
        RATE,
        vec![Vec::new(), Vec::new()],
        Speaker::default_layout(2),
    )
    .unwrap();
    assert_eq!(measure(&empty).integrated, f64::NEG_INFINITY);

    // Shorter than one 400 ms block: no integrated loudness, but a peak.
    let short = channels(&sine(0.1, 0.5, 1000.0), 2);
    let measured = measure(&short);
    assert_eq!(measured.integrated, f64::NEG_INFINITY);
    assert!(measured.true_peak.is_finite(), "{measured:?}");
}

#[test]
fn silence_after_a_tone_does_not_change_its_loudness() {
    let tone = sine(2.0, 0.1, 1000.0);
    let alone = measure(&channels(&tone, 2));
    let mut padded = tone.clone();
    padded.extend(vec![0.0; 4 * RATE as usize]);
    let with_silence = measure(&channels(&padded, 2));
    assert!(
        (alone.integrated - with_silence.integrated).abs() < 0.1,
        "{alone:?} vs {with_silence:?}"
    );
}

#[test]
fn a_quiet_tone_does_not_drag_the_loud_one_down() {
    let loud = sine(2.0, 0.1, 1000.0);
    let quiet = sine(2.0, 0.02, 1000.0);
    let alone = measure(&channels(&loud, 2));
    let mut both = loud;
    both.extend(quiet);
    let measured = measure(&channels(&both, 2));
    // 14 LU down the quiet half is left out by the relative gate.
    assert!(
        (alone.integrated - measured.integrated).abs() < 0.2,
        "{alone:?} vs {measured:?}"
    );
}

#[test]
fn true_peak_sees_between_samples() {
    // A quarter-rate sine at 45 degrees: every sample is +-A/sqrt(2),
    // while the true peak is A.
    let amplitude = 0.9_f64;
    let frames = RATE as usize / 2;
    let samples: Vec<f32> = (0..frames)
        .map(|i| {
            let phase = PI / 2.0 * i as f64 + PI / 4.0;
            (amplitude * f64::sin(phase)) as f32
        })
        .collect();
    let sound = stereo(samples.clone(), samples);
    let expected = 20.0 * amplitude.log10();
    let measured = measure(&sound);
    assert!(
        (measured.true_peak - expected).abs() < 0.3,
        "{measured:?}, expected {expected}"
    );
    let sample_peak = 20.0 * (amplitude * (PI / 4.0).sin()).log10();
    assert!(measured.true_peak > sample_peak + 2.0, "{measured:?}");
}

#[test]
fn normalize_lifts_a_quiet_mix_to_the_target_without_overshoot() {
    let sound = channels(&sine(2.0, 0.05, 1000.0), 2);
    let out = normalize(&sound, -14.0, -1.0);
    let measured = measure(&out);
    assert!(
        (measured.integrated + 14.0).abs() < 0.2,
        "{measured:?}"
    );
    assert!(measured.true_peak <= -0.8, "{measured:?}");
}

#[test]
fn normalize_limits_a_peak_over_the_ceiling() {
    let mut samples = sine(2.0, 0.05, 1000.0);
    let start = RATE as usize - 720;
    for (i, sample) in samples.iter_mut().enumerate().skip(start).take(720) {
        let t = i as f64 / f64::from(RATE);
        *sample = (0.95 * (PI * 2.0 * 1000.0 * t).sin()) as f32;
    }
    let sound = stereo(samples.clone(), samples);
    let out = normalize(&sound, -14.0, -1.0);
    let measured = measure(&out);
    assert!(measured.integrated.is_finite());
    assert!(
        measured.integrated > -15.5 && measured.integrated < -12.5,
        "{measured:?}"
    );
    assert!(measured.true_peak <= -1.0 + 0.05, "{measured:?}");
    let peak = out
        .channels()
        .iter()
        .flatten()
        .fold(0.0_f32, |peak, s| peak.max(s.abs()));
    assert!(peak <= 10.0_f32.powf(-1.0 / 20.0) + 0.01, "{peak}");
}

#[test]
fn normalize_keeps_silence_and_empty_sounds_as_they_are() {
    let silence = channels(&vec![0.0; 4000], 2);
    assert_eq!(normalize(&silence, -14.0, -1.0), silence);
    let empty = Sound::new(
        RATE,
        vec![Vec::new(), Vec::new()],
        Speaker::default_layout(2),
    )
    .unwrap();
    assert_eq!(normalize(&empty, -14.0, -1.0), empty);
    assert_eq!(limited(&empty, 0.5), empty);
}

#[test]
fn channel_weights_follow_the_speakers_stand() {
    let frames = 2 * RATE as usize;
    let tone = sine(2.0, 0.1, 1000.0);
    let silent = vec![0.0_f32; frames];
    // Only the LFE channel plays: it counts for nothing.
    let lfe = Sound::new(
        RATE,
        vec![
            silent.clone(),
            silent.clone(),
            silent.clone(),
            tone.clone(),
            silent.clone(),
            silent,
        ],
        Speaker::default_layout(6),
    )
    .unwrap();
    assert_eq!(measure(&lfe).integrated, f64::NEG_INFINITY);
    assert!(measure(&lfe).true_peak.is_finite());
    // A back channel counts 1.41 times a front one: 1.49 LU louder.
    let silent = vec![0.0_f32; frames];
    let front = Sound::new(
        RATE,
        vec![tone.clone(), silent.clone()],
        vec![Speaker::FrontLeft, Speaker::FrontRight],
    )
    .unwrap();
    let back = Sound::new(
        RATE,
        vec![silent.clone(), silent.clone(), tone.clone(), silent],
        Speaker::default_layout(4),
    )
    .unwrap();
    let front_lufs = measure(&front).integrated;
    let back_lufs = measure(&back).integrated;
    assert!((back_lufs - front_lufs - 10.0 * 1.41_f64.log10()).abs() < 0.15);
}
