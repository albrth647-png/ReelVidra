# D234 — `nakkash assets prepare`

Status: Accepted (2026-12-20)

## Context
Section 3.4 asks for safe asset download, validation and caching.

## Decision
- `nakkash assets prepare <input> --out <file>` accepts an `https://` URL or a
  relative path. Absolute paths and `..` are rejected.
- Downloads via curl (no HTTP crate in the workspace) with a size cap.
- Validates magic bytes (PNG/JPEG/WebP), size and non-empty content.
- Caches by SHA-256 in `.nakkash-assets/`.
- ONNX cutout (ISNet/BiRefNet) is a separate step requiring a downloaded model.

## Consequences
- No new dependencies. Cutout lands later, reusing nakkash-ml.
