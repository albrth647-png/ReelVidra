# Advanced Audit — nakkash

Scope: audit of the nakkash engine against `reelvidra_q20i/NAKKASH-VS-EXPLAINER.md`.
Phase 1 (inventory) is based only on that document.

## Phase 1 — Inventory (based on NAKKASH-VS-EXPLAINER.md)

Status: done.

Findings:
- The document lists the engine's capabilities vs the explainer-video (Node/Chromium/Python) stack.
- Audio: D228 (AAC-LC rusty_aac), D229 (EBU R128 + limiter), D230 (ducking), D231 (audio report in check).
- Captions: D232 (native `nakkash captions`, TikTok safe zone y=1168).
- Commands: check --strict/--json, voice, assets prepare, qc, product validate/beats, sheet, preview.
- Render: native workflow without ffmpeg mux; check fail-closed; captions by nakkash.
- Templates: product-scenes.json master template.
- Gaps vs document: `nakkash product build` not implemented; template not wired to build_scene.

## Phase 2 — Static analysis (Rust)

Status: in progress.

Findings:
- rustfmt: fixed all formatting diffs from CI (commit 94df8b7).
- clippy: not yet run locally (no cargo). CI runs clippy -D warnings.
- Heredoc leftovers: cleaned product.rs, sheet.rs, preview.rs.
- main.rs: dispatch formatting fixed.

## Phase 3 — Dependencies and security

Status: pending.

## Phase 4 — Tests and coverage

Status: pending. Tests added: product_validate_ok, product_validate_bad. Coverage target >=80% audio+encode, >=85% global (CI).

## Phase 5 — Application security

Status: pending.

## Phase 6 — Performance and benchmarks

Status: pending.

## Phase 7 — QC and determinism

Status: pending. QC command implemented (container, codec, dims, fps, duration, audio, loudness, faststart, frames).

## Phase 8 — CI gates

Status: in progress. audio-ci workflow runs fmt, clippy, test, coverage.

## Phase 9 — Report

Status: pending.

## Open items
- Verify CI green after formatting fix.
- Add tests for voice, qc, assets, product, sheet, preview.
- Wire product template to build_scene and add `nakkash product build`.
- Update docs/MEMORY.md with D235+.

## Phase 2 update (CI findings)
- Compile error fixed: `audio_report::voice` now dereferences `Arc<Sound>` (`&*sound(route)?`).
- Clippy: `needless_borrows_for_generic_args` in `mix_ducked` handled with allow attribute.
- rustfmt: auto-applied from CI diff.
