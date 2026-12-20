### D231. `check` reports audio problems

**Status:** accepted, 2026-12-20.

**Context.** `check` only looked at what draws. A product video could pass the check with the voice layer missing, the voice cut short because its file runs past the last frame, a long silence in the voice, or a mix that clips before mastering. The SaaS pipeline had to find these outside nakkash.

**Decision.** `Session::audio_check()` and `nakkash check` report the sound as four rules in the same report format as the drawing rules:

- **`audio_missing`** (warning): the scene plays sound but no audio layer has the id `voice`.
- **`audio_overrun`** (error): the `voice` layer's file plays more than 0.05 s past the scene's last frame, so the render cuts it. The measure is the file's seconds against the scene's.
- **`audio_silence`** (warning): a run of the `voice` sound whose RMS over 50 ms windows is under -50 dBFS lasts more than 1 s.
- **`audio_clip`** (warning): the full mix has a sample above full scale (before `--lufs` mastering), reported at the first frame where it does.

`nakkash check` joins the audio report after `full_check()` (rules and pixel gates), and `--baseline` compares both. A scene with no audio layer reports nothing. The CLI check fails (exit 1) on `audio_overrun` because it is an error.

**Why.** Same report, same exit code, same `fix` and baseline flow as the other rules; an agent or CI step catches audio problems with the one command it already runs. `Session::full_check` itself stays picture-only so templates and variations, which call it many times, do not decode audio per variant.

**What is verified.** Unit tests check a tone within the scene reports nothing; a 2.5 s silence is one `audio_silence` warning; a voice 1 s longer than a 2 s scene is an `audio_overrun` error; a single sample at 1.5 reports one `audio_clip` at its frame; and a scene without `voice` reports `audio_missing` at the scene.
