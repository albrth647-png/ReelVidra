//! Sidechain ducking ([D230]): the music and effects of one bus drop their
//! gain while a key bus (the voice) sounds above a level, with an attack and
//! a release.
//!
//! [D230]: https://github.com/lefinehq/nakkash/blob/main/docs/design/decisions/D230-music-ducks-under-the-voice.md

use crate::Sound;

/// Time constant of the key's level follower, in seconds.
const LEVEL_SECONDS: f64 = 0.01;

/// How deep and how fast a bus ducks under its key.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Ducking {
    /// Gain while the key sounds, in dB; 0 leaves the bus at its own level.
    pub depth_db: f64,
    /// Time the gain takes to drop when the key starts, in seconds.
    pub attack: f64,
    /// Time the gain takes to come back when the key stops, in seconds.
    pub release: f64,
    /// Level of the key above which it ducks, in dBFS RMS.
    pub threshold_db: f64,
}

impl Default for Ducking {
    fn default() -> Self {
        Ducking {
            depth_db: -9.0,
            attack: 0.05,
            release: 0.3,
            threshold_db: -40.0,
        }
    }
}

/// `key` and `master` summed, with `master`'s gain lowered to `depth_db`
/// while `key` sounds above `threshold_db` and recovered with `release`
/// when it stops. The result runs at `master`'s rate and is as long as the
/// longer of the two.
#[must_use]
pub fn duck(key: &Sound, master: &Sound, settings: &Ducking) -> Sound {
    let rate = master.rate();
    let count = master.channels().len();
    let length = master.frames().max(key.frames());
    let key_first = key.channels().first().expect("a sound has a channel");
    let key_count = key.channels().len() as f64;
    let depth = 10.0_f64.powf(settings.depth_db.clamp(-60.0, 0.0) / 20.0);
    let threshold = 10.0_f64.powf(settings.threshold_db / 20.0);
    let level_step = 1.0 - (-1.0 / (LEVEL_SECONDS * f64::from(rate))).exp();
    let attack_step = follow(settings.attack, rate);
    let release_step = follow(settings.release, rate);
    let mut power = 0.0_f64;
    let mut gain = 1.0_f64;
    let mut gains = Vec::with_capacity(length);
    for n in 0..length {
        let mono = match key.frames() > n {
            true => {
                key.channels()
                    .iter()
                    .map(|channel| f64::from(channel[n]))
                    .sum::<f64>()
                    / key_count
            }
            false => 0.0,
        };
        power += (mono * mono - power) * level_step;
        let target = match power.sqrt() > threshold {
            true => depth,
            false => 1.0,
        };
        let step = match target < gain {
            true => attack_step,
            false => release_step,
        };
        gain += (target - gain) * step;
        gains.push(gain);
    }
    let channels = (0..count)
        .map(|c| {
            let master_channel = &master.channels()[c];
            let key_channel = key.channels().get(c).unwrap_or(key_first);
            (0..length)
                .map(|n| {
                    let own = master_channel.get(n).copied().unwrap_or(0.0);
                    let side = key_channel.get(n).copied().unwrap_or(0.0);
                    (f64::from(own) * gains[n]) as f32 + side
                })
                .collect()
        })
        .collect();
    Sound::new(rate, channels, master.speakers().to_vec()).expect("the master's own layout")
}

/// The one-pole step of a time constant `seconds` at `rate`: the share of
/// the gap to the target closed each sample.
fn follow(seconds: f64, rate: u32) -> f64 {
    match seconds > 0.0 {
        true => 1.0 - (-1.0 / (seconds * f64::from(rate))).exp(),
        false => 1.0,
    }
}

#[cfg(test)]
#[path = "../tests/unit/duck.rs"]
mod tests;
