#!/usr/bin/env python3
"""Build, check and render samples for every proportion and template.

Runs in CI (`.github/workflows/render-proportions-check.yml`), where Pillow
and the nakkash binary are available:

- Q20i scene: every size in RESOLUTION_SIZES is built and checked; each
  proportion (9:16, 4:5, 1:1, 16:9) is checked on TikTok, Facebook and
  YouTube and one frame is rendered as a sample.
- The 10 product templates: one instance per template (synthetic photos and
  short texts) is built and checked on the four proportions and three
  platforms; one frame is rendered per template at 1080x1920.
"""
from __future__ import annotations

import argparse
import json
import subprocess
import sys
from pathlib import Path

from PIL import Image, ImageDraw

HERE = Path(__file__).resolve().parent
ROOT = HERE.parent
sys.path.insert(0, str(HERE))
import build_scene as bs  # noqa: E402

PLATFORMS = ("tiktok", "facebook", "youtube")
SAMPLE_ASPECTS = ("9:16", "4:5", "1:1", "16:9")


def run(cmd: list[str], root: Path) -> None:
    result = subprocess.run(cmd, cwd=str(root), text=True, capture_output=True)
    if result.returncode != 0:
        sys.stderr.write("FAILED: " + " ".join(cmd) + "\n")
        if result.stdout:
            sys.stderr.write(result.stdout + "\n")
        if result.stderr:
            sys.stderr.write(result.stderr + "\n")
        raise SystemExit(result.returncode)
    if result.stdout.strip():
        print(result.stdout.strip())


def make_image(path: Path, size: tuple[int, int], color: tuple[int, int, int]) -> None:
    """Bright sample image so white text must survive real photos."""
    W, H = size
    img = Image.new("RGB", (W, H), color)
    draw = ImageDraw.Draw(img)
    top = tuple(min(245, max(180, c)) for c in color)
    bottom = tuple(max(150, c - 36) for c in top)
    draw.rectangle((0, 0, W, H // 2), fill=top)
    draw.rectangle((0, H // 2, W, H), fill=bottom)
    path.parent.mkdir(parents=True, exist_ok=True)
    img.save(path)


def make_q20i_work(work: Path, size: tuple[int, int]) -> None:
    colors = [(28, 60, 90), (40, 90, 120), (60, 70, 100), (90, 60, 80)]
    for name, color in zip(("hero", "zoom", "lifestyle", "detail"), colors):
        make_image(work / "scenes" / f"scene-{name}.png", size, color)


def template_files() -> list[Path]:
    files = []
    for path in sorted((ROOT / "templates").glob("*.json")):
        data = json.loads(path.read_text(encoding="utf-8"))
        slots = data.get("slots")
        if data.get("beats") and isinstance(slots, dict) and slots and all(isinstance(v, dict) for v in slots.values()):
            files.append(path)
    return files


def sample_value(sid: str, meta: dict, image_path: Path) -> str | int:
    kind = meta.get("type", "text")
    if kind == "image":
        return str(image_path)
    if kind == "number":
        return 4.5 if "calificacion" in str(meta.get("brief", "")) else 8
    if kind == "color":
        fallback = "#22D3EE" if meta.get("role") == "accent" else "#0B1020"
        return str(meta.get("default") or fallback)
    role = meta.get("role", "body")
    if role == "title":
        return "Resultado en 3 segundos"
    if role == "price":
        return "$14.99"
    if role == "cta":
        return "Pide el tuyo"
    if role == "label":
        return "Nivel 1"
    return "Beneficio claro y corto"


def nakkash_frame(nakkash: str, scene: Path, frame: int, out_dir: Path, root: Path) -> None:
    if out_dir.exists():
        for old in out_dir.glob("*.png"):
            old.unlink()
    run([nakkash, "render", str(scene), "--frame", str(frame), "--out", str(out_dir)], root)
    if not any(out_dir.glob("*.png")):
        raise SystemExit(f"no frame written for {scene} in {out_dir}")


def main() -> None:
    ap = argparse.ArgumentParser(description="Verify nakkash layouts and templates")
    ap.add_argument("--out", default="verify", help="Output folder for scenes, work files and frames")
    ap.add_argument("--nakkash", default="nakkash", help="Path to the nakkash binary")
    args = ap.parse_args()

    out = Path(args.out).resolve()
    built = checked = frames = 0
    cues = out / "cues.json"
    cues.parent.mkdir(parents=True, exist_ok=True)
    cues.write_text(
        json.dumps({"cues": [{"start": 0.0, "end": 1.8, "text": "Texto de prueba"}]}),
        encoding="utf-8",
    )

    # Q20i: every resolution size is built and checked; sample aspects are
    # rendered on all three platforms.
    all_sizes = sorted({f"{w}x{h}" for sizes in bs.RESOLUTION_SIZES.values() for w, h in sizes.values()})
    sample_sizes = {aspect: f"{bs.RESOLUTION_SIZES[aspect]['1080p'][0]}x{bs.RESOLUTION_SIZES[aspect]['1080p'][1]}" for aspect in SAMPLE_ASPECTS}
    for size_name in all_sizes:
        W, H = bs.parse_size(size_name)
        platforms = PLATFORMS if size_name in sample_sizes.values() else ("tiktok",)
        for platform in platforms:
            tag = f"q20i-{size_name}-{platform}"
            work = out / "work" / tag
            make_q20i_work(work, (W, H))
            scene = out / "scenes" / f"{tag}.json"
            run(
                [
                    sys.executable,
                    "reelvidra_q20i/build_scene.py",
                    "--work",
                    str(work),
                    "--out",
                    str(scene),
                    "--job",
                    "reelvidra_q20i/job.json",
                    "--platform",
                    platform,
                    "--size",
                    size_name,
                    "--nakkash-root",
                    str(ROOT),
                ],
                ROOT,
            )
            built += 1
            run(
                [
                    args.nakkash,
                    "captions",
                    str(scene),
                    "--cues",
                    str(cues),
                    "--platform",
                    platform,
                    "--max-cps",
                    "24",
                ],
                ROOT,
            )
            run([args.nakkash, "check", str(scene), "--strict"], ROOT)
            checked += 1
            if size_name in sample_sizes.values():
                nakkash_frame(args.nakkash, scene, 30, out / "frames" / tag, ROOT)
                frames += 1
    # Templates: one instance per template on the four sample proportions and
    # three platforms; a frame is rendered at 1080x1920 TikTok.
    templates = template_files()
    for tpl_path in templates:
        tpl = json.loads(tpl_path.read_text(encoding="utf-8"))
        slug = tpl["name"]
        work = out / "work" / f"tpl-{slug}"
        work.mkdir(parents=True, exist_ok=True)
        slots = {}
        for sid, meta in tpl["slots"].items():
            if not isinstance(meta, dict):
                continue
            img = work / f"slot-{sid}.png"
            if meta.get("type") == "image":
                make_image(img, (1080, 1920), (205 + len(sid) * 5 % 40, 215 + len(sid) * 3 % 30, 228))
            slots[sid] = sample_value(sid, meta, img)
        instance = out / "instances" / f"{slug}.json"
        instance.parent.mkdir(parents=True, exist_ok=True)
        instance.write_text(json.dumps({"template": slug, "slots": slots}, ensure_ascii=False, indent=1), encoding="utf-8")

        for aspect in SAMPLE_ASPECTS:
            size_name = sample_sizes[aspect]
            for platform in PLATFORMS:
                tag = f"tpl-{slug}-{size_name}-{platform}"
                scene = out / "scenes" / f"{tag}.json"
                run(
                    [
                        sys.executable,
                        "reelvidra_q20i/build_template.py",
                        "--template",
                        str(tpl_path),
                        "--instance",
                        str(instance),
                        "--work",
                        str(work),
                        "--out",
                        str(scene),
                        "--platform",
                        platform,
                        "--size",
                        size_name,
                        "--nakkash-root",
                        str(ROOT),
                    ],
                    ROOT,
                )
                built += 1
                run(
                    [
                        args.nakkash,
                        "captions",
                        str(scene),
                        "--cues",
                        str(cues),
                        "--platform",
                        platform,
                        "--max-cps",
                        "24",
                    ],
                    ROOT,
                )
                run([args.nakkash, "check", str(scene), "--strict"], ROOT)
                checked += 1
                if size_name == "1080x1920" and platform == "tiktok":
                    nakkash_frame(args.nakkash, scene, 30, out / "frames" / f"tpl-{slug}", ROOT)
                    frames += 1

    print(json.dumps({"ok": True, "built": built, "checked": checked, "frames": frames, "templates": len(templates)}))


if __name__ == "__main__":
    main()
