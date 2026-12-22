#!/usr/bin/env python3
"""Build a nakkash scene from one of the ReelVidra product templates.

A template (`nakkash/templates/<slug>.json`) declares slots, beats and QC.
An instance (the job payload `slots` object) fills each slot. This script
turns both into a scene JSON with one composition per beat, scaled to the
requested size and platform safe area. Image assets are copied next to the
scene so `nakkash check` and `nakkash render` can run on it.
"""
from __future__ import annotations

import argparse
import json
import shutil
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import build_scene as bs  # noqa: E402

ANIM_IN = {
    "opacity": "0 -> 1 @0s-0.45s out-expo",
    "y": "rest+28 -> rest @0s-0.45s out-expo",
}
UNSAFE_CHECK = {"unsafe": "intended"}


def configure_globals(size: tuple[int, int], platform: str, fps: int, nakkash_root: Path) -> None:
    bs.configure_layout(size, platform, fps, nakkash_root)


def resolve_value(slots: dict, values: dict, sid: str, default: str = "") -> str:
    if sid in values and str(values[sid]).strip() != "":
        return str(values[sid]).strip()
    meta = slots.get(sid) or {}
    if "default" in meta:
        return str(meta["default"])
    if meta.get("type") == "image":
        return ""
    return default


def resolve_color(slots: dict, values: dict, sid: str, fallback: str) -> str:
    raw = resolve_value(slots, values, sid, fallback).strip()
    if not (len(raw) == 7 and raw.startswith("#")):
        return fallback
    try:
        int(raw[1:], 16)
    except ValueError:
        return fallback
    return raw


def image_layer(beat_id: str, asset: str, dur: float, motion: str) -> dict:
    W, H = bs.W, bs.H
    layer: dict = {
        "id": f"photo-{beat_id}",
        "image": asset,
        "box": [W, H],
        "fit": "cover",
        "position": [round(W / 2, 3), round(H / 2, 3)],
        "anim": {"opacity": "0 -> 1 @0s-0.4s out-expo"},
    }
    curve = f"@0s-{bs.time_s(dur)} cubic(.5,0,.5,1)"
    if motion == "kenburns":
        x0 = W / 2 + 0.025 * W
        x1 = W / 2 - 0.025 * W
        y0 = H / 2 - 0.015 * H
        y1 = H / 2 + 0.015 * H
        layer["position"] = [round(x0, 3), round(y0, 3)]
        layer["anim"]["x"] = f"{bs.fmt_num(x0, 3)} -> {bs.fmt_num(x1, 3)} {curve}"
        layer["anim"]["y"] = f"{bs.fmt_num(y0, 3)} -> {bs.fmt_num(y1, 3)} {curve}"
        layer["anim"]["scale"] = f"1 -> 1.1 {curve}"
    elif motion == "zoom":
        layer["anim"]["scale"] = f"1 -> 1.14 {curve}"
    else:
        layer["anim"]["scale"] = f"1.04 -> 1 {curve}"
    return layer


def glow_layer(accent: str, strength: float = 0.16) -> dict:
    W, H = bs.W, bs.H
    width = round(W * 1.9, 2)
    return {
        "id": "glow",
        "at": f"{bs.fmt_num(W / 2)} {bs.fmt_num(H * 0.45)}",
        "shapes": [
            {"ellipse": [width, width]},
            {
                "gradient-fill": [
                    {"stop": accent, "opacity": 1.0, "offset": 0},
                    {"stop": "#000000", "opacity": 0.0, "offset": 1},
                ],
                "type": "radial",
                "start": [0, 0],
                "end": [round(width / 2, 2), 0],
            },
        ],
        "opacity": strength,
        "check": bs.BLEED,
    }


def fade_slide(layer_id: str, enter: float = 0.0) -> dict:
    start = f"{bs.fmt_num(enter)}s"
    end = f"{bs.fmt_num(enter + 0.45)}s"
    return {
        "id": layer_id,
        "anim": {
            "opacity": f"0 -> 1 @{start}-{end} out-expo",
            "y": f"rest+{bs.fmt_num(28 * bs.U)} -> rest @{start}-{end} out-expo",
        },
    }


def pill(layer_id: str, text: str, fill: str, y: float, enter: float = 0.0, max_width: float | None = None) -> list:
    U = bs.U
    size = 40 * U
    limit = max_width if max_width is not None else bs.SAFE_W * 0.78
    eff, width = bs.fit_size(text, size, 800, limit)
    pad_x, h = 32 * U, 78 * U
    rect_w = min(bs.SAFE_W, width + pad_x * 2)
    base = {
        "id": layer_id,
        "at": f"{bs.fmt_num(bs.CX)} {bs.fmt_num(y)}",
        "shapes": [{"rect": [round(rect_w, 2), round(h, 2)], "round": round(h / 2, 2)}, {"fill": "#03060CCC"}],
    }
    anim = fade_slide(layer_id, enter)
    base["anim"] = anim["anim"]
    txt = bs.text_layer(
        f"{layer_id}-text",
        text,
        eff,
        800,
        fill,
        bs.CX,
        y,
        max_width=limit,
        anim={
            "opacity": f"0 -> 1 @{bs.fmt_num(enter)}s-{bs.fmt_num(enter + 0.45)}s out-expo",
            "y": f"rest+{bs.fmt_num(28 * U)} -> rest @{bs.fmt_num(enter)}s-{bs.fmt_num(enter + 0.45)}s out-expo",
        },
        check=UNSAFE_CHECK,
    )
    return [base, txt]


# ---------------------------------------------------------------------------
# Beat visuals
# ---------------------------------------------------------------------------


def visual_image_full(beat: dict, slots: dict, values: dict, assets: dict, dur: float, idx: int) -> list:
    U = bs.U
    layers: list = []
    img = assets.get(beat.get("image", ""))
    motion = ["kenburns", "zoom", "breath"][idx % 3]
    if img:
        layers.append(image_layer(beat["id"], img, dur, motion))
    layers += bs.scrim_layers()

    role = beat.get("role", "body")
    text_sid = beat.get("text")
    text = resolve_value(slots, values, text_sid) if text_sid else str(beat.get("literal", ""))
    if text:
        if role == "title":
            layers.append(
                bs.text_layer(
                    "title",
                    text,
                    58 * U,
                    900,
                    "#FFFFFF",
                    bs.CX,
                    bs.ly(92 / 1020),
                    max_width=bs.SAFE_W * (0.72 if beat.get("badge") else 0.88),
                    fx=[bs.ds(0, 9, 0.55)],
                    anim=ANIM_IN,
                )
            )
        elif role == "label":
            layers += pill(
                "label-pill",
                text,
                bs.ACCENT,
                bs.ly(96 / 1020),
                max_width=bs.SAFE_W * (0.58 if beat.get("badge") else 0.78),
            )
        else:
            # Keep body text above the caption band: captions sit 92 px
            # above the safe bottom edge (y=1168 on 1080x1920 TikTok), so the
            # body plate must leave room for a 66 px caption box below it.
            body_y = bs.ly(1 - 280 / 1020)
            body_anim = {
                "opacity": "0 -> 1 @0s-0.45s out-expo",
                "y": f"rest+{bs.fmt_num(28 * U)} -> rest @0s-0.45s out-expo",
            }
            body = bs.text_layer(
                "body",
                text,
                38 * U,
                800,
                "#FFFFFF",
                bs.CX,
                body_y,
                max_width=bs.SAFE_W * 0.86,
                stroke="#000000",
                stroke_width=max(4.0 * U, 4.0),
                fx=[bs.ds(0, 8, 0.6)],
                anim=body_anim,
            )
            measured = float(body.get("_measured_width") or 0.0)
            plate_w = min(bs.SAFE_W, measured + 56 * U)
            plate_h = 76 * U
            layers.append(
                {
                    "id": "body-plate",
                    "at": f"{bs.fmt_num(bs.CX)} {bs.fmt_num(body_y)}",
                    "shapes": [
                        {"rect": [round(plate_w, 2), round(plate_h, 2)], "round": round(18 * U, 2)},
                        {"fill": "#03060CE6"},
                    ],
                    "anim": body_anim,
                }
            )
            layers.append(body)

    badge = beat.get("badge")
    if badge:
        r = 44 * U
        bx, by = bs.lx(1) - r - 6 * U, max(bs.SAFE_Y + r, bs.ly(30 / 1020))
        layers.append(
            {
                "id": "badge",
                "at": f"{bs.fmt_num(bx)} {bs.fmt_num(by)}",
                "shapes": [
                    {"ellipse": [round(r * 2, 2), round(r * 2, 2)]},
                    {"fill": bs.ACCENT},
                ],
                "anim": {
                    "opacity": "0 -> 1 @0.25s-0.55s out-expo",
                    "scale": "0.6 -> 1 @0.25s-0.75s out-back",
                },
            }
        )
        layers.append(
            bs.text_layer(
                "badge-text",
                badge,
                46 * U,
                900,
                "#041018",
                bx,
                by,
                anim={"opacity": "0 -> 1 @0.3s-0.6s out-expo"},
            )
        )

    price_left = beat.get("price_left")
    if price_left:
        price = resolve_value(slots, values, price_left)
        if price:
            price_y = bs.ly(1 - 320 / 1020)
            price_anim = {
                "opacity": "0 -> 1 @0.3s-0.8s out-expo",
                "y": f"rest+{bs.fmt_num(24 * U)} -> rest @0.3s-0.8s out-expo",
            }
            price_layer = bs.text_layer(
                "price-left",
                price,
                54 * U,
                900,
                bs.ACCENT,
                bs.CX,
                price_y,
                max_width=bs.SAFE_W * 0.7,
                fx=[bs.ds(0, 9, 0.5)],
                anim=price_anim,
            )
            measured = float(price_layer.get("_measured_width") or 0.0)
            plate_w = min(bs.SAFE_W, measured + 56 * U)
            plate_h = 76 * U
            layers.append(
                {
                    "id": "price-left-plate",
                    "at": f"{bs.fmt_num(bs.CX)} {bs.fmt_num(price_y)}",
                    "shapes": [
                        {"rect": [round(plate_w, 2), round(plate_h, 2)], "round": round(18 * U, 2)},
                        {"fill": "#03060CE6"},
                    ],
                    "anim": price_anim,
                }
            )
            layers.append(price_layer)
    layers.append(bs.vignette_layer("vignette", 0.24))
    layers.append(bs.grain_layer("grain", 0.03, 11))
    return layers


def visual_split(beat: dict, slots: dict, values: dict, assets: dict, dur: float) -> list:
    U = bs.U
    W, H = bs.W, bs.H
    layers: list = []
    images = [assets.get(sid) for sid in beat.get("images", [])]
    half = W / 2.0
    for i, asset in enumerate(images[:2]):
        if not asset:
            continue
        x = half / 2.0 + i * half
        layer = {
            "id": f"split-{i}",
            "image": asset,
            "box": [round(half, 2), H],
            "fit": "cover",
            "position": [round(x, 3), round(H / 2, 3)],
            "anim": {"opacity": "0 -> 1 @0s-0.45s out-expo"},
            "check": UNSAFE_CHECK,
        }
        if i == 1:
            layer["anim"]["x"] = f"{bs.fmt_num(x + 0.04 * W, 3)} -> {bs.fmt_num(x, 3)} @0s-{bs.time_s(dur)} out-cubic"
        layers.append(layer)
    layers.append(
        {
            "id": "split-divider",
            "at": f"{bs.fmt_num(half)} {bs.fmt_num(H / 2)}",
            "shapes": [{"rect": [round(6 * U, 2), H]}, {"fill": bs.ACCENT}],
            "anim": {"opacity": "0 -> 1 @0.25s-0.7s out-expo"},
            "check": bs.BLEED,
        }
    )
    labels = beat.get("labels") or []
    for i, sid in enumerate(labels[:2]):
        if not sid:
            continue
        text = resolve_value(slots, values, sid) if sid in slots else str(sid)
        if not text:
            continue
        x = half / 2.0 + i * half
        label_bg = {
            "id": f"split-label-bg-{i}",
            "at": f"{bs.fmt_num(x)} {bs.fmt_num(bs.SAFE_Y + bs.SAFE_H * 0.08)}",
            "shapes": [
                {"rect": [round(half * 0.66, 2), round(92 * U, 2)], "round": round(24 * U, 2)},
                {"fill": "#03060CD9"},
            ],
            "anim": {"opacity": "0 -> 1 @0.35s-0.8s out-expo"},
        }
        layers.append(label_bg)
        layers.append(
            bs.text_layer(
                f"split-label-{i}",
                text,
                48 * U,
                900,
                bs.ACCENT,
                x,
                bs.SAFE_Y + bs.SAFE_H * 0.08,
                max_width=half * 0.6,
                anim={
                    "opacity": "0 -> 1 @0.35s-0.85s out-expo",
                    "y": f"rest+{bs.fmt_num(24 * U)} -> rest @0.35s-0.85s out-expo",
                },
            )
        )
    layers.append(bs.vignette_layer("vignette", 0.2))
    layers.append(bs.grain_layer("grain", 0.03, 11))
    return layers


def visual_text_card(beat: dict, slots: dict, values: dict, accent: str, dur: float) -> list:
    U = bs.U
    cy = bs.SAFE_Y + bs.SAFE_H / 2.0
    text = resolve_value(slots, values, beat["text"]) if beat.get("text") else str(beat.get("literal", ""))
    sub = resolve_value(slots, values, beat.get("sub", "")) if beat.get("sub") else ""
    layers: list = [glow_layer(accent, 0.18)]
    base_y = cy - (44 * U if sub else 0)
    layers.append(
        bs.text_layer(
            "card-title",
            text,
            54 * U,
            900,
            "#FFFFFF",
            bs.CX,
            base_y,
            max_width=bs.SAFE_W * 0.84,
            fx=[bs.ds(0, 10, 0.5)],
            anim=ANIM_IN,
        )
    )
    if sub:
        layers.append(
            bs.text_layer(
                "card-sub",
                sub,
                36 * U,
                600,
                "#FFFFFFD9",
                bs.CX,
                cy + 74 * U,
                max_width=bs.SAFE_W * 0.84,
                anim={
                    "opacity": "0 -> 1 @0.35s-0.85s out-expo",
                    "y": f"rest+{bs.fmt_num(28 * U)} -> rest @0.35s-0.85s out-expo",
                },
            )
        )
    layers.append(bs.vignette_layer("vignette", 0.3))
    layers.append(bs.grain_layer("grain", 0.04, 13))
    return layers


def visual_price(beat: dict, slots: dict, values: dict, accent: str, dur: float) -> list:
    U = bs.U
    cy = bs.SAFE_Y + bs.SAFE_H / 2.0
    price = resolve_value(slots, values, beat.get("price", ""))
    layers: list = [glow_layer(accent, 0.22)]
    layers.append(
        bs.text_layer(
            "price",
            price,
            132 * U,
            900,
            accent,
            bs.CX,
            cy,
            max_width=bs.SAFE_W * 0.82,
            fx=[bs.ds(0, 18, 0.55)],
            anim={
                "opacity": "0 -> 1 @0.15s-0.6s out-expo",
                "scale": "0.7 -> 1 @0.15s-0.7s out-back",
            },
        )
    )
    bar_w = min(bs.SAFE_W * 0.6, 560 * U)
    layers.append(
        {
            "id": "price-bar",
            "at": f"{bs.fmt_num(bs.CX)} {bs.fmt_num(cy + 112 * U)}",
            "shapes": [
                {"rect": [round(bar_w, 2), round(8 * U, 2)], "round": round(4 * U, 2)},
                {"fill": accent},
            ],
            "anim": {"opacity": "0 -> 1 @0.35s-0.8s out-expo"},
        }
    )
    layers.append(bs.vignette_layer("vignette", 0.3))
    layers.append(bs.grain_layer("grain", 0.04, 13))
    return layers


def visual_price_cta(beat: dict, slots: dict, values: dict, accent: str, dur: float) -> list:
    U = bs.U
    cy = bs.SAFE_Y + bs.SAFE_H / 2.0
    price = resolve_value(slots, values, beat.get("price", ""))
    cta_text = resolve_value(slots, values, beat.get("text", ""), "Compra ahora")
    btn_w = min(bs.SAFE_W * 0.78, 680 * U)
    btn_h = 112 * U
    btn_y = cy + 104 * U
    layers: list = [glow_layer(accent, 0.22)]
    layers.append(
        bs.text_layer(
            "price",
            price,
            116 * U,
            900,
            accent,
            bs.CX,
            cy - 86 * U,
            max_width=bs.SAFE_W * 0.82,
            fx=[bs.ds(0, 16, 0.55)],
            anim={
                "opacity": "0 -> 1 @0s-0.5s out-expo",
                "scale": "0.7 -> 1 @0s-0.6s out-back",
            },
        )
    )
    layers.append(
        {
            "id": "cta-btn",
            "at": f"{bs.fmt_num(bs.CX)} {bs.fmt_num(btn_y)}",
            "shapes": [
                {"rect": [round(btn_w, 2), round(btn_h, 2)], "round": round(btn_h / 2, 2)},
                {"fill": accent},
            ],
            "fx": [bs.ds(12, 17, 0.35)],
            "anim": {
                "opacity": "0 -> 1 @0.75s-1.2s out-expo",
                "scale": "0.9 -> 1 @0.75s-1.3s out-back",
            },
        }
    )
    layers.append(
        bs.text_layer(
            "cta-text",
            cta_text,
            40 * U,
            900,
            "#041018",
            bs.CX,
            btn_y,
            max_width=btn_w * 0.84,
            anim={"opacity": "0 -> 1 @0.8s-1.25s out-expo"},
        )
    )
    layers.append(bs.vignette_layer("vignette", 0.3))
    layers.append(bs.grain_layer("grain", 0.04, 13))
    return layers


def visual_cta(beat: dict, slots: dict, values: dict, accent: str, dur: float) -> list:
    U = bs.U
    cy = bs.SAFE_Y + bs.SAFE_H / 2.0
    cta_text = resolve_value(slots, values, beat.get("text", ""), "Compra ahora")
    sub = resolve_value(slots, values, beat.get("sub", "")) if beat.get("sub") else ""
    btn_w = min(bs.SAFE_W * 0.78, 680 * U)
    btn_h = 116 * U
    btn_y = cy + (70 * U if sub else 0)
    layers: list = [glow_layer(accent, 0.22)]
    if sub:
        layers.append(
            bs.text_layer(
                "cta-sub",
                sub,
                48 * U,
                900,
                "#FFFFFF",
                bs.CX,
                cy - 90 * U,
                max_width=bs.SAFE_W * 0.86,
                fx=[bs.ds(0, 9, 0.5)],
                anim=ANIM_IN,
            )
        )
    layers.append(
        {
            "id": "cta-btn",
            "at": f"{bs.fmt_num(bs.CX)} {bs.fmt_num(btn_y)}",
            "shapes": [
                {"rect": [round(btn_w, 2), round(btn_h, 2)], "round": round(btn_h / 2, 2)},
                {"fill": accent},
            ],
            "fx": [bs.ds(12, 17, 0.35)],
            "anim": {
                "opacity": "0 -> 1 @0.25s-0.75s out-expo",
                "scale": "0.9 -> 1 @0.25s-0.85s out-back",
            },
        }
    )
    layers.append(
        bs.text_layer(
            "cta-text",
            cta_text,
            40 * U,
            900,
            "#041018",
            bs.CX,
            btn_y,
            max_width=btn_w * 0.84,
            anim={"opacity": "0 -> 1 @0.35s-0.85s out-expo"},
        )
    )
    layers.append(bs.vignette_layer("vignette", 0.3))
    layers.append(bs.grain_layer("grain", 0.04, 13))
    return layers


def visual_rating(beat: dict, slots: dict, values: dict, accent: str, dur: float) -> list:
    U = bs.U
    cy = bs.SAFE_Y + bs.SAFE_H / 2.0
    rating = resolve_value(slots, values, beat.get("rating", ""), "4.5")
    reviews = resolve_value(slots, values, beat.get("reviews", ""))
    try:
        stars_n = max(1, min(5, int(round(float(str(rating).replace(",", "."))))))
    except ValueError:
        stars_n = 5
    layers: list = [glow_layer(accent, 0.16)]
    layers.append(
        {
            "id": "rating-card",
            "at": f"{bs.fmt_num(bs.CX)} {bs.fmt_num(cy)}",
            "shapes": [
                {"rect": [round(bs.SAFE_W * 0.84, 2), round(460 * U, 2)], "round": round(40 * U, 2)},
                {"fill": "#FFFFFF12"},
                {"stroke": "#FFFFFF2E", "width": max(1.5, 2 * U)},
            ],
            "fx": [bs.ds(20, 26, 0.5)],
            "anim": {
                "opacity": "0 -> 1 @0.1s-0.6s out-expo",
                "y": f"rest+{bs.fmt_num(40 * U)} -> rest @0.1s-0.6s out-expo",
            },
        }
    )
    layers.append(
        bs.text_layer(
            "rating-stars",
            "\u2605" * stars_n,
            58 * U,
            900,
            accent,
            bs.CX,
            cy - 120 * U,
            anim={"opacity": "0 -> 1 @0.2s-0.7s out-expo"},
        )
    )
    layers.append(
        bs.text_layer(
            "rating-value",
            str(rating),
            84 * U,
            900,
            "#FFFFFF",
            bs.CX,
            cy + 10 * U,
            anim={
                "opacity": "0 -> 1 @0.25s-0.75s out-expo",
                "scale": "0.8 -> 1 @0.25s-0.8s out-back",
            },
        )
    )
    if reviews:
        layers.append(
            bs.text_layer(
                "rating-reviews",
                reviews,
                34 * U,
                600,
                "#FFFFFFC7",
                bs.CX,
                cy + 120 * U,
                max_width=bs.SAFE_W * 0.72,
                anim={"opacity": "0 -> 1 @0.35s-0.85s out-expo"},
            )
        )
    layers.append(bs.vignette_layer("vignette", 0.3))
    layers.append(bs.grain_layer("grain", 0.04, 13))
    return layers


def visual_ficha(beat: dict, slots: dict, values: dict, accent: str, dur: float) -> list:
    U = bs.U
    cy = bs.SAFE_Y + bs.SAFE_H / 2.0
    title = resolve_value(slots, values, beat.get("text", ""))
    sub = resolve_value(slots, values, beat.get("sub", ""))
    price = resolve_value(slots, values, beat.get("price", ""))
    card_w, card_h = bs.SAFE_W * 0.84, 560 * U
    layers: list = [glow_layer(accent, 0.16)]
    layers.append(
        {
            "id": "ficha-card",
            "at": f"{bs.fmt_num(bs.CX)} {bs.fmt_num(cy)}",
            "shapes": [
                {"rect": [round(card_w, 2), round(card_h, 2)], "round": round(40 * U, 2)},
                {"fill": "#FFFFFF0F"},
                {"stroke": accent, "width": max(1.5, 3 * U), "opacity": 0.6},
            ],
            "fx": [bs.ds(20, 26, 0.5)],
            "anim": {
                "opacity": "0 -> 1 @0.1s-0.6s out-expo",
                "y": f"rest+{bs.fmt_num(40 * U)} -> rest @0.1s-0.6s out-expo",
            },
        }
    )
    layers.append(
        bs.text_layer(
            "ficha-title",
            title,
            50 * U,
            900,
            "#FFFFFF",
            bs.CX,
            cy - 150 * U,
            max_width=card_w * 0.84,
            anim=ANIM_IN,
        )
    )
    layers.append(
        bs.text_layer(
            "ficha-sub",
            sub,
            36 * U,
            700,
            accent,
            bs.CX,
            cy - 56 * U,
            max_width=card_w * 0.84,
            anim={"opacity": "0 -> 1 @0.25s-0.7s out-expo"},
        )
    )
    layers.append(
        {
            "id": "ficha-line",
            "at": f"{bs.fmt_num(bs.CX)} {bs.fmt_num(cy + 14 * U)}",
            "shapes": [{"rect": [round(card_w * 0.62, 2), round(4 * U, 2)]}, {"fill": "#FFFFFF33"}],
            "anim": {"opacity": "0 -> 1 @0.3s-0.7s out-expo"},
        }
    )
    layers.append(
        bs.text_layer(
            "ficha-price",
            price,
            92 * U,
            900,
            "#FFFFFF",
            bs.CX,
            cy + 120 * U,
            max_width=card_w * 0.8,
            fx=[bs.ds(0, 14, 0.5)],
            anim={
                "opacity": "0 -> 1 @0.3s-0.8s out-expo",
                "scale": "0.8 -> 1 @0.3s-0.85s out-back",
            },
        )
    )
    layers.append(bs.vignette_layer("vignette", 0.3))
    layers.append(bs.grain_layer("grain", 0.04, 13))
    return layers


def visual_score(beat: dict, slots: dict, values: dict, accent: str, dur: float) -> list:
    U = bs.U
    cy = bs.SAFE_Y + bs.SAFE_H / 2.0
    category = resolve_value(slots, values, beat.get("text", ""))
    number = resolve_value(slots, values, beat.get("number", ""), "0")
    layers: list = [glow_layer(accent, 0.18)]
    layers.append(
        bs.text_layer(
            "score-category",
            category,
            46 * U,
            800,
            "#FFFFFF",
            bs.CX,
            cy - 130 * U,
            max_width=bs.SAFE_W * 0.86,
            fx=[bs.ds(0, 8, 0.55)],
            anim=ANIM_IN,
        )
    )
    layers.append(
        bs.text_layer(
            "score-number",
            f"{number}/10",
            150 * U,
            900,
            accent,
            bs.CX,
            cy + 20 * U,
            max_width=bs.SAFE_W * 0.86,
            fx=[bs.ds(0, 18, 0.55)],
            anim={
                "opacity": "0 -> 1 @0.15s-0.65s out-expo",
                "scale": "0.7 -> 1 @0.15s-0.75s out-back",
            },
        )
    )
    bar_w = min(bs.SAFE_W * 0.7, 620 * U)
    layers.append(
        {
            "id": "score-bar",
            "at": f"{bs.fmt_num(bs.CX)} {bs.fmt_num(cy + 140 * U)}",
            "shapes": [
                {"rect": [round(bar_w, 2), round(10 * U, 2)], "round": round(5 * U, 2)},
                {"fill": accent},
            ],
            "anim": {"opacity": "0 -> 1 @0.3s-0.8s out-expo"},
        }
    )
    layers.append(bs.vignette_layer("vignette", 0.3))
    layers.append(bs.grain_layer("grain", 0.04, 13))
    return layers


def visual_score_total(beat: dict, slots: dict, values: dict, accent: str, dur: float) -> list:
    U = bs.U
    cy = bs.SAFE_Y + bs.SAFE_H / 2.0
    number = resolve_value(slots, values, beat.get("number", ""), "0")
    verdict = resolve_value(slots, values, beat.get("sub", ""))
    layers: list = [glow_layer(accent, 0.22)]
    layers.append(
        bs.text_layer(
            "score-total",
            f"{number}/10",
            176 * U,
            900,
            accent,
            bs.CX,
            cy - 30 * U,
            max_width=bs.SAFE_W * 0.88,
            fx=[bs.ds(0, 18, 0.55)],
            anim={
                "opacity": "0 -> 1 @0.1s-0.6s out-expo",
                "scale": "0.7 -> 1 @0.1s-0.75s out-back",
            },
        )
    )
    if verdict:
        layers.append(
            bs.text_layer(
                "score-verdict",
                verdict,
                46 * U,
                800,
                "#FFFFFF",
                bs.CX,
                cy + 120 * U,
                max_width=bs.SAFE_W * 0.86,
                anim={
                    "opacity": "0 -> 1 @0.35s-0.85s out-expo",
                    "y": f"rest+{bs.fmt_num(28 * U)} -> rest @0.35s-0.85s out-expo",
                },
            )
        )
    layers.append(bs.vignette_layer("vignette", 0.3))
    layers.append(bs.grain_layer("grain", 0.04, 13))
    return layers


# ---------------------------------------------------------------------------
# Main
# ---------------------------------------------------------------------------


def main() -> None:
    ap = argparse.ArgumentParser(description="Build a nakkash scene from a ReelVidra template")
    ap.add_argument("--template", required=True, help="Template name or path to templates/<slug>.json")
    ap.add_argument("--instance", required=True, help="Instance JSON with `slots` values (or a full job JSON)")
    ap.add_argument("--work", required=True, help="Work folder with mix.wav and relative assets")
    ap.add_argument("--out", required=True, help="Output scene JSON (assets go to <dir>/assets)")
    ap.add_argument("--platform", default=None, help="tiktok, facebook, youtube or instagram")
    ap.add_argument("--size", default=None, help="Output size WxH (default: instance size or 1080x1920)")
    ap.add_argument("--nakkash-root", default=str(Path(__file__).resolve().parent.parent))
    args = ap.parse_args()

    nakkash_root = Path(args.nakkash_root).resolve()
    work = Path(args.work).resolve()
    out_path = Path(args.out).resolve()
    assets_dir = out_path.parent / "assets"
    assets_dir.mkdir(parents=True, exist_ok=True)

    template_path = Path(args.template)
    if not template_path.exists():
        candidate = nakkash_root / "templates" / f"{args.template}.json"
        if candidate.exists():
            template_path = candidate
        else:
            candidate = nakkash_root / "templates" / args.template
            if candidate.exists():
                template_path = candidate
            else:
                raise SystemExit(f"template not found: {args.template}")
    template = json.loads(template_path.read_text(encoding="utf-8"))

    inst_path = Path(args.instance).resolve()
    inst = json.loads(inst_path.read_text(encoding="utf-8"))
    if isinstance(inst.get("slots"), dict):
        values = inst["slots"]
    elif isinstance(inst.get("product"), dict):
        values = {}
    else:
        values = inst if all(not isinstance(v, dict) for v in inst.values()) else {}

    slots: dict = template.get("slots", {})
    beats: list = template.get("beats", [])
    if not beats:
        raise SystemExit("template has no beats")
    fps = int(inst.get("fps") or template.get("fps") or 30)
    size = bs.resolve_size(inst, args.size)
    platform = str(args.platform or inst.get("platform") or "tiktok").strip().lower()
    configure_globals(size, platform, fps, nakkash_root)
    U = bs.U
    bs.ACCENT = resolve_color(slots, values, "accent", "#22D3EE")
    card_bg = resolve_color(slots, values, "background", "#0B1020")
    bs.BG = card_bg
    accent = bs.ACCENT

    # Copy instance images next to the scene and remember their relative paths.
    assets: dict[str, str] = {}
    base_dir = inst_path.parent
    for sid, meta in slots.items():
        if meta.get("type") != "image":
            continue
        raw = str(values.get(sid, "")).strip()
        if not raw:
            continue
        src = Path(raw)
        if not src.is_absolute():
            src = (base_dir / raw).resolve()
        if not src.exists():
            raise SystemExit(f"missing image for slot `{sid}`: {src}")
        ext = src.suffix.lower() or ".png"
        dst = assets_dir / f"img-{sid}{ext}"
        shutil.copyfile(src, dst)
        assets[sid] = f"assets/{dst.name}"

    comps: dict = {}
    root_layers: list = []
    total = 0.0
    for idx, beat in enumerate(beats):
        start = float(beat.get("start", total))
        end = float(beat.get("end", start))
        dur = max(0.4, end - start)
        total = max(total, end)
        visual = beat.get("visual", "image_full")
        if visual == "image_full":
            layers = visual_image_full(beat, slots, values, assets, dur, idx)
        elif visual == "split":
            layers = visual_split(beat, slots, values, assets, dur)
        elif visual == "text_card":
            layers = visual_text_card(beat, slots, values, accent, dur)
        elif visual == "price":
            layers = visual_price(beat, slots, values, accent, dur)
        elif visual == "cta":
            layers = visual_cta(beat, slots, values, accent, dur)
        elif visual == "price_cta":
            layers = visual_price_cta(beat, slots, values, accent, dur)
        elif visual == "rating":
            layers = visual_rating(beat, slots, values, accent, dur)
        elif visual == "ficha":
            layers = visual_ficha(beat, slots, values, accent, dur)
        elif visual == "score":
            layers = visual_score(beat, slots, values, accent, dur)
        elif visual == "score_total":
            layers = visual_score_total(beat, slots, values, accent, dur)
        else:
            raise SystemExit(f"unknown visual `{visual}` in beat {beat.get('id')}")
        comp_id = f"beat-{idx}-{beat.get('id', visual)}"
        comps[comp_id] = {"size": f"{bs.W}x{bs.H}", "dur": bs.time_s(dur), "layers": layers}
        layer: dict = {
            "id": comp_id,
            "comp": comp_id,
            "at": f"{bs.fmt_num(bs.W / 2)} {bs.fmt_num(bs.H / 2)}",
            "span": f"{bs.time_s(start)}-{bs.time_s(start + dur)}",
        }
        if start > 0:
            layer["offset"] = bs.time_s(start)
        root_layers.append(layer)

    mix = work / "mix.wav"
    if mix.exists():
        shutil.copyfile(mix, assets_dir / "mix.wav")
        root_layers.append({"id": "voice", "audio": "assets/mix.wav"})

    scene = {
        "nakkash": 1,
        "size": f"{bs.W}x{bs.H}",
        "fps": fps,
        "dur": bs.time_s(total),
        "bg": card_bg,
        "comps": comps,
        "layers": root_layers,
    }
    out_path.write_text(json.dumps(bs.strip_private(scene), ensure_ascii=False, indent=1), encoding="utf-8")
    print(
        json.dumps(
            {
                "ok": True,
                "scene": str(out_path),
                "template": template.get("name"),
                "size": f"{bs.W}x{bs.H}",
                "platform": platform,
                "beats": len(beats),
                "assets": len(assets),
            }
        )
    )


if __name__ == "__main__":
    main()
