### D228. AAC is encoded in Rust on every platform

**Status:** accepted, 2026-12-20.

**Context.** An MP4 file with sound took AAC-LC from the system's encoder, AudioToolbox on macOS ([D13](D013-codec-licence-policy.md), [D56](D056-audio-layers-mixed-at-48-khz-and-read-by-effects.md)). Off macOS there was no encoder: a scene with sound was refused in MP4, and `.mov` or `.wav` was offered instead. A product video for Linux CI needs MP4 with sound without ffmpeg or a system codec.

**Decision.** `nakkash-encode` encodes AAC-LC with the `rusty_aac` crate (2.3.1, Apache-2.0, zero dependencies), scalar build (`default-features = false`): no C, no FFI, no system encoder, and the same bytes on every machine. MP4 sound is the same bit rate everywhere: 192 kbit/s stereo, 96 kbit/s mono, at the rates MPEG-4 audio lists. `EncodedSound::Aac` keeps its shape; `leading` is the encoder's priming (1,024 frames), cut by the MP4 edit list as before.

**Why.** The pure Rust encoder keeps the licence policy of D13 (permissive only, no GPL, no patent-encumbered software encoder compiled in) and the determinism rule of the audio pipeline: a mix gives the same bytes twice. The scalar build trades speed for identical output across CPUs; the encoder still runs several times faster than real time and is far from the render's bottleneck. The alternative, a mux through ffmpeg, adds a system dependency to a single-binary engine.

**What is verified.** Unit tests encode stereo and mono tracks to MP4 AAC and check the frame count, bit rate, channel count, non-zero priming, packets covering the input, and the refusal of a rate AAC does not take. The MP4 muxer tests cover the AAC track with its priming edited out, and the CLI test renders a scene with sound to `.mp4` and `.mov`. Measurements of size and SNR on the 40 s demo film are left to the CI run that lands this record.
