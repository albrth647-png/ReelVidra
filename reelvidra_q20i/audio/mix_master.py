#!/usr/bin/env python3
"""
explainer-video · core/audio/mix_master.py
Broadcast Audio Mixer & -14 LUFS Loudness Master:
1. Synthesizes frame-accurate Foley SFX from timeline events (`[{t, sfx, gain, pan}]`).
2. Generates procedural ambient BGM underscore.
3. Sidechain-ducks BGM smoothly (-9 dB) whenever narrator voice is active.
4. Normalizes final master to YouTube broadcast standard (-14 LUFS, -1.5 dBTP) via FFmpeg `loudnorm`.
"""

import argparse
import json
import os
import re
import subprocess
import tempfile
import wave
import numpy as np
from scipy import signal
from synth_audio import SR, synth_bgm, synth_sfx, write_wav_stereo

TARGET_LUFS = -14.0
LUFS_TOLERANCE = 1.5
TRUE_PEAK_MAX_DB = -0.8


def measure_loudness(path: str) -> dict:
    """Measure integrated loudness and true peak with FFmpeg EBU R128."""
    res = subprocess.run([
        "ffmpeg", "-hide_banner", "-nostats", "-i", path,
        "-map", "0:a:0", "-af", "ebur128=peak=true", "-f", "null", "-",
    ], check=True, capture_output=True, text=True)
    text = res.stderr
    i_vals = re.findall(r"I:\s+(-?[\d.]+)\s+LUFS", text)
    p_vals = re.findall(r"Peak:\s+(-?[\d.]+)\s+dBFS", text)
    if not i_vals:
        raise RuntimeError("Could not measure integrated loudness with FFmpeg ebur128")
    return {
        "lufs": float(i_vals[-1]),
        "truePeakDb": float(p_vals[-1]) if p_vals else None,
    }


def read_wav_stereo(path: str) -> np.ndarray:
    with tempfile.NamedTemporaryFile(suffix=".wav", delete=False) as tf:
        norm_wav = tf.name
    try:
        subprocess.run([
            "ffmpeg", "-y", "-i", path, "-ar", str(SR), "-ac", "2", "-c:a", "pcm_s16le", norm_wav
        ], check=True, stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
        with wave.open(norm_wav, "rb") as wf:
            raw = wf.readframes(wf.getnframes())
            arr = np.frombuffer(raw, dtype=np.int16).astype(np.float64) / 32768.0
            return arr.reshape(-1, 2)
    finally:
        if os.path.exists(norm_wav):
            os.unlink(norm_wav)


def compute_ducking_envelope(voice: np.ndarray, total_n: int, duck_db: float = -9.0) -> np.ndarray:
    env = np.ones(total_n, dtype=np.float64)
    if voice is None or len(voice) == 0:
        return env
    vlen = min(len(voice), total_n)
    mono_abs = np.max(np.abs(voice[:vlen]), axis=1)
    # Smooth RMS-like detector (120ms window)
    win = max(1, int(0.12 * SR))
    kernel = np.ones(win) / win
    level = np.convolve(mono_abs, kernel, mode="same")
    active = (level > 0.015).astype(np.float64)
    # Smooth attack/release envelope (220ms)
    rel_win = max(1, int(0.22 * SR))
    smooth = np.convolve(active, np.ones(rel_win) / rel_win, mode="same")
    duck_gain = 10.0 ** (duck_db / 20.0)
    env[:vlen] = 1.0 - np.clip(smooth * 1.25, 0.0, 1.0) * (1.0 - duck_gain)
    return env


def build_master_mix(
    duration: float,
    out_wav: str,
    bgm_style: str = "editorial_pulse",
    bgm_gain: float = 0.28,
    events: list = None,
    voice_path: str = None,
    voice_offset: float = 0.0,
) -> dict:
    voice_arr = None
    if voice_path and os.path.exists(voice_path):
        voice_arr = read_wav_stereo(voice_path)
        voice_end = voice_offset + (len(voice_arr) / SR) + 0.6
        duration = max(duration, voice_end)

    total_n = max(int(duration * SR), 1)
    master = np.zeros((total_n, 2), dtype=np.float64)

    # 1. Procedural BGM + sidechain ducking
    if bgm_style and bgm_style != "none":
        bgm = synth_bgm(bgm_style, duration) * bgm_gain
        if voice_arr is not None:
            shifted_voice = np.zeros((total_n, 2), dtype=np.float64)
            v_start = int(voice_offset * SR)
            v_copy = min(len(voice_arr), total_n - v_start)
            if v_copy > 0:
                shifted_voice[v_start : v_start + v_copy] = voice_arr[:v_copy]
            duck = compute_ducking_envelope(shifted_voice, total_n, duck_db=-9.0)
            bgm *= duck[:, None]
            master += shifted_voice * 0.95
        master += bgm[:total_n]
    elif voice_arr is not None:
        v_start = int(voice_offset * SR)
        v_copy = min(len(voice_arr), total_n - v_start)
        if v_copy > 0:
            master[v_start : v_start + v_copy] += voice_arr[:v_copy] * 0.95

    # 2. Frame-accurate Foley SFX placement
    placed_sfx = 0
    for idx, ev in enumerate(events or []):
        t = float(ev.get("t", 0.0))
        sfx_name = ev.get("sfx") or ev.get("type")
        if not sfx_name:
            continue
        gain = float(ev.get("gain", 0.72))
        pan = float(ev.get("pan", 0.0))
        clip = synth_sfx(sfx_name, seed=100 + idx * 17, pan=pan) * gain
        st = max(0, int(t * SR))
        copy_n = min(len(clip), total_n - st)
        if copy_n > 0:
            master[st : st + copy_n] += clip[:copy_n]
            placed_sfx += 1

    # Peak safety before FFmpeg EBU R128 / YouTube -14 LUFS loudnorm
    peak = float(np.max(np.abs(master)))
    if peak > 0.96:
        master *= 0.92 / peak

    with tempfile.NamedTemporaryFile(suffix=".wav", delete=False) as tf:
        pre_wav = tf.name
    try:
        write_wav_stereo(pre_wav, master)
        os.makedirs(os.path.dirname(os.path.abspath(out_wav)), exist_ok=True)
        # Two-pass loudnorm for accurate -14 LUFS normalization
        # Pass 1: measure
        measure_proc = subprocess.run([
            "ffmpeg",
            "-hide_banner",
            "-nostats",
            "-i",
            pre_wav,
            "-af",
            "loudnorm=I=-14:TP=-2.0:LRA=11:print_format=json",
            "-f",
            "null",
            "-",
        ], capture_output=True, text=True)
        measure_text = measure_proc.stderr
        # Extract measured values from JSON output
        import re as _re
        json_match = _re.search(r'\{[^}]*"input_i"[^}]*\}', measure_text, _re.DOTALL)
        measured = {}
        if json_match:
            try:
                measured = json.loads(json_match.group(0))
            except Exception:
                measured = {}
        # Pass 2: apply with measured values + offset to reach target, TP=-2.0 for headroom
        # Add alimiter to prevent hot peaks from exceeding -1 dBTP
        if measured.get("input_i"):
            af = (
                f"loudnorm=I=-14:TP=-2.0:LRA=11:"
                f"measured_I={measured['input_i']}:"
                f"measured_TP={measured['input_tp']}:"
                f"measured_LRA={measured['input_lra']}:"
                f"measured_thresh={measured['input_thresh']}:"
                f"offset={measured.get('target_offset', 0)}:"
                f"linear=true,"
                f"alimiter=limit=0.891:attack=5:release=50"
            )
        else:
            af = "loudnorm=I=-14:TP=-2.0:LRA=11,alimiter=limit=0.891:attack=5:release=50"
        subprocess.run([
            "ffmpeg",
            "-y",
            "-i",
            pre_wav,
            "-af",
            af,
            "-ar",
            str(SR),
            "-ac",
            "2",
            out_wav,
        ], check=True, stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
    finally:
        if os.path.exists(pre_wav):
            os.unlink(pre_wav)

    loudness = measure_loudness(out_wav)
    if abs(loudness["lufs"] - TARGET_LUFS) > LUFS_TOLERANCE:
        raise RuntimeError(
            f"Master loudness {loudness['lufs']:.2f} LUFS is outside {TARGET_LUFS} ± {LUFS_TOLERANCE} LUFS"
        )
    if loudness["truePeakDb"] is not None and loudness["truePeakDb"] > TRUE_PEAK_MAX_DB:
        raise RuntimeError(
            f"Master true peak {loudness['truePeakDb']:.2f} dBFS exceeds {TRUE_PEAK_MAX_DB} dBFS"
        )

    return {
        "ok": True,
        "duration": round(duration, 3),
        "bgm": bgm_style,
        "sfxCount": placed_sfx,
        "hasVoice": voice_arr is not None,
        "lufs": round(loudness["lufs"], 2),
        "truePeakDb": round(loudness["truePeakDb"], 2) if loudness["truePeakDb"] is not None else None,
        "out": out_wav,
    }


def main():
    p = argparse.ArgumentParser(description="Mix voiceover, procedural BGM, and Foley SFX to -14 LUFS WAV")
    p.add_argument("--duration", type=float, default=12.0, help="Target duration in seconds")
    p.add_argument("--bgm", default="editorial_pulse", help="BGM style or 'none'")
    p.add_argument("--bgm-gain", type=float, default=0.28)
    p.add_argument("--events-json", default=None, help="JSON file or inline JSON array of [{t, sfx, gain, pan}]")
    p.add_argument("--voice", default=None, help="Optional voiceover WAV/MP3 path")
    p.add_argument("--out", required=True, help="Output -14 LUFS stereo WAV path")
    args = p.parse_args()

    events = []
    if args.events_json:
        if os.path.exists(args.events_json):
            with open(args.events_json, "r", encoding="utf-8") as f:
                data = json.load(f)
                events = data.get("events", data) if isinstance(data, dict) else data
        else:
            events = json.loads(args.events_json)

    res = build_master_mix(
        duration=args.duration,
        out_wav=args.out,
        bgm_style=args.bgm,
        bgm_gain=args.bgm_gain,
        events=events,
        voice_path=args.voice,
    )
    print(json.dumps(res))


if __name__ == "__main__":
    main()
