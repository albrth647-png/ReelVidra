### D230. Music ducks under the voice

**Status:** accepted, 2026-12-20.

**Context.** Product videos mix a voice layer over music and effects. `explainer-video` lowers the music by 9 dB while the voice speaks; nakkash's mix only summed layers, so music covered the voice. Product videos need music at least 12 dB below the voice while it speaks.

**Decision.** Ducking is a step of the native mix, in Rust:

- **`nakkash-audio::duck::duck(key, master, settings)`** sums a key bus and a master bus, lowering the master to `depth_db` (default -9 dB) while the key's smoothed level is above `threshold_db` (-40 dBFS RMS). The gain falls with `attack` (50 ms) and returns with `release` (300 ms); the level follower has a 10 ms time constant. `depth_db` 0 leaves the master at its own level.
- **Engine.** `Session::mix_ducked(frames, voice, settings)` splits the scene's routes by the id of the audio layer they end at: the routes whose layer id is `voice` are the key, the rest is the master. Each bus is mixed with the same mixer, then `duck` sums them. Without a layer called `voice`, the result is `Session::mix`.
- **CLI.** `nakkash render --duck voice` ducks every other audio layer under `voice` before loudness mastering; the defaults are the values above, so no tuning flag is needed for the product pipeline.

**Why.** Ducking is not a scene property yet: the scene keeps its schema, the existing `volume` tracks still fade each layer, and the voice is named by the layer id the product template already uses (`voice`). If a second key is ever needed, `--duck` can name any layer id.

**What is verified.** Unit tests check a silent key leaves the master alone; a loud key pulls the master to the depth and back after it stops; depth 0 sums both buses unchanged; and the result is as long as the longer bus. The CLI flags are covered by the render tests.
