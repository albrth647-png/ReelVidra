//! `nakkash voice`: synthesise speech from text (D232's companion).
//!
//! Provider `edge` shells out to the `edge-tts` CLI (the same one the
//! ReelVidra workflow already installs) and writes a WAV plus a captions
//! JSON (cues with per-word times) and an SRT. The result is cached by a
//! hash of (text, voice, rate, pitch, lang, provider) so a repeated job
//! costs nothing. Fail-closed: an empty result or a voice longer than the
//! scene's duration is an error.
//!
//! A local ONNX provider (Supertonic/Piper) is the planned primary; `edge`
//! stays as the fallback until that lands.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, ExitCode};

use nakkash_engine::{Diagnostic, Kind, Result};
use sha2::{Digest, Sha256};

/// The arguments of `nakkash voice`.
pub struct Args {
    /// The text to speak. Use `--script-file` for a file instead.
    pub text: Option<String>,
    /// A file holding the script (UTF-8).
    pub script_file: Option<PathBuf>,
    /// The voice name, e.g. `es-MX-DaliaNeural`.
    pub voice: String,
    /// The language code, e.g. `es` or `es-MX`.
    pub lang: String,
    /// Rate adjustment, e.g. `+8%`.
    pub rate: String,
    /// Pitch adjustment, e.g. `+2Hz`.
    pub pitch: String,
    /// The WAV file to write.
    pub out_wav: PathBuf,
    /// The captions JSON to write (cues with start/end/text).
    pub out_json: Option<PathBuf>,
    /// The SRT file to write.
    pub out_srt: Option<PathBuf>,
    /// Provider: `edge` (default) or `local` (Supertonic 3, needs `--features voice-local`).
    pub provider: String,
    /// Folder holding the Supertonic model (`onnx/` + `voice_styles/`).
    pub model_dir: Option<PathBuf>,
    /// Voice style for the local provider (M1-M5, F1-F5).
    pub voice_style: String,
    /// Folder for the hash cache; reused across runs.
    pub cache_dir: Option<PathBuf>,
    /// Refuse a voice longer than this many seconds (fail-closed).
    pub max_seconds: Option<f64>,
}

/// Synthesise the voice and write the outputs.
pub fn run(args: &Args) -> Result<ExitCode> {
    let text = match (&args.text, &args.script_file) {
        (Some(t), _) => t.clone(),
        (_, Some(p)) => fs::read_to_string(p)
            .map_err(|e| Diagnostic::io("read", p, &e))?,
        _ => {
            return Err(Diagnostic::new(
                Kind::Invalid,
                "give the text with --text or --script-file",
            ))
        }
    };
    let text = text.trim().to_owned();
    if text.is_empty() {
        return Err(Diagnostic::new(Kind::Invalid, "the script is empty"));
    }

    // Cache key: hash of everything that changes the audio.
    let key = cache_key(&text, &args.voice, &args.rate, &args.pitch, &args.lang, &args.provider);
    let cache_dir = args
        .cache_dir
        .clone()
        .unwrap_or_else(|| PathBuf::from(".nakkash-voice-cache"));
    let cached_wav = cache_dir.join(format!("{key}.wav"));
    let cached_json = cache_dir.join(format!("{key}.json"));

    // Ensure output folders exist.
    if let Some(parent) = args.out_wav.parent() {
        fs::create_dir_all(parent).map_err(|e| Diagnostic::io("create", parent, &e))?;
    }

    let (wav_bytes, cues_json) = if cached_wav.exists() && cached_json.exists() {
        let wav = fs::read(&cached_wav).map_err(|e| Diagnostic::io("read", &cached_wav, &e))?;
        let json = fs::read_to_string(&cached_json)
            .map_err(|e| Diagnostic::io("read", &cached_json, &e))?;
        (wav, json)
    } else {
        let (wav, json) = match args.provider.as_str() {
            "edge" => run_edge_tts(args, &text)?,
            "local" => {
                #[cfg(feature = "voice-local")]
                {
                    run_local(args, &text)?
                }
                #[cfg(not(feature = "voice-local"))]
                {
                    return Err(Diagnostic::new(
                        Kind::Invalid,
                        "the local provider is not compiled; rebuild with --features voice-local",
                    ));
                }
            }
            other => {
                return Err(Diagnostic::new(
                    Kind::Invalid,
                    format!("unknown provider `{other}`; use edge or local"),
                ))
            }
        };
        fs::create_dir_all(&cache_dir).map_err(|e| Diagnostic::io("create", &cache_dir, &e))?;
        fs::write(&cached_wav, &wav).map_err(|e| Diagnostic::io("write", &cached_wav, &e))?;
        fs::write(&cached_json, &json).map_err(|e| Diagnostic::io("write", &cached_json, &e))?;
        (wav, json)
    };

    fs::write(&args.out_wav, &wav_bytes).map_err(|e| Diagnostic::io("write", &args.out_wav, &e))?;

    // Fail-closed: refuse an empty or too-long voice.
    if wav_bytes.is_empty() {
        return Err(Diagnostic::new(Kind::Invalid, "edge-tts produced no audio"));
    }
    if let Some(max) = args.max_seconds {
        // Rough check: parse duration from cues JSON.
        if let Ok(v) = serde_json::from_str::<serde_json::Value>(&cues_json) {
            if let Some(last) = v.get("cues").and_then(|c| c.as_array()).and_then(|a| a.last()) {
                if let Some(end) = last.get("end").and_then(|e| e.as_f64()) {
                    if end > max {
                        return Err(Diagnostic::new(
                            Kind::Invalid,
                            format!("voice lasts {end:.2}s, more than the allowed {max:.2}s"),
                        ));
                    }
                }
            }
        }
    }

    if let Some(out) = &args.out_json {
        if let Some(parent) = out.parent() {
            fs::create_dir_all(parent).map_err(|e| Diagnostic::io("create", parent, &e))?;
        }
        fs::write(out, &cues_json).map_err(|e| Diagnostic::io("write", out, &e))?;
    }
    if let Some(out) = &args.out_srt {
        // Convert cues JSON to a minimal SRT.
        let srt = cues_to_srt(&cues_json);
        if let Some(parent) = out.parent() {
            fs::create_dir_all(parent).map_err(|e| Diagnostic::io("create", parent, &e))?;
        }
        fs::write(out, srt).map_err(|e| Diagnostic::io("write", out, &e))?;
    }

    println!("voice written to {}", args.out_wav.display());
    Ok(ExitCode::SUCCESS)
}

fn cache_key(text: &str, voice: &str, rate: &str, pitch: &str, lang: &str, provider: &str) -> String {
    let mut h = Sha256::new();
    h.update(text.as_bytes());
    h.update(voice.as_bytes());
    h.update(rate.as_bytes());
    h.update(pitch.as_bytes());
    h.update(lang.as_bytes());
    h.update(provider.as_bytes());
    format!("{:x}", h.finalize())[..16].to_owned()
}

fn run_edge_tts(args: &Args, text: &str) -> Result<(Vec<u8>, String)> {
    // Write the script to a temp file.
    let tmp = std::env::temp_dir().join(format!("nakkash-voice-{}.txt", std::process::id()));
    fs::write(&tmp, text).map_err(|e| Diagnostic::io("write", &tmp, &e))?;

    let srt_tmp = std::env::temp_dir().join(format!("nakkash-voice-{}.srt", std::process::id()));
    let wav_tmp = std::env::temp_dir().join(format!("nakkash-voice-{}.wav", std::process::id()));
    let meta_tmp = std::env::temp_dir().join(format!("nakkash-voice-{}.jsonl", std::process::id()));

    let status = Command::new("edge-tts")
        .arg("--text-file")
        .arg(&tmp)
        .arg("--voice")
        .arg(&args.voice)
        .arg("--rate")
        .arg(&args.rate)
        .arg("--pitch")
        .arg(&args.pitch)
        .arg("--boundary")
        .arg("WordBoundary")
        .arg("--write-media")
        .arg(&wav_tmp)
        .arg("--write-subtitles")
        .arg(&srt_tmp)
        .arg("--write-metadata")
        .arg(&meta_tmp)
        .status();

    let _ = fs::remove_file(&tmp);

    match status {
        Ok(s) if s.success() => {}
        Ok(s) => {
            return Err(Diagnostic::new(
                Kind::Invalid,
                format!("edge-tts exited with {s}"),
            ))
        }
        Err(e) => {
            return Err(Diagnostic::new(
                Kind::Io,
                format!("could not run edge-tts ({e}); install it with `pip install edge-tts`"),
            ))
        }
    }

    let wav = fs::read(&wav_tmp).map_err(|e| Diagnostic::io("read", &wav_tmp, &e))?;
    let srt = fs::read_to_string(&srt_tmp).unwrap_or_default();
    let meta = fs::read_to_string(&meta_tmp).unwrap_or_default();
    let _ = fs::remove_file(&wav_tmp);
    let _ = fs::remove_file(&srt_tmp);
    let _ = fs::remove_file(&meta_tmp);

    // Prefer word-level timings from metadata; fall back to SRT cues.
    let cues = if !meta.trim().is_empty() {
        metadata_to_cues(&meta)
    } else {
        srt_to_cues(&srt)
    };
    let json = serde_json::to_string_pretty(&serde_json::json!({ "cues": cues }))
        .map_err(|e| Diagnostic::new(Kind::Invalid, format!("cannot write JSON: {e}")))?;
    let _ = fs::remove_file(&json_tmp);

    Ok((wav, json))
}

fn srt_time_to_seconds(t: &str) -> f64 {
    // 00:00:01,234
    let t = t.trim().replace(',', ".");
    let parts: Vec<&str> = t.split(':').collect();
    if parts.len() != 3 {
        return 0.0;
    }
    let h: f64 = parts[0].parse().unwrap_or(0.0);
    let m: f64 = parts[1].parse().unwrap_or(0.0);
    let s: f64 = parts[2].parse().unwrap_or(0.0);
    h * 3600.0 + m * 60.0 + s
}

fn srt_to_cues(srt: &str) -> Vec<serde_json::Value> {
    let mut cues = Vec::new();
    for block in srt.replace("\r\n", "\n").split("\n\n") {
        let lines: Vec<&str> = block.lines().map(str::trim).filter(|l| !l.is_empty()).collect();
        if lines.is_empty() {
            continue;
        }
        let Some(at) = lines.iter().position(|l| l.contains("-->")) else {
            continue;
        };
        let timing = lines[at];
        let Some((from, to)) = timing.split_once("-->") else {
            continue;
        };
        let end_text = to.split_whitespace().next().unwrap_or("");
        let start = srt_time_to_seconds(from.trim());
        let end = srt_time_to_seconds(end_text);
        let text = lines[at + 1..].join(" ");
        if text.trim().is_empty() || end <= start {
            continue;
        }
        cues.push(serde_json::json!({
            "start": (start * 1000.0).round() / 1000.0,
            "end": (end * 1000.0).round() / 1000.0,
            "text": text.trim()
        }));
    }
    cues
}

fn metadata_to_cues(meta: &str) -> Vec<serde_json::Value> {
    let mut cues = Vec::new();
    for line in meta.lines() {
        let line = line.trim();
        if line.is_empty() {
            continue;
        }
        let Ok(v) = serde_json::from_str::<serde_json::Value>(line) else {
            continue;
        };
        let ty = v.get("type").and_then(|x| x.as_str()).unwrap_or("");
        if ty != "WordBoundary" {
            continue;
        }
        let offset = v.get("offset").and_then(|x| x.as_f64()).unwrap_or(0.0);
        let duration = v.get("duration").and_then(|x| x.as_f64()).unwrap_or(0.0);
        let text = v.get("text").and_then(|x| x.as_str()).unwrap_or("").trim();
        if text.is_empty() {
            continue;
        }
        let start = offset / 10_000_000.0;
        let end = (offset + duration) / 10_000_000.0;
        if end <= start {
            continue;
        }
        cues.push(serde_json::json!({
            "start": (start * 1000.0).round() / 1000.0,
            "end": (end * 1000.0).round() / 1000.0,
            "text": text
        }));
    }
    cues
}

fn cues_to_srt(json: &str) -> String {
    let Ok(v) = serde_json::from_str::<serde_json::Value>(json) else {
        return String::new();
    };
    let Some(cues) = v.get("cues").and_then(|c| c.as_array()) else {
        return String::new();
    };
    let mut out = String::new();
    for (i, cue) in cues.iter().enumerate() {
        let start = cue.get("start").and_then(|x| x.as_f64()).unwrap_or(0.0);
        let end = cue.get("end").and_then(|x| x.as_f64()).unwrap_or(0.0);
        let text = cue.get("text").and_then(|x| x.as_str()).unwrap_or("");
        out.push_str(&format!("{}\n", i + 1));
        out.push_str(&format!(
            "{} --> {}\n",
            seconds_to_srt(start),
            seconds_to_srt(end)
        ));
        out.push_str(text);
        out.push_str("\n\n");
    }
    out
}

fn seconds_to_srt(t: f64) -> String {
    let h = (t / 3600.0).floor() as u32;
    let m = ((t % 3600.0) / 60.0).floor() as u32;
    let s = (t % 60.0).floor() as u32;
    let ms = ((t - t.floor()) * 1000.0).round() as u32;
    format!("{:02}:{:02}:{:02},{:03}", h, m, s, ms)
}

#[cfg(feature = "voice-local")]
fn run_local(args: &Args, text: &str) -> Result<(Vec<u8>, String)> {
    use supertonic3_tts::TtsEngine;

    let base = args
        .model_dir
        .clone()
        .unwrap_or_else(|| PathBuf::from("./supertonic3-model"));
    let onnx = base.join("onnx");
    if !onnx.exists() {
        return Err(Diagnostic::new(
            Kind::Invalid,
            format!(
                "model not found at {}; download Supertonic 3 into that folder",
                onnx.display()
            ),
        ));
    }

    let speed = parse_rate_local(&args.rate);
    let lang = if args.lang.is_empty() {
        "es".to_owned()
    } else {
        args.lang.clone()
    };

    let rt = tokio::runtime::Runtime::new()
        .map_err(|e| Diagnostic::new(Kind::Io, format!("tokio runtime: {e}")))?;
    let (samples, sample_rate) = rt.block_on(async {
        let engine = TtsEngine::new(onnx.clone(), base.clone(), false)
            .await
            .map_err(|e| Diagnostic::new(Kind::Invalid, format!("load model: {e}")))?;
        let sr = engine.sample_rate();
        let samples = engine
            .synthesize_with_options(text, Some(&args.voice_style), speed, 1.0, Some(&lang), None)
            .await
            .map_err(|e| Diagnostic::new(Kind::Invalid, format!("synthesize: {e}")))?;
        Ok::<_, Diagnostic>((samples, sr))
    })?;

    if samples.is_empty() {
        return Err(Diagnostic::new(Kind::Invalid, "supertonic produced no audio"));
    }

    let tmp = std::env::temp_dir().join(format!("nakkash-voice-local-{}.wav", std::process::id()));
    rt.block_on(async {
        let engine = TtsEngine::new(onnx, base, false)
            .await
            .map_err(|e| Diagnostic::new(Kind::Invalid, format!("load model: {e}")))?;
        engine
            .save_wav(&tmp, &samples)
            .await
            .map_err(|e| Diagnostic::new(Kind::Io, format!("save wav: {e}")))?;
        Ok::<_, Diagnostic>(())
    })?;

    let wav_bytes = std::fs::read(&tmp).map_err(|e| Diagnostic::io("read", &tmp, &e))?;
    let _ = std::fs::remove_file(&tmp);

    let duration = samples.len() as f64 / sample_rate as f64;
    let cues = vec![serde_json::json!({
        "start": 0.0,
        "end": (duration * 1000.0).round() / 1000.0,
        "text": text.trim()
    })];
    let json = serde_json::to_string_pretty(&serde_json::json!({ "cues": cues }))
        .map_err(|e| Diagnostic::new(Kind::Invalid, format!("json: {e}")))?;

    let _ = sample_rate;
    Ok((wav_bytes, json))
}

#[cfg(feature = "voice-local")]
fn parse_rate_local(rate: &str) -> f32 {
    let r = rate.trim().trim_end_matches('%');
    let n: f32 = r.parse().unwrap_or(0.0);
    1.0 + n / 100.0
}
