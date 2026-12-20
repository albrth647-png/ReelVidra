use std::f64::consts::PI;

use super::{Ducking, duck};
use crate::{MIX_RATE, Sound, Speaker};

fn tone(seconds: f64, amplitude: f32, hz: f64) -> Sound {
    let frames = (seconds * f64::from(MIX_RATE)) as usize;
    let samples: Vec<f32> = (0..frames)
        .map(|n| {
            let t = n as f64 / f64::from(MIX_RATE);
            (amplitude as f64 * (2.0 * PI * hz * t).sin()) as f32
        })
        .collect();
    Sound::new(
        MIX_RATE,
        vec![samples.clone(), samples],
        vec![Speaker::FrontLeft, Speaker::FrontRight],
    )
    .unwrap()
}

fn rms(channel: &[f32], from: usize, to: usize) -> f64 {
    let to = to.min(channel.len());
    let sum: f64 = channel[from..to]
        .iter()
        .map(|s| f64::from(*s) * f64::from(*s))
        .sum();
    (sum / (to - from) as f64).sqrt()
}

#[test]
fn a_master_shorter_than_the_key_is_padded_with_the_keys_own_samples() {
    let key = tone(0.75, 0.3, 500.0);
    let master = tone(0.25, 0.1, 200.0);
    let out = duck(&key, &master, &Ducking::default());
    assert_eq!(out.frames(), key.frames());
    let tail = (0.4 * f64::from(MIX_RATE)) as usize;
    let last = (0.7 * f64::from(MIX_RATE)) as usize;
    let heard = rms(&out.channels()[0], tail, last);
    let own = rms(&key.channels()[0], tail, last);
    assert!((heard - own).abs() < 0.02, "{heard} {own}");
}

fn silent(seconds: f64) -> Sound {
    tone(seconds, 0.0, 1000.0)
}

#[test]
fn a_silent_key_leaves_the_master_alone() {
    let key = silent(1.0);
    let master = tone(1.0, 0.25, 440.0);
    let out = duck(&key, &master, &Ducking::default());
    for (a, b) in out.channels()[0].iter().zip(&master.channels()[0]) {
        assert!((a - b).abs() < 1e-6, "{a} {b}");
    }
}

#[test]
fn a_loud_key_pulls_the_master_down_to_the_depth() {
    let key = tone(1.0, 0.5, 1000.0);
    let master = tone(1.0, 0.25, 300.0);
    let settings = Ducking::default();
    let out = duck(&key, &master, &settings);
    // After the attack, (out - key) / master is the gain: the depth.
    let depth = 10.0_f64.powf(settings.depth_db / 20.0);
    let mut checked = 0;
    for n in (0.5 * f64::from(MIX_RATE)) as usize..(0.9 * f64::from(MIX_RATE)) as usize {
        let own = f64::from(master.channels()[0][n]);
        if own.abs() < 0.1 {
            continue;
        }
        let gain = (f64::from(out.channels()[0][n]) - f64::from(key.channels()[0][n])) / own;
        assert!((gain - depth).abs() < 0.02, "{n}: {gain} {depth}");
        checked += 1;
    }
    assert!(checked > 100);
}

#[test]
fn the_master_recovers_after_the_key_stops() {
    let key = tone(0.5, 0.5, 1000.0);
    let master = tone(2.0, 0.25, 300.0);
    let settings = Ducking::default();
    let out = duck(&key, &master, &settings);
    let flat = duck(
        &key,
        &master,
        &Ducking {
            depth_db: 0.0,
            ..settings
        },
    );
    let at = |start: f64, end: f64| {
        let from = (start * f64::from(MIX_RATE)) as usize;
        let to = (end * f64::from(MIX_RATE)) as usize;
        (
            rms(&out.channels()[0], from, to),
            rms(&flat.channels()[0], from, to),
        )
    };
    let (ducked, normal) = at(0.3, 0.45);
    assert!(ducked < normal * 0.92, "{ducked} {normal}");
    let (recovered, still) = at(1.5, 1.9);
    assert!(
        (recovered - still).abs() < still * 0.03,
        "{recovered} {still}"
    );
}

#[test]
fn zero_depth_sums_key_and_master_unchanged() {
    let key = tone(0.5, 0.2, 800.0);
    let master = tone(0.5, 0.1, 200.0);
    let out = duck(
        &key,
        &master,
        &Ducking {
            depth_db: 0.0,
            ..Ducking::default()
        },
    );
    for ((o, k), m) in out.channels()[0]
        .iter()
        .zip(&key.channels()[0])
        .zip(&master.channels()[0])
    {
        let expected = f64::from(*k) + f64::from(*m);
        assert!((f64::from(*o) - expected).abs() < 1e-5, "{o} {expected}");
    }
}

#[test]
fn the_result_is_as_long_as_the_longer_bus() {
    let key = tone(0.25, 0.5, 1000.0);
    let master = tone(0.75, 0.1, 300.0);
    let out = duck(&key, &master, &Ducking::default());
    assert_eq!(out.frames(), master.frames());
    assert_eq!(out.channels().len(), 2);
    let key = tone(1.0, 0.5, 1000.0);
    let master = tone(0.25, 0.1, 300.0);
    let out = duck(&key, &master, &Ducking::default());
    assert_eq!(out.frames(), key.frames());
}
