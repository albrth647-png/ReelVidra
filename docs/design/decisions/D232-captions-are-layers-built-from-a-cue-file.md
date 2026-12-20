### D232. Captions are layers built from a cue file

**Status:** accepted, 2026-12-20.

**Context.** Product videos burn captions in sync with the voice. The pipeline built those layers with a Python script for one scene (`build_scene.py`), measuring text with Pillow and fixing one safe box. Any other template or platform had to repeat that work.

**Decision.** `nakkash captions <scene> --cues <file>` adds the caption layers natively:

- **Cues** come from an SRT file or a JSON file with a `cues` list (`start` and `end` in seconds, `text`), as `tts_align.py` writes.
- **Validation before writing**: a cue that starts before 0, ends before it starts, ends past the scene's `dur` (more than half a frame), or reads faster than 20 characters a second is an error; nothing is written then.
- **Layers**: each cue gets a text layer `caption-{i}` set in Inter Variable at the largest size up to `--size` (38 px by default) that fits the safe width, and, with `--style base` (default), a rounded box `caption-box-{i}` behind it. Each fades in over 0.16 s, fades out over 0.14 s and rises 12 px, keyed at every frame of the cue.
- **Safe areas** come from `--platform`: `tiktok` (120 px sides, 660 px bottom), `youtube` (100/200 sides, 300 px bottom), `instagram` (60 px sides, 320 px bottom) or `none`; `--x` and `--y` place the centre exactly. The default centre is `safe.left + safe.width / 2` and `height - bottom - 92`, which on 1080×1920 is `540 1168`: inside TikTok's 1260 px UI line.
- **Text width** is measured by the engine in the scene's own fonts (`Session::text_size`), so the box and the fit match what the render draws.
- **Replacing**: root layers whose id starts with `caption-` are replaced, so a second run gives the same scene.
- **Checking**: the layers carry no `check: intended`; the standard rules (`text_hold`, `overlap`, `unsafe`, `contrast`) validate them.

**Why.** One command any template can call, same fonts and rules as `check`, no Python measuring in the pipeline, and the safe area is a flag instead of a constant in a script.

**What is verified.** The CLI test builds a 4 s scene, adds two cues, asserts both a box and a text layer per cue, the TikTok centre `540 1168`, and that a second run leaves five layers, not nine.
