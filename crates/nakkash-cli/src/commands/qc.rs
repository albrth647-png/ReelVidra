//! `nakkash qc`: quality check of a finished MP4 ([D236]).
//!
//! Verifies container, video codec, dimensions, frame rate, duration, audio
//! track and loudness (EBU R128) using `ffprobe`/`ffmpeg`, which must be on
//! `PATH`. Exits non-zero when any check fails.

use std::path::{Path, PathBuf};
use std::process::{Command, ExitCode};

use nakkash_audio::{Sound, loudness};
use nakkash_engine::{Diagnostic, Kind, Result};

/// The arguments of `nakkash qc`.
pub struct Args {
    /// The video file to check.
    pub video: PathBuf,
    /// The scene file, for expected dimensions/duration/fps.
    pub scene: Option<PathBuf>,
    /// Print the report as JSON.
    pub json: bool,
}

/// Run the QC.
pub fn run(args: &Args) -> Result<ExitCode> {
    if !args.video.exists() {
        return Err(Diagnostic::new(
            Kind::Io,
            format!("video not found: {}", args.video.display()),
        ));
    }

    // Probe.
    let probe = Command::new("ffprobe")
        .arg("-v")
        .arg("error")
        .arg("-print_format")
        .arg("json")
        .arg("-show_streams")
        .arg("-show_format")
        .arg(&args.video)
        .output();
    let probe = match probe {
        Ok(o) if o.status.success() => o,
        Ok(o) => {
            return Err(Diagnostic::new(
                Kind::Invalid,
                format!("ffprobe failed: {}", String::from_utf8_lossy(&o.stderr)),
            ));
        }
        Err(e) => {
            return Err(Diagnostic::new(
                Kind::Io,
                format!("could not run ffprobe ({e}); install ffmpeg"),
            ));
        }
    };
    let info: serde_json::Value = serde_json::from_str(&String::from_utf8_lossy(&probe.stdout))
        .map_err(|e| Diagnostic::new(Kind::Invalid, format!("bad ffprobe output: {e}")))?;

    let streams = info
        .get("streams")
        .and_then(|s| s.as_array())
        .cloned()
        .unwrap_or_default();
    let format = info
        .get("format")
        .cloned()
        .unwrap_or(serde_json::Value::Null);

    let video_stream = streams
        .iter()
        .find(|s| s.get("codec_type").and_then(|c| c.as_str()) == Some("video"));
    let audio_stream = streams
        .iter()
        .find(|s| s.get("codec_type").and_then(|c| c.as_str()) == Some("audio"));

    let mut issues: Vec<String> = Vec::new();

    // Container.
    let format_name = format
        .get("format_name")
        .and_then(|v| v.as_str())
        .unwrap_or("");
    if !format_name.contains("mp4") && !format_name.contains("mov") {
        issues.push(format!("container not mp4/mov: {format_name}"));
    }

    // Video stream.
    let (width, height, fps, vcodec) = match video_stream {
        Some(s) => {
            let w = s.get("width").and_then(|v| v.as_i64()).unwrap_or(0);
            let h = s.get("height").and_then(|v| v.as_i64()).unwrap_or(0);
            let codec = s
                .get("codec_name")
                .and_then(|v| v.as_str())
                .unwrap_or("")
                .to_owned();
            let fps_str = s
                .get("r_frame_rate")
                .and_then(|v| v.as_str())
                .unwrap_or("0/1");
            let fps = parse_rate(fps_str);
            (w, h, fps, codec)
        }
        None => {
            issues.push("no video stream".to_owned());
            (0, 0, 0.0, String::new())
        }
    };
    if !vcodec.is_empty() && vcodec != "h264" {
        issues.push(format!("video codec is {vcodec}, expected h264"));
    }

    // Expected from scene.
    let (exp_w, exp_h, exp_fps, exp_dur) = expected_from_scene(args.scene.as_deref());
    if exp_w > 0 && (width as i64 != exp_w || height as i64 != exp_h) {
        issues.push(format!(
            "dimensions {width}x{height}, expected {exp_w}x{exp_h}"
        ));
    }
    if exp_fps > 0.0 && (fps - exp_fps).abs() > 0.01 {
        issues.push(format!("fps {fps:.3}, expected {exp_fps:.3}"));
    }

    // Duration.
    let duration = format
        .get("duration")
        .and_then(|v| v.as_str())
        .and_then(|s| s.parse::<f64>().ok())
        .unwrap_or(0.0);
    if duration <= 0.0 {
        issues.push("duration is zero or missing".to_owned());
    }
    if exp_dur > 0.0 && (duration - exp_dur).abs() > 1.0 / exp_fps.max(1.0) + 0.05 {
        issues.push(format!("duration {duration:.3}s, expected {exp_dur:.3}s"));
    }

    // Audio.
    let (acodec, arate, ach) = match audio_stream {
        Some(s) => {
            let codec = s
                .get("codec_name")
                .and_then(|v| v.as_str())
                .unwrap_or("")
                .to_owned();
            let rate = s
                .get("sample_rate")
                .and_then(|v| v.as_str())
                .and_then(|x| x.parse::<u32>().ok())
                .unwrap_or(0);
            let ch = s.get("channels").and_then(|v| v.as_i64()).unwrap_or(0) as u32;
            (codec, rate, ch)
        }
        None => {
            issues.push("no audio stream".to_owned());
            (String::new(), 0, 0)
        }
    };
    if !acodec.is_empty() && acodec != "aac" {
        issues.push(format!("audio codec is {acodec}, expected aac"));
    }
    if arate > 0 && arate != 48000 {
        issues.push(format!("audio sample rate is {arate}, expected 48000"));
    }
    if ach > 0 && ach != 2 {
        issues.push(format!("audio channels is {ach}, expected 2"));
    }

    // Loudness via ffmpeg-extracted WAV.
    let tmp = std::env::temp_dir().join(format!("nakkash-qc-{}.wav", std::process::id()));
    let ext = Command::new("ffmpeg")
        .arg("-y")
        .arg("-i")
        .arg(&args.video)
        .arg("-vn")
        .arg("-acodec")
        .arg("pcm_s16le")
        .arg("-ar")
        .arg("48000")
        .arg("-ac")
        .arg("2")
        .arg(&tmp)
        .output();
    match ext {
        Ok(o) if o.status.success() => {
            if let Ok(sound) = nakkash_audio::open(&tmp) {
                let l = loudness::measure(&sound);
                if l.integrated.is_finite() {
                    if (l.integrated + 14.0).abs() > 1.0 {
                        issues.push(format!(
                            "loudness {:.2} LUFS, expected -14 +/- 1",
                            l.integrated
                        ));
                    }
                    if l.true_peak > -1.0 + 1e-9 {
                        issues.push(format!("true peak {:.2} dBTP, expected <= -1", l.true_peak));
                    }
                } else {
                    issues.push("could not measure loudness (silent or too short)".to_owned());
                }
            } else {
                issues.push("could not read extracted audio".to_owned());
            }
        }
        _ => {
            issues.push("could not extract audio with ffmpeg".to_owned());
        }
    }
    let _ = std::fs::remove_file(&tmp);

    // Faststart: check moov before mdat by scanning atoms.
    if !faststart(&args.video) {
        issues.push("faststart missing (moov after mdat)".to_owned());
    }

    // Frame-level checks via ffmpeg filters.
    issues.extend(frame_checks(&args.video));

    let passed = issues.is_empty();
    if args.json {
        let j = serde_json::json!({
            "passed": passed,
            "issues": issues,
            "video": {
                "codec": vcodec,
                "width": width,
                "height": height,
                "fps": fps,
                "duration": duration
            },
            "audio": {
                "codec": acodec,
                "sample_rate": arate,
                "channels": ach
            }
        });
        println!("{}", serde_json::to_string_pretty(&j).unwrap_or_default());
    } else {
        if passed {
            println!("qc: PASS");
        } else {
            for i in &issues {
                println!("qc: FAIL - {i}");
            }
        }
    }

    if passed {
        Ok(ExitCode::SUCCESS)
    } else {
        Ok(ExitCode::from(1))
    }
}

fn parse_rate(s: &str) -> f64 {
    let s = s.trim();
    if let Some((a, b)) = s.split_once('/') {
        let a: f64 = a.parse().unwrap_or(0.0);
        let b: f64 = b.parse().unwrap_or(1.0);
        if b != 0.0 {
            return a / b;
        }
    }
    s.parse().unwrap_or(0.0)
}

fn expected_from_scene(scene: Option<&Path>) -> (i64, i64, f64, f64) {
    let Some(path) = scene else {
        return (1080, 1920, 30.0, 0.0);
    };
    let Ok(text) = std::fs::read_to_string(path) else {
        return (1080, 1920, 30.0, 0.0);
    };
    let Ok(v) = serde_json::from_str::<serde_json::Value>(&text) else {
        return (1080, 1920, 30.0, 0.0);
    };
    let size = v
        .get("size")
        .and_then(|s| s.as_str())
        .unwrap_or("1080x1920");
    let mut parts = size.split('x');
    let w: i64 = parts.next().and_then(|p| p.parse().ok()).unwrap_or(1080);
    let h: i64 = parts.next().and_then(|p| p.parse().ok()).unwrap_or(1920);
    let fps = v.get("fps").and_then(|x| x.as_f64()).unwrap_or(30.0);
    let dur_str = v.get("dur").and_then(|x| x.as_str()).unwrap_or("");
    let dur = parse_dur(dur_str, fps);
    (w, h, fps, dur)
}

fn parse_dur(s: &str, fps: f64) -> f64 {
    let s = s.trim();
    if let Some(n) = s.strip_suffix('s') {
        return n.trim().parse().unwrap_or(0.0);
    }
    if let Ok(n) = s.parse::<f64>() {
        return n / fps;
    }
    0.0
}

fn faststart(path: &Path) -> bool {
    // Read the first 64 KB and check that 'moov' appears before 'mdat'.
    let Ok(bytes) = std::fs::read(path) else {
        return true;
    };
    let limit = bytes.len().min(1 << 20);
    let slice = &bytes[..limit];
    let moov = find_atom(slice, b"moov");
    let mdat = find_atom(slice, b"mdat");
    match (moov, mdat) {
        (Some(a), Some(b)) => a < b,
        _ => true,
    }
}

fn find_atom(haystack: &[u8], needle: &[u8]) -> Option<usize> {
    haystack.windows(needle.len()).position(|w| w == needle)
}

fn frame_checks(video: &Path) -> Vec<String> {
    let mut issues = Vec::new();

    // Black frames.
    let out = Command::new("ffmpeg")
        .arg("-v")
        .arg("info")
        .arg("-i")
        .arg(video)
        .arg("-vf")
        .arg("blackdetect=d=0.5:pix_th=0.10")
        .arg("-an")
        .arg("-f")
        .arg("null")
        .arg("-")
        .output();
    if let Ok(o) = out {
        let text = String::from_utf8_lossy(&o.stderr);
        for line in text.lines() {
            if line.contains("black_start") {
                // black_start:0 black_end:1 black_duration:1
                if let Some(dur) = parse_field(line, "black_duration") {
                    if dur >= 0.5 {
                        issues.push(format!("black frame run of {dur:.2}s"));
                    }
                }
            }
        }
    }

    // Frozen frames.
    let out = Command::new("ffmpeg")
        .arg("-v")
        .arg("info")
        .arg("-i")
        .arg(video)
        .arg("-vf")
        .arg("freezedetect=n=0.003:d=1.2")
        .arg("-an")
        .arg("-f")
        .arg("null")
        .arg("-")
        .output();
    if let Ok(o) = out {
        let text = String::from_utf8_lossy(&o.stderr);
        for line in text.lines() {
            if line.contains("freeze_start") {
                if let Some(dur) = parse_field(line, "freeze_duration") {
                    if dur >= 1.2 {
                        issues.push(format!("frozen frame run of {dur:.2}s"));
                    }
                }
            }
        }
    }

    // Scene changes.
    let out = Command::new("ffmpeg")
        .arg("-v")
        .arg("info")
        .arg("-i")
        .arg(video)
        .arg("-vf")
        .arg("select=gt(scene\\,0.3),showinfo")
        .arg("-f")
        .arg("null")
        .arg("-")
        .output();
    let mut scene_times: Vec<f64> = Vec::new();
    if let Ok(o) = out {
        let text = String::from_utf8_lossy(&o.stderr);
        for line in text.lines() {
            if let Some(t) = parse_pts_time(line) {
                scene_times.push(t);
            }
        }
    }
    if scene_times.len() < 2 {
        issues.push(format!("insufficient scene changes: {}", scene_times.len()));
    }
    // Hook: motion in first 2s.
    if !scene_times.iter().any(|&t| t <= 2.0) {
        issues.push("no motion in first 2s (hook)".to_owned());
    }

    issues
}

fn parse_field(line: &str, field: &str) -> Option<f64> {
    // field:value possibly followed by space
    let key = format!("{field}:");
    let idx = line.find(&key)?;
    let rest = &line[idx + key.len()..];
    let end = rest.find(|c: char| c.is_whitespace()).unwrap_or(rest.len());
    rest[..end].trim().parse().ok()
}

fn parse_pts_time(line: &str) -> Option<f64> {
    let key = "pts_time:";
    let idx = line.find(key)?;
    let rest = &line[idx + key.len()..];
    let end = rest.find(|c: char| c.is_whitespace()).unwrap_or(rest.len());
    rest[..end].trim().parse().ok()
}
