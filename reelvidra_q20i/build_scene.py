#!/usr/bin/env python3
"""Build the nakkash scene for the Soundcore Q20i job (vid_q20i_v2).

It mirrors the explainer-video product-scenes plan (5 scenes, 20 s, 1080x1920,
30 fps): hero, zoom, lifestyle, detail and cta, plus transition dips and
captions. The scene images, voice, captions and audio mix are produced by the
my-explainer-video scripts in CI; this script copies the images into the build
folder, makes the magnifier crop and writes the nakkash scene JSON.

Usage:
  python3 build_scene.py --work work --out build/scene.json
"""
from __future__ import annotations

import argparse
import json
import math
import os
import shutil
from pathlib import Path

from PIL import Image, ImageDraw, ImageFont

W, H, FPS = 1080, 1920, 30
ASPECT = "9:16"
U = 1.0  # typography/component scale that fits the safe box (1.0 at 1080x1920)

# Safe box of the 9:16 TikTok design at 1080x1920; U is measured against it.
BASE_SAFE_W, BASE_SAFE_H = 840.0, 1020.0

# Canvas sizes per aspect and resolution (same table as worker/src/services/video.ts).
RESOLUTION_SIZES = {
    "9:16": {"720p": (720, 1280), "1080p": (1080, 1920), "1440p": (1440, 2560), "2k": (1440, 2560), "4k": (2160, 3840)},
    "4:5": {"720p": (720, 900), "1080p": (1080, 1350), "1440p": (1440, 1800), "2k": (1440, 1800), "4k": (2160, 2700)},
    "1:1": {"720p": (720, 720), "1080p": (1080, 1080), "1440p": (1440, 1440), "2k": (1440, 1440), "4k": (2160, 2160)},
    "16:9": {"720p": (1280, 720), "1080p": (1920, 1080), "1440p": (2560, 1440), "2k": (2560, 1440), "4k": (3840, 2160)},
}

# Safe margins as fractions of the canvas: left/right of W, top/bottom of H.
# 9:16 keeps the measured 1080x1920 margins for every platform; the other
# aspects have their own box because platform UI covers a different share.
SAFE_FRACTIONS = {
    "9:16": {
        "tiktok": {"left": 120 / 1080, "right": 120 / 1080, "top": 240 / 1920, "bottom": 660 / 1920},
        "facebook": {"left": 65 / 1080, "right": 65 / 1080, "top": 269 / 1920, "bottom": 672 / 1920},
        "youtube": {"left": 100 / 1080, "right": 200 / 1080, "top": 250 / 1920, "bottom": 300 / 1920},
        "instagram": {"left": 60 / 1080, "right": 60 / 1080, "top": 108 / 1920, "bottom": 320 / 1920},
    },
    "4:5": {
        "tiktok": {"left": 0.06, "right": 0.06, "top": 0.06, "bottom": 0.13},
        "facebook": {"left": 0.055, "right": 0.055, "top": 0.07, "bottom": 0.13},
        "youtube": {"left": 0.055, "right": 0.075, "top": 0.06, "bottom": 0.09},
        "instagram": {"left": 0.05, "right": 0.05, "top": 0.05, "bottom": 0.09},
    },
    "1:1": {
        "tiktok": {"left": 0.06, "right": 0.06, "top": 0.06, "bottom": 0.11},
        "facebook": {"left": 0.055, "right": 0.055, "top": 0.07, "bottom": 0.11},
        "youtube": {"left": 0.055, "right": 0.07, "top": 0.06, "bottom": 0.08},
        "instagram": {"left": 0.05, "right": 0.05, "top": 0.05, "bottom": 0.08},
    },
    "16:9": {
        "tiktok": {"left": 0.075, "right": 0.075, "top": 0.08, "bottom": 0.14},
        "facebook": {"left": 0.06, "right": 0.06, "top": 0.08, "bottom": 0.13},
        "youtube": {"left": 0.06, "right": 0.06, "top": 0.06, "bottom": 0.10},
        "instagram": {"left": 0.06, "right": 0.06, "top": 0.06, "bottom": 0.10},
    },
}

# Defaults for 1080x1920 TikTok; configure_layout() overwrites them per size.
SAFE_X, SAFE_Y = 120.0, 240.0
SAFE_W, SAFE_H = 840.0, 1020.0
CX = SAFE_X + SAFE_W / 2.0
ACCENT = "#22D3EE"
TEXT = "#FFFFFF"
BG = "#0B1020"

# Scene plan: same weights and order as product-scenes.js.
SCENES = [
    ("hero", 4310),
    ("zoom", 3448),
    ("lifestyle", 4138),
    ("detail", 3966),
    ("cta", 4138),
]
STARTS = []
_acc = 0
for _name, _ms in SCENES:
    STARTS.append(_acc / 1000.0)
    _acc += _ms
DURATIONS = [ms / 1000.0 for _, ms in SCENES]
TOTAL = _acc / 1000.0


def clamp(v: float, lo: float = 0.0, hi: float = 1.0) -> float:
    return lo if v < lo else hi if v > hi else v


def seg(t: float, a: float, b: float) -> float:
    return clamp((t - a) / (b - a))


def expo_out(x: float) -> float:
    x = clamp(x)
    return 1.0 if x >= 1 else 1.0 - 2.0 ** (-10.0 * x)


def out_cubic(x: float) -> float:
    x = clamp(x)
    return 1.0 - (1.0 - x) ** 3


def smooth(x: float) -> float:
    return x * x * (3.0 - 2.0 * x)


def fmt_num(v: float, nd: int = 2) -> str:
    s = f"{v:.{nd}f}".rstrip("0").rstrip(".")
    return s if s not in ("-0", "") else "0"


def time_s(t: float) -> str:
    return f"{t:.4f}s"


def font_size_str(v: float) -> str:
    if abs(v - round(v)) < 0.05:
        return str(int(round(v)))
    return f"{v:.1f}"


# ---------------------------------------------------------------------------
# Text measurement (Inter Variable, same family nakkash ships built in)
# ---------------------------------------------------------------------------

_FONT_CACHE: dict[tuple[float, int], ImageFont.FreeTypeFont] = {}
_FONT_PATH: Path | None = None
_VARIATION_OK: dict[int, bool] = {}


def font_path(nakkash_root: Path) -> Path:
    return nakkash_root / "crates/nakkash-text/fonts/InterVariable.ttf"


def load_font(size: float, weight: int) -> ImageFont.FreeTypeFont:
    global _FONT_PATH
    assert _FONT_PATH is not None
    key = (round(size, 2), weight)
    if key in _FONT_CACHE:
        return _FONT_CACHE[key]
    font = ImageFont.truetype(str(_FONT_PATH), size=size)
    ok = False
    try:
        axes = font.get_variation_axes()
        values = []
        for ax in axes:
            name = ax.get("name", "")
            if isinstance(name, bytes):
                name = name.decode("utf-8", "ignore")
            low = str(name).lower()
            if "weight" in low or low == "wght":
                values.append(weight)
            elif "optical" in low or low == "opsz":
                values.append(max(14, min(32, int(round(size * 0.45)))))
            else:
                values.append(ax.get("default", 0))
        font.set_variation_by_axes(values)
        ok = True
    except Exception:
        try:
            fallback_names = {
                600: ["SemiBold", "Semi Bold", "Medium"],
                700: ["Bold"],
                900: ["Black", "ExtraBold", "Bold"],
            }.get(weight, ["Regular"])
            for nm in fallback_names:
                try:
                    font.set_variation_by_name(nm)
                    ok = True
                    break
                except Exception:
                    continue
        except Exception:
            ok = False
    _VARIATION_OK[weight] = ok
    _FONT_CACHE[key] = font
    return font


def measure(text: str, size: float, weight: int) -> float:
    font = load_font(size, weight)
    try:
        w = float(font.getlength(text))
    except Exception:
        w = float(font.getbbox(text)[2])
    if not _VARIATION_OK.get(weight, True):
        # Approximate the weight's wider advance when the variable axis failed.
        w *= {600: 1.02, 700: 1.04, 900: 1.09}.get(weight, 1.0)
    return w


def fit_size(text: str, size: float, weight: int, max_width: float | None) -> tuple[float, float]:
    """Return (effective size, measured width at that size), like stage.drawText."""
    w = measure(text, size, weight)
    if max_width and max_width > 10 and w > max_width:
        eff = max(11.0, size * max_width / w)
        w = measure(text, eff, weight)
        return eff, w
    return size, w


# ---------------------------------------------------------------------------
# Small builders
# ---------------------------------------------------------------------------

BLEED = {"offscreen": "intended", "unsafe": "intended"}


def ds(distance: float, softness: float, opacity: float, direction: float = 180.0) -> dict:
    return {
        "drop-shadow": distance,
        "direction": direction,
        "softness": softness,
        "opacity": opacity,
        "color": "#000000",
    }


def text_layer(
    layer_id: str,
    text: str,
    size: float,
    weight: int,
    fill: str,
    x: float,
    y: float,
    max_width: float | None = None,
    align: str = "center",
    stroke: str | None = None,
    stroke_width: float = 0,
    fx: list | None = None,
    anim: dict | None = None,
    parent: str | None = None,
    check: dict | None = None,
) -> dict:
    eff, w = fit_size(text, size, weight, max_width)
    style: dict = {"align": align}
    if stroke and stroke_width > 0:
        style["stroke"] = stroke
        style["stroke-width"] = stroke_width
    layer: dict = {
        "id": layer_id,
        "text": text,
        "font": f"Inter Variable {font_size_str(eff)} {weight}",
        "fill": fill,
        "style": style,
        "at": f"{fmt_num(x)} {fmt_num(y)}",
    }
    if fx:
        layer["fx"] = fx
    if anim:
        layer["anim"] = anim
    if parent:
        layer["parent"] = parent
    if check:
        layer["check"] = check
    layer["_measured_width"] = w  # stripped before writing
    return layer


def parse_size(raw) -> tuple[int, int]:
    if isinstance(raw, str):
        parts = raw.lower().strip().split("x")
        if len(parts) != 2:
            raise SystemExit(f"invalid size `{raw}`; use WxH")
        w, h = int(parts[0]), int(parts[1])
    else:
        w, h = int(raw[0]), int(raw[1])
    return w, h


def aspect_of(w: int, h: int) -> str:
    ratio = w / float(h)
    for aspect in RESOLUTION_SIZES:
        a, b = aspect.split(":")
        target = int(a) / int(b)
        if abs(ratio - target) / target < 0.02:
            return aspect
    return "9:16"


def resolve_size(job: dict | None, cli_size=None) -> tuple[int, int]:
    """Pick the canvas size: --size, then aspect/resolution, then job size."""
    if cli_size:
        return parse_size(cli_size)
    job = job or {}
    if job.get("resolution"):
        aspect = str(job.get("aspect") or "9:16").strip()
        resolution = str(job.get("resolution")).strip().lower()
        sizes = RESOLUTION_SIZES.get(aspect, RESOLUTION_SIZES["9:16"])
        return sizes.get(resolution, sizes["1080p"])
    if job.get("size"):
        return parse_size(job["size"])
    return RESOLUTION_SIZES["9:16"]["1080p"]


def configure_layout(size: tuple[int, int], platform: str = "tiktok", fps: int = 30, nakkash_root: Path | None = None) -> None:
    """Apply canvas size, aspect safe box, typography scale and font root."""
    global W, H, FPS, ASPECT, U, SAFE_X, SAFE_Y, SAFE_W, SAFE_H, CX, _FONT_PATH
    w, h = int(size[0]), int(size[1])
    if w <= 0 or h <= 0 or w % 2 or h % 2:
        raise SystemExit("size must be positive even numbers")
    W, H, FPS = w, h, int(fps or 30)
    ASPECT = aspect_of(W, H)
    plat = platform if platform in SAFE_FRACTIONS[ASPECT] else "tiktok"
    safe = SAFE_FRACTIONS[ASPECT][plat]
    SAFE_X = safe["left"] * W
    SAFE_Y = safe["top"] * H
    SAFE_W = W - (safe["left"] + safe["right"]) * W
    SAFE_H = H - (safe["top"] + safe["bottom"]) * H
    CX = SAFE_X + SAFE_W / 2.0
    U = min(SAFE_W / BASE_SAFE_W, SAFE_H / BASE_SAFE_H)
    if nakkash_root is not None:
        _FONT_PATH = font_path(Path(nakkash_root))
        _FONT_CACHE.clear()


def lx(fraction: float) -> float:
    return SAFE_X + SAFE_W * fraction


def ly(fraction: float) -> float:
    return SAFE_Y + SAFE_H * fraction


def strip_private(obj):
    if isinstance(obj, dict):
        return {k: strip_private(v) for k, v in obj.items() if not k.startswith("_")}
    if isinstance(obj, list):
        return [strip_private(v) for v in obj]
    return obj


def keys_frames(fn, frames: int, nd: int = 4) -> list:
    keys = []
    for k in range(frames + 1):
        t = k / FPS
        keys.append([k, round(float(fn(t)), nd)])
    return keys


def vignette_layer(layer_id: str, strength: float) -> dict:
    alpha = round(strength * 255)
    color = f"#000000{alpha:02X}"
    radius = max(W, H) * 0.75
    return {
        "id": layer_id,
        "at": f"{fmt_num(W / 2)} {fmt_num(H / 2)}",
        "shapes": [
            {"ellipse": [round(radius * 2, 2), round(radius * 2, 2)]},
            {
                "gradient-fill": [
                    {"stop": "#000000", "opacity": 0, "offset": 0.1875},
                    {"stop": color, "offset": 1},
                ],
                "type": "radial",
                "start": [0, 0],
                "end": [round(radius, 2), 0],
            },
        ],
        "check": BLEED,
    }


def grain_layer(layer_id: str, amount: float, seed: int) -> dict:
    return {"id": layer_id, "fx": [{"grain": amount, "seed": seed, "rate": 0}]}


def scrim_layers() -> list:
    # Same geometry and stops as SceneStage/component.js (portrait safe area).
    top_end = SAFE_Y + SAFE_H * 0.32  # 556
    bottom_start = SAFE_Y + SAFE_H * 0.70  # 1050
    return [
        {
            "id": "scrim-top",
            "at": f"{fmt_num(W / 2)} {fmt_num(top_end / 2)}",
            "shapes": [
                {"rect": [W, round(top_end, 2)]},
                {
                    "gradient-fill": [
                        {"stop": "#03060C", "opacity": 0.82, "offset": 0},
                        {"stop": "#03060C", "opacity": 0.58, "offset": 0.75},
                        {"stop": "#03060C", "opacity": 0.0, "offset": 1},
                    ],
                    "type": "linear",
                    "start": [0, -top_end / 2],
                    "end": [0, top_end / 2],
                },
            ],
            "check": BLEED,
        },
        {
            "id": "scrim-bottom",
            "at": f"{fmt_num(W / 2)} {fmt_num((bottom_start + H) / 2)}",
            "shapes": [
                {"rect": [W, round(H - bottom_start, 2)]},
                {
                    "gradient-fill": [
                        {"stop": "#03060C", "opacity": 0.0, "offset": 0},
                        {"stop": "#03060C", "opacity": 0.55, "offset": 0.5},
                        {"stop": "#03060C", "opacity": 0.82, "offset": 1},
                    ],
                    "type": "linear",
                    "start": [0, -(H - bottom_start) / 2],
                    "end": [0, (H - bottom_start) / 2],
                },
            ],
            "check": BLEED,
        },
    ]


def stage_image_layer(scene_id: str, dur: float, motion: str) -> dict:
    layer: dict = {
        "id": f"scene-{scene_id}",
        "image": f"assets/scene-{scene_id}.png",
        "box": [W, H],
        "fit": "cover",
        "position": [round(W / 2, 3), round(H / 2, 3)],
        "anim": {"opacity": "0 -> 1 @0s-0.65s out-expo"},
    }
    if motion == "kenburns":
        x0 = W / 2 + 0.025 * W
        x1 = W / 2 - 0.025 * W
        y0 = H / 2 - 0.015 * H
        y1 = H / 2 + 0.015 * H
        layer["position"] = [round(x0, 3), round(y0, 3)]
        curve = f"@0s-{time_s(dur)} cubic(.5,0,.5,1)"
        layer["anim"]["x"] = f"{fmt_num(x0, 3)} -> {fmt_num(x1, 3)} {curve}"
        layer["anim"]["y"] = f"{fmt_num(y0, 3)} -> {fmt_num(y1, 3)} {curve}"
        layer["anim"]["scale"] = f"1 -> 1.1 {curve}"
    elif motion == "zoom":
        curve = f"@0s-{time_s(dur)} cubic(.5,0,.5,1)"
        layer["anim"]["scale"] = f"1 -> 1.14 {curve}"
    elif motion == "breath":
        frames = int(round(dur * FPS - 0.001))

        def breath_scale(t: float) -> float:
            loop = 4.2
            q = ((t % loop) + loop) % loop / loop
            p = q * 2 if q < 0.5 else 2 - q * 2
            e = -(math.cos(math.pi * p) - 1) / 2
            return 1.0 + 0.04 * e

        layer["anim"]["scale"] = keys_frames(breath_scale, frames, nd=5)
    return layer


# ---------------------------------------------------------------------------
# Scene compositions
# ---------------------------------------------------------------------------

def build_hero(job: dict, dur: float) -> list:
    product = job["product"]
    layers: list = [stage_image_layer("hero", dur, "kenburns")]
    layers += scrim_layers()
    title = product["title"]
    subtitle = product["brand"]
    title_y = ly(84 / 1020)
    sub_y = title_y + SAFE_H * (58 * 0.82 / 1020)
    layers.append(
        text_layer(
            "title",
            title,
            58 * U,
            900,
            "#FFFFFF",
            CX,
            title_y,
            max_width=SAFE_W * 0.9,
            fx=[ds(0, 9, 0.55)],
            anim={
                "opacity": "0 -> 1 @0s-0.65s out-expo",
                "y": f"rest+{fmt_num(30 * U)} -> rest @0s-0.65s out-expo",
            },
        )
    )
    layers.append(
        text_layer(
            "subtitle",
            subtitle,
            36 * U,
            600,
            "#FFFFFFDB",
            CX,
            sub_y,
            max_width=SAFE_W * 0.86,
            fx=[ds(0, 7, 0.6)],
            anim={
                "opacity": "0 -> 1 @0s-0.65s out-expo",
                "y": f"rest+{fmt_num(30 * U)} -> rest @0s-0.65s out-expo",
            },
        )
    )
    layers.append(vignette_layer("vignette", 0.24))
    layers.append(grain_layer("grain", 0.03, 11))
    return layers


def build_zoom(dur: float) -> list:
    return [
        stage_image_layer("zoom", dur, "zoom"),
        vignette_layer("vignette", 0.24),
        grain_layer("grain", 0.03, 11),
    ]


def build_lifestyle(job: dict, dur: float) -> list:
    product = job["product"]
    layers: list = [stage_image_layer("lifestyle", dur, "breath")]
    layers += scrim_layers()
    title = product["benefitTitle"]
    subtitle = (product.get("benefits") or [""])[0]
    title_y = ly(84 / 1020)
    sub_y = title_y + SAFE_H * (58 * 0.82 / 1020)
    layers.append(
        text_layer(
            "title",
            title,
            58 * U,
            900,
            "#FFFFFF",
            CX,
            title_y,
            max_width=SAFE_W * 0.9,
            fx=[ds(0, 9, 0.55)],
            anim={
                "opacity": "0 -> 1 @0s-0.65s out-expo",
                "y": f"rest+{fmt_num(30 * U)} -> rest @0s-0.65s out-expo",
            },
        )
    )
    if subtitle:
        layers.append(
            text_layer(
                "subtitle",
                subtitle,
                36 * U,
                600,
                "#FFFFFFDB",
                CX,
                sub_y,
                max_width=SAFE_W * 0.86,
                fx=[ds(0, 7, 0.6)],
                anim={
                    "opacity": "0 -> 1 @0s-0.65s out-expo",
                    "y": f"rest+{fmt_num(30 * U)} -> rest @0s-0.65s out-expo",
                },
            )
        )
    layers.append(vignette_layer("vignette", 0.24))
    layers.append(grain_layer("grain", 0.03, 11))
    return layers


def build_detail(job: dict, dur: float) -> list:
    product = job["product"]
    focus_x, focus_y = 0.5, 0.55
    fx_c = SAFE_X + SAFE_W * focus_x  # 506
    fy_c = SAFE_Y + SAFE_H * (0.16 + focus_y * 0.44)  # 662.6
    base_r = min(SAFE_W, SAFE_H) * 0.15  # 130.2
    radius_px = round(base_r * 2, 3)  # 260.4
    frames = int(round(dur * FPS - 0.001))

    def enter_of(t: float) -> float:
        return expo_out(seg(t, 0.25, 0.95))

    def radius_factor(t: float) -> float:
        enter = enter_of(t)
        pulse = 1.0 + 0.02 * math.sin(t * 3.2)
        return (0.86 + 0.14 * enter) * pulse

    def ring_scale(t: float) -> float:
        radius = base_r * (0.86 + 0.14 * enter_of(t))
        pulse = 1.0 + 0.02 * math.sin(t * 3.2)
        return (radius * pulse) / base_r

    def dashed_scale(t: float) -> float:
        radius = base_r * (0.86 + 0.14 * enter_of(t))
        pulse = 1.0 + 0.02 * math.sin(t * 3.2)
        return (radius * pulse + 20.0) / (base_r + 20.0)

    layers: list = [
        {
            "id": "scene-detail",
            "image": "assets/scene-detail.png",
            "box": [W, H],
            "fit": "cover",
            "position": [round(W / 2, 3), round(H / 2, 3)],
        },
        {
            "id": "dim",
            "rect": f"{W}x{H}",
            "at": f"{fmt_num(W / 2)} {fmt_num(H / 2)}",
            "fill": "#03050A",
            "opacity": 0.42,
            "check": BLEED,
        },
        {
            "id": "magnifier",
            "image": "assets/magnifier.png",
            "box": [radius_px, radius_px],
            "fit": "fill",
            "at": f"{fmt_num(fx_c)} {fmt_num(fy_c)}",
            "anim": {"scale": keys_frames(radius_factor, frames, nd=5)},
        },
        {
            "id": "ring",
            "at": f"{fmt_num(fx_c)} {fmt_num(fy_c)}",
            "shapes": [{"ellipse": [radius_px, radius_px]}, {"stroke": ACCENT, "width": max(2.0, 7 * U)}],
            "anim": {"scale": keys_frames(ring_scale, frames, nd=5)},
        },
        {
            "id": "ring-dashed",
            "at": f"{fmt_num(fx_c)} {fmt_num(fy_c)}",
            "shapes": [
                {"ellipse": [radius_px + 40 * U, radius_px + 40 * U]},
                {
                    "stroke": ACCENT,
                    "width": max(1.5, 3 * U),
                    "opacity": 0.55,
                    "dash": 14,
                    "gap": 16,
                    "dash-offset": 0,
                    "anim": {"dash-offset": f"0 -> {fmt_num(-dur * 24, 3)} @0s-{time_s(dur)} linear"},
                },
            ],
            "anim": {"scale": keys_frames(dashed_scale, frames, nd=5)},
        },
    ]

    card_w, card_h = SAFE_W * 0.84, SAFE_H * (230 / 1020)
    card_x = SAFE_X + (SAFE_W - card_w) / 2.0
    card_y = ly(1 - 230 / 1020 - 150 / 1020)

    # Arrow: straight line + head, both following enter() and card lift().
    def arrow_points(t: float):
        enter = enter_of(t)
        lift = (1.0 - enter) * 42.0 * U
        x1 = card_x + card_w * 0.72
        y1 = card_y + lift
        radius = base_r * (0.86 + 0.14 * enter)
        x2 = fx_c + radius * 0.65
        y2 = fy_c + radius * 0.72
        ang = math.atan2(y2 - y1, x2 - x1)
        head = 17.0 * U
        hx1 = x2 - head * math.cos(ang - 0.42)
        hy1 = y2 - head * math.sin(ang - 0.42)
        hx2 = x2 - head * math.cos(ang + 0.42)
        hy2 = y2 - head * math.sin(ang + 0.42)
        return (x1, y1, x2, y2, hx1, hy1, hx2, hy2)

    line_keys = []
    head_keys = []
    for k in range(frames + 1):
        t = k / FPS
        x1, y1, x2, y2, hx1, hy1, hx2, hy2 = arrow_points(t)
        line_keys.append(
            [k, f"M{fmt_num(x1, 2)},{fmt_num(y1, 2)} L{fmt_num(x2, 2)},{fmt_num(y2, 2)}"]
        )
        head_keys.append(
            [
                k,
                f"M{fmt_num(x2, 2)},{fmt_num(y2, 2)} L{fmt_num(hx1, 2)},{fmt_num(hy1, 2)} "
                f"L{fmt_num(hx2, 2)},{fmt_num(hy2, 2)} Z",
            ]
        )

    layers.append(
        {
            "id": "arrow-line",
            "position": [0, 0],
            "anchor": [0, 0],
            "shapes": [
                {"path": line_keys[0][1], "anim": {"path": line_keys}},
                {"stroke": ACCENT, "width": max(2.0, 4 * U), "cap": "round"},
            ],
        }
    )
    layers.append(
        {
            "id": "arrow-head",
            "position": [0, 0],
            "anchor": [0, 0],
            "shapes": [
                {"path": head_keys[0][1], "anim": {"path": head_keys}},
                {"fill": ACCENT},
            ],
        }
    )

    enter_anim = {
        "opacity": "0 -> 1 @0.25s-0.95s out-expo",
        "y": f"rest+{fmt_num(42 * U)} -> rest @0.25s-0.95s out-expo",
    }
    layers.append(
        {
            "id": "card",
            "position": [0, 0],
            "anchor": [0, 0],
            "shapes": [
                {
                    "group": [
                        {"rect": [round(card_w, 3), card_h], "round": round(30 * U, 2)},
                        {"fill": "#080E1AE0"},
                        {"stroke": "#FFFFFF2E", "width": max(1.5, 2 * U)},
                    ],
                    "position": [round(card_x + card_w / 2.0, 3), round(card_y + card_h / 2.0, 3)],
                }
            ],
            "fx": [ds(14, 20, 0.45)],
            "anim": enter_anim,
        }
    )
    title = product["featureTitle"]
    detail = product["featureDetail"]
    ft_size, fd_size = 36 * U, 32 * U
    inner_w = card_w - 68 * U
    layers.append(
        text_layer(
            "feature-title",
            title,
            ft_size,
            900,
            "#FFFFFF",
            card_x + 34 * U + fit_size(title, ft_size, 900, inner_w)[1] / 2.0,
            card_y + card_h * (66 / 230),
            max_width=inner_w,
            align="left",
            anim={
                "opacity": "0 -> 1 @0.25s-0.95s out-expo",
                "y": f"rest+{fmt_num(42 * U)} -> rest @0.25s-0.95s out-expo",
            },
        )
    )
    layers.append(
        text_layer(
            "feature-detail",
            detail,
            fd_size,
            600,
            "#FFFFFFC7",
            card_x + 34 * U + fit_size(detail, fd_size, 600, inner_w)[1] / 2.0,
            card_y + card_h * (134 / 230),
            max_width=inner_w,
            align="left",
            anim={
                "opacity": "0 -> 1 @0.25s-0.95s out-expo",
                "y": f"rest+{fmt_num(42 * U)} -> rest @0.25s-0.95s out-expo",
            },
        )
    )
    return layers


def star_path(size: float = 34.0) -> str:
    s = size / 24.0
    pts = [
        (12, 3), (14.7, 9.2), (21.5, 9.9), (16.4, 14.4), (17.8, 21),
        (12, 17.6), (6.2, 21), (7.6, 14.4), (2.5, 9.9), (9.3, 9.2),
    ]
    coords = [((x - 12) * s, (y - 12) * s) for x, y in pts]
    parts = [f"M{fmt_num(coords[0][0], 2)},{fmt_num(coords[0][1], 2)}"]
    for x, y in coords[1:]:
        parts.append(f"L{fmt_num(x, 2)},{fmt_num(y, 2)}")
    parts.append("Z")
    return " ".join(parts)


def cart_paths(size: float = 42.0) -> tuple[str, list]:
    s = size / 24.0
    raw = [(3, 4.6), (6.4, 4.6), (9, 15.4), (19, 15.4), (21, 7.4), (6.4, 7.4)]
    coords = [(x * s, y * s) for x, y in raw]
    parts = [f"M{fmt_num(coords[0][0], 2)},{fmt_num(coords[0][1], 2)}"]
    for x, y in coords[1:]:
        parts.append(f"L{fmt_num(x, 2)},{fmt_num(y, 2)}")
    wheels = [
        {"ellipse": [round(3.2 * s, 2), round(3.2 * s, 2)], "position": [round(10.4 * s, 2), round(19 * s, 2)]},
        {"ellipse": [round(3.2 * s, 2), round(3.2 * s, 2)], "position": [round(16.8 * s, 2), round(19 * s, 2)]},
    ]
    return " ".join(parts), wheels


def build_cta(job: dict, dur: float) -> list:
    product = job["product"]
    card_w = SAFE_W * 0.86
    card_h = SAFE_H * 0.52
    card_x = SAFE_X + (SAFE_W - card_w) / 2.0
    card_top = ly(0.48) - card_h / 2.0
    card_cx = card_x + card_w / 2.0  # 506
    frames = int(round(dur * FPS - 0.001))

    layers: list = [
        {
            "id": "bg",
            "rect": f"{W}x{H}",
            "at": f"{fmt_num(W / 2)} {fmt_num(H / 2)}",
            "fill": BG,
            "check": BLEED,
        },
        {
            "id": "glow",
            "at": f"{fmt_num(W / 2)} {fmt_num(H * 0.45)}",
            "shapes": [
                {"ellipse": [round(W * 1.956, 2), round(W * 1.956, 2)]},
                {
                    "gradient-fill": [
                        {"stop": ACCENT, "opacity": 1.0, "offset": 0},
                        {"stop": "#000000", "opacity": 0.0, "offset": 1},
                    ],
                    "type": "radial",
                    "start": [0, 0],
                    "end": [round(W * 0.978, 2), 0],
                },
            ],
            "anim": {"opacity": keys_frames(lambda t: 0.14 + 0.1 * math.sin(1.4 * t), frames, nd=4)},
            "check": BLEED,
        },
        {
            "id": "dots",
            "at": f"{fmt_num(24 * U)} {fmt_num(24 * U)}",
            "shapes": [
                {"ellipse": [round(2.2 * U, 2), round(2.2 * U, 2)]},
                {"fill": "#FFFFFF", "opacity": 0.06},
                {"repeater": max(4, int(W // (48 * U))), "position": [round(48 * U, 2), 0]},
                {"repeater": max(6, int(H // (48 * U))), "position": [0, round(48 * U, 2)]},
            ],
            "check": {"unsafe": "intended"},
        },
    ]

    # Stars (no enter alpha in EndCardCTA; they only ride the card lift).
    star_groups = []
    s_size = 34.0 * U
    gap = s_size + 8.0 * U
    start_x = card_cx - (5 * gap) / 2.0 + gap / 2.0
    for i in range(5):
        cx_i = start_x + i * gap + 12.0 * (s_size / 24.0)
        cy_i = card_top + card_h * (66 / (1020 * 0.52)) + 12.0 * (s_size / 24.0)
        star_groups.append(
            {"group": [{"path": star_path(s_size)}], "position": [round(cx_i, 3), round(cy_i, 3)]}
        )
    layers.append(
        {
            "id": "stars",
            "position": [0, 0],
            "anchor": [0, 0],
            "shapes": [
                {
                    "group": [
                        {"path": star_path(s_size)},
                        {"fill": "#FBBF24"},
                        {"stroke": "#FBBF24", "width": max(1.5, 2 * U)},
                    ],
                    "position": [g["position"][0], g["position"][1]],
                }
                for g in star_groups
            ],
            "anim": {"y": f"rest+{fmt_num(46 * U)} -> rest @0.12s-0.9s out-expo"},
        }
    )

    layers.append(
        {
            "id": "card",
            "position": [0, 0],
            "anchor": [0, 0],
            "shapes": [
                {
                    "group": [
                        {"rect": [round(card_w, 3), round(card_h, 3)], "round": round(36 * U, 2)},
                        {"fill": "#FFFFFF", "opacity": 0.07},
                        {"stroke": "#FFFFFF", "width": max(1.5, 2 * U), "opacity": 0.18},
                    ],
                    "position": [round(card_cx, 3), round(card_top + card_h / 2.0, 3)],
                }
            ],
            "fx": [ds(20, 26, 0.5)],
            "anim": {
                "opacity": "0 -> 1 @0.12s-0.9s out-expo",
                "y": f"rest+{fmt_num(46 * U)} -> rest @0.12s-0.9s out-expo",
            },
        }
    )

    title = product["title"]
    layers.append(
        text_layer(
            "title",
            title,
            52 * U,
            900,
            "#FFFFFF",
            card_cx,
            card_top + card_h * 0.28,
            max_width=card_w * 0.82,
            anim={
                "opacity": "0 -> 1 @0.12s-0.9s out-expo",
                "y": f"rest+{fmt_num(46 * U)} -> rest @0.12s-0.9s out-expo",
            },
        )
    )

    price = product.get("price", "")
    if price:
        layers.append(
            text_layer(
                "price",
                price,
                86 * U,
                900,
                ACCENT,
                card_cx,
                card_top + card_h * 0.48,
                max_width=card_w * 0.8,
                fx=[ds(0, 11, 0.4)],
                anim={
                    "opacity": "0 -> 1 @0.45s-1.2s out-expo",
                    "y": f"rest+{fmt_num(46 * U)} -> rest @0.12s-0.9s out-expo",
                },
            )
        )

    compare_at = product.get("compareAt", "")
    if compare_at and price:
        cmp_size = 36.0 * U
        cmp_y = card_top + card_h * 0.61
        cmp_w = measure(compare_at, cmp_size, 700)
        eff_cmp, _ = fit_size(compare_at, cmp_size, 700, card_w * 0.6)
        layers.append(
            text_layer(
                "compare-at",
                compare_at,
                cmp_size,
                700,
                "#FFFFFF9E",
                card_cx,
                cmp_y,
                max_width=card_w * 0.6,
                check={"contrast": "intended"},
                anim={
                    "opacity": "0 -> 1 @0.55s-1.3s out-expo",
                    "y": f"rest+{fmt_num(46 * U)} -> rest @0.12s-0.9s out-expo",
                },
            )
        )
        del eff_cmp
        layers.append(
            {
                "id": "strike",
                "at": f"{fmt_num(card_cx)} {fmt_num(cmp_y)}",
                "shapes": [
                    {"group": [{"rect": [round(cmp_w + 12.0 * U, 2), max(2.0, 3 * U)]}, {"fill": "#FFFFFFB8"}]}
                ],
                "anim": {
                    "opacity": "0 -> 1 @0.55s-1.3s out-expo",
                    "y": f"rest+{fmt_num(46 * U)} -> rest @0.12s-0.9s out-expo",
                },
            }
        )

    # CTA button: pivot carries the pulse and the card lift; children carry fade.
    btn_w = min(card_w * 0.76, 620.0 * U)
    btn_h = 104.0 * U
    btn_y = card_top + card_h * 0.79
    btn_anim = {"opacity": "0 -> 1 @0.7s-1.35s out-expo"}

    def pulse(t: float) -> float:
        return 1.0 + 0.035 * math.sin(t * 4.5)

    layers.append(
        {
            "id": "cta-btn",
            "pivot": True,
            "at": f"{fmt_num(card_cx)} {fmt_num(btn_y)}",
            "anim": {
                "y": f"rest+{fmt_num(46 * U)} -> rest @0.12s-0.9s out-expo",
                "scale": keys_frames(pulse, frames, nd=5),
            },
        }
    )
    layers.append(
        {
            "id": "btn-rect",
            "parent": "cta-btn",
            "at": "0 0",
            "shapes": [
                {"rect": [round(btn_w, 3), round(btn_h, 3)], "round": round(btn_h / 2.0, 3)},
                {"fill": ACCENT},
            ],
            "fx": [ds(12, 17, 0.35)],
            "anim": btn_anim,
        }
    )

    cta_text = product.get("cta", "Compra ahora")
    icon_size = 42.0 * U
    cta_size = 36.0 * U
    gap_px = 14.0 * U
    cta_w = measure(cta_text, cta_size, 900)
    total_w = icon_size + gap_px + cta_w
    start_x = -total_w / 2.0
    cart_d, wheels = cart_paths(icon_size)
    layers.append(
        {
            "id": "btn-icon",
            "parent": "cta-btn",
            "at": f"{fmt_num(start_x, 2)} {fmt_num(-icon_size / 2.0, 2)}",
            "shapes": [
                {"path": cart_d},
                *wheels,
                {"stroke": "#041018", "width": max(1.5, 2.6 * U), "cap": "round", "join": "round"},
            ],
            "anim": {"opacity": "0 -> 1 @0.7s-1.35s out-expo"},
        }
    )
    cta_x = start_x + icon_size + gap_px
    cta_fit, _ = fit_size(cta_text, cta_size, 900, btn_w * 0.72)
    cta_eff_w = measure(cta_text, cta_fit, 900)
    layers.append(
        text_layer(
            "btn-text",
            cta_text,
            cta_size,
            900,
            "#041018",
            cta_x + cta_eff_w / 2.0,
            2.0,
            max_width=btn_w * 0.72,
            align="left",
            anim={"opacity": "0 -> 1 @0.7s-1.35s out-expo"},
            parent="cta-btn",
        )
    )

    layers.append(vignette_layer("vignette", 0.3))
    layers.append(grain_layer("grain", 0.035, 13))
    return layers


# ---------------------------------------------------------------------------
# Magnifier crop (base radius, 2x resolution)
# ---------------------------------------------------------------------------

def build_magnifier(scene_detail: Path, out_png: Path, focus_x: float = 0.5, focus_y: float = 0.55, zoom: float = 1.45):
    base_r = min(SAFE_W, SAFE_H) * 0.15  # 130.2
    fx_c = SAFE_X + SAFE_W * focus_x
    fy_c = SAFE_Y + SAFE_H * (0.16 + focus_y * 0.44)
    scale_out = 2  # 2x for crisp downsampling in nakkash
    side1 = base_r * 2.0
    out_side = int(round(side1 * scale_out))
    box1 = side1 * zoom  # 377.58 px at 1x
    box = box1 * scale_out
    src = Image.open(scene_detail).convert("RGB")
    iw, ih = src.size
    k = max(box / iw, box / ih)
    draw_w = int(round(iw * k))
    draw_h = int(round(ih * k))
    resized = src.resize((draw_w, draw_h), Image.Resampling.LANCZOS)
    center = out_side / 2.0
    dx = int(round(center + (box - draw_w) * focus_x))
    dy = int(round(center + (box - draw_h) * focus_y))
    canvas = Image.new("RGBA", (out_side, out_side), (0, 0, 0, 0))
    canvas.paste(resized, (dx, dy))
    # Antialiased circular mask.
    ss = 4
    mask_big = Image.new("L", (out_side * ss, out_side * ss), 0)
    md = ImageDraw.Draw(mask_big)
    r_big = (out_side * ss) / 2.0
    md.ellipse((0, 0, out_side * ss - 1, out_side * ss - 1), fill=255)
    mask = mask_big.resize((out_side, out_side), Image.Resampling.LANCZOS)
    canvas.putalpha(mask)
    out_png.parent.mkdir(parents=True, exist_ok=True)
    canvas.save(out_png)
    del r_big, fx_c, fy_c


# ---------------------------------------------------------------------------
# Captions and transitions
# ---------------------------------------------------------------------------

def build_dips() -> list:
    layers = []
    half = 0.2
    for i, boundary in enumerate(STARTS[1:], start=1):
        t0, t1 = boundary - half, boundary + half
        layers.append(
            {
                "id": f"dip-{i}",
                "rect": f"{W}x{H}",
                "at": f"{fmt_num(W / 2)} {fmt_num(H / 2)}",
                "fill": BG,
                "span": f"{time_s(t0)}-{time_s(t1)}",
                "opacity": 0,
                "anim": {
                    "opacity": [
                        [time_s(t0), 0, "cubic(.5,0,.5,1)"],
                        [time_s(boundary), 1, "cubic(.5,0,.5,1)"],
                        [time_s(t1), 0],
                    ]
                },
                "check": BLEED,
            }
        )
    return layers


def build_captions(captions_path: Path | None) -> list:
    if not captions_path or not captions_path.exists():
        return []
    raw = json.loads(captions_path.read_text(encoding="utf-8"))
    cues = raw if isinstance(raw, list) else raw.get("cues", [])
    layers: list = []
    # Sit the caption above the bottom edge of the safe box (TikTok's in-feed
    # buttons start there), scaled with the canvas and the safe height.
    y = ly(1 - 92 / 1020)
    size = 38.0 * U
    pad_x, pad_y = 28.0 * U, 14.0 * U
    max_w = SAFE_W - 64.0 * U
    for idx, cue in enumerate(cues):
        try:
            start = float(cue["start"])
            end = float(cue["end"])
            text = str(cue["text"]).strip()
        except Exception:
            continue
        if end <= start or not text:
            continue
        raw_w = measure(text, size, 700)
        tw = min(max_w, raw_w)
        box_w = tw + pad_x * 2
        box_h = size + pad_y * 2
        eff, _ = fit_size(text, size, 700, max_w)
        enter_end = min(end, start + 0.16)

        def cue_alpha(t: float) -> float:
            e = out_cubic(clamp((t - start) / 0.16))
            ex = out_cubic(clamp((end - t) / 0.14))
            return min(e, ex)

        # Sample alpha at the cue's edges and at each frame inside it.
        times = {round(start, 4), round(end, 4)}
        k0 = int(math.floor(start * FPS))
        k1 = int(math.ceil(end * FPS))
        for k in range(max(k0, 0), k1 + 1):
            t = k / FPS
            if start <= t <= end:
                times.add(round(t, 4))
        keys = []
        for t in sorted(times):
            a = 0.0 if t <= start or t >= end else cue_alpha(t)
            keys.append([time_s(t), round(a, 4)])
        opacity_track = keys
        y_track = f"rest+{fmt_num(12 * U)} -> rest @{time_s(start)}-{time_s(enter_end)} out-cubic"
        base_anim = {"opacity": opacity_track, "y": y_track}

        layers.append(
            {
                "id": f"caption-box-{idx}",
                "span": f"{time_s(start)}-{time_s(end)}",
                "at": f"{fmt_num(CX)} {fmt_num(y)}",
                "shapes": [
                    {"group": [{"rect": [round(box_w, 2), box_h], "round": round(16 * U, 2)}, {"fill": "#03050AD6"}, {"stroke": ACCENT, "width": max(1.2, 1.5 * U), "opacity": 0.45}]}
                ],
                "opacity": 0,
                "anim": base_anim,
            }
        )
        layers.append(
            text_layer(
                f"caption-{idx}",
                text,
                size,
                700,
                "#FFFFFF",
                CX,
                y,
                max_width=max_w,
                stroke="#00000099",
                stroke_width=max(1.0, 2 * U),
                anim=base_anim,
            )
        )
        layers[-1]["span"] = f"{time_s(start)}-{time_s(end)}"
        layers[-1]["opacity"] = 0
        layers[-1]["check"] = {"text_hold": "intended", "overlap": "intended", "contrast": "intended"}
    return layers


# ---------------------------------------------------------------------------
# Main
# ---------------------------------------------------------------------------

def main() -> None:
    global _FONT_PATH
    ap = argparse.ArgumentParser(description="Build the nakkash scene for vid_q20i_v2")
    ap.add_argument("--work", required=True, help="Work folder from the explainer scripts")
    ap.add_argument("--out", required=True, help="Output scene JSON (images go to <dir>/assets)")
    ap.add_argument("--job", default=str(Path(__file__).with_name("job.json")))
    ap.add_argument("--platform", default=None, help="tiktok, facebook, youtube or instagram (default: job platform)")
    ap.add_argument("--size", default=None, help="Output size WxH, e.g. 1080x1920, 1080x1350, 1080x1080, 1920x1080 (default: job size)")
    ap.add_argument("--nakkash-root", default=str(Path(__file__).resolve().parent.parent))
    args = ap.parse_args()

    nakkash_root = Path(args.nakkash_root).resolve()
    _FONT_PATH = font_path(nakkash_root)
    work = Path(args.work).resolve()
    out_path = Path(args.out).resolve()
    assets_dir = out_path.parent / "assets"
    assets_dir.mkdir(parents=True, exist_ok=True)
    job = json.loads(Path(args.job).read_text(encoding="utf-8"))

    size = resolve_size(job, args.size)
    fps = int(job.get("fps") or 30)
    platform = (args.platform or job.get("platform") or "tiktok").strip().lower()
    configure_layout(size, platform, fps, nakkash_root)

    # Copy the precomposed scene images.
    scenes_dir = work / "scenes"
    for scene_id in ("hero", "zoom", "lifestyle", "detail"):
        src = scenes_dir / f"scene-{scene_id}.png"
        if not src.exists():
            raise SystemExit(f"missing scene image: {src}")
        shutil.copyfile(src, assets_dir / f"scene-{scene_id}.png")

    # Magnifier crop from the detail scene.
    build_magnifier(scenes_dir / "scene-detail.png", assets_dir / "magnifier.png")

    hero_dur = DURATIONS[0]
    zoom_dur = DURATIONS[1]
    life_dur = DURATIONS[2]
    detail_dur = DURATIONS[3]
    cta_dur = DURATIONS[4]

    comps = {
        "hero": {"size": f"{W}x{H}", "dur": time_s(hero_dur), "layers": build_hero(job, hero_dur)},
        "zoom": {"size": f"{W}x{H}", "dur": time_s(zoom_dur), "layers": build_zoom(zoom_dur)},
        "lifestyle": {"size": f"{W}x{H}", "dur": time_s(life_dur), "layers": build_lifestyle(job, life_dur)},
        "detail": {"size": f"{W}x{H}", "dur": time_s(detail_dur), "layers": build_detail(job, detail_dur)},
        "cta": {"size": f"{W}x{H}", "dur": time_s(cta_dur), "layers": build_cta(job, cta_dur)},
    }

    root_layers: list = []
    for idx, ((scene_id, _ms), start, dur) in enumerate(zip(SCENES, STARTS, DURATIONS)):
        layer = {
            "id": f"scene-{scene_id}",
            "comp": scene_id,
            "at": f"{fmt_num(W / 2)} {fmt_num(H / 2)}",
            "span": f"{time_s(start)}-{time_s(start + dur)}",
        }
        if start > 0:
            layer["offset"] = time_s(start)
        root_layers.append(layer)
    root_layers += build_dips()
    # Captions are added by `nakkash captions` (D232) after this scene is
    # written, so they are measured in nakkash's own fonts and validated by
    # `check` instead of being baked in Python.
    # The mastered mix, played by nakkash as an audio layer: the render
    # encodes its AAC and masters it with no ffmpeg step.
    mix = work / "mix.wav"
    if mix.exists():
        shutil.copyfile(mix, assets_dir / "mix.wav")
        root_layers.append({"id": "voice", "audio": "assets/mix.wav"})

    scene = {
        "nakkash": 1,
        "size": f"{W}x{H}",
        "fps": FPS,
        "dur": time_s(TOTAL),
        "bg": BG,
        "comps": comps,
        "layers": root_layers,
    }
    out_path.write_text(json.dumps(strip_private(scene), ensure_ascii=False, indent=1), encoding="utf-8")
    print(json.dumps({"ok": True, "scene": str(out_path), "assets": str(assets_dir), "layers": len(root_layers)}))


if __name__ == "__main__":
    main()
