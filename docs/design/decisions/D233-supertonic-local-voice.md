# D233 — Local TTS provider (Supertonic 3)

Status: Accepted (2026-12-20)

## Context
`nakkash voice` shipped with only the `edge` provider (subprocess to edge-tts).
The document (section 3.2) asks for a local ONNX provider as the primary,
with Edge TTS as fallback, plus per-word timings and a hash cache.

## Decision
- Add a `local` provider behind the `voice-local` Cargo feature, using the
  `supertonic3-tts` crate (MIT) and the Supertonic 3 model (OpenRAIL-M).
- The model is not bundled; the user points `--model-dir` at a folder with
  `onnx/` and `voice_styles/`. Missing model fails closed.
- The crate is optional so the default build stays free of ONNX Runtime.
- Captions from the local provider are a single cue (start 0, end = duration)
  because Supertonic does not expose per-word timings; per-word highlighting
  still needs an aligner (separate block).
- Cache by hash of (text, voice, rate, pitch, lang, provider) is reused.

## Consequences
- Default build unchanged; `--features voice-local` enables the provider.
- Model download (~401 MB) and caching are the caller's responsibility
  (document in install.md later).
- OpenRAIL-M use restrictions apply to the model and to anything built with it.
