### D229. Loudness is measured and limited in Rust

**Status:** accepted, 2026-12-20.

**Context.** The mix summed audio layers with no limiter and measured no loudness ([D56](D056-audio-layers-mixed-at-48-khz-and-read-by-effects.md)); a render only reported a peak above full scale. Product videos need the broadcast target the SaaS pipeline already enforces elsewhere: -14 LUFS integrated and true peak at or below -1 dBTP. ffmpeg's `loudnorm` did that outside the engine.

**Decision.** `nakkash-audio` measures and masters loudness itself, with no dependency:

- **K-weighting and gating** follow ITU-R BS.1770-4 as EBU R128 states: the two biquad sections (high shelf, RLB high-pass) recomputed for the sound's rate; 400 ms blocks every 100 ms; channel weights 1.0, surrounds 1.41, LFE 0; absolute gate -70 LUFS and relative gate -10 LU.
- **True peak** is the largest value of the signal 4x oversampled through a Hann-windowed sinc of 16 taps per phase, normalized so a constant stays constant.
- **Normalize** scales the sound to a target LUFS, then applies a lookahead limiter at the ceiling: the required gain of every frame is smoothed over a 5 ms window that reaches forward, averaged for a smooth attack, and recovers with an 80 ms release time constant. If the interpolated true peak still passes the ceiling, the sample ceiling drops by the excess and the limiter runs again, at most three times.
- **CLI.** `nakkash render --lufs N [--true-peak D]` masters the sound of a video file or a `.wav` mix before encoding; without `--lufs` the mix is unchanged.

**Why.** One binary on every platform: no ffmpeg step, no system audio library, and the same samples on every machine. The limiter is only on the final bus, never on a layer.

**What is verified.** Unit tests check a stereo 1 kHz sine at -20 dBFS peak reads -20 LUFS within 0.25 LU; silence, empty and sub-400 ms sounds have no integrated loudness; trailing silence does not change loudness; a tone 14 LU quieter is gated out; a quarter-rate sine at 45 degrees reads its true peak between samples; normalization hits -14 LUFS without passing -1 dBTP; a mix with a burst over the ceiling is limited under it; and channel weights follow the speakers' stand. The CLI path is exercised by the render tests.
