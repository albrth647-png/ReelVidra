//! `nakkash sheet`: render a handful of evenly spaced frames of a scene into a
//! directory, for a quick visual review ([D236]).

use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, ExitCode};

use nakkash_engine::{Diagnostic, Kind, Result};

pub struct Args {
    pub scene: PathBuf,
    pub frames: u32,
    pub out: PathBuf,
}

pub fn run(args: &Args) -> Result<ExitCode> {
    if args.frames == 0 {
        return Err(Diagnostic::new(Kind::Invalid, "--frames must be > 0"));
    }
    let text =
        fs::read_to_string(&args.scene).map_err(|e| Diagnostic::io("read", &args.scene, &e))?;
    let v: serde_json::Value = serde_json::from_str(&text)
        .map_err(|e| Diagnostic::new(Kind::Invalid, format!("bad JSON: {e}")))?;
    let fps = v.get("fps").and_then(|x| x.as_f64()).unwrap_or(30.0);
    let dur_str = v.get("dur").and_then(|x| x.as_str()).unwrap_or("0");
    let dur = parse_dur(dur_str, fps);
    if dur <= 0.0 {
        return Err(Diagnostic::new(Kind::Invalid, "scene has no duration"));
    }
    let total = (dur * fps).round() as u32;
    if total == 0 {
        return Err(Diagnostic::new(Kind::Invalid, "scene has no frames"));
    }

    fs::create_dir_all(&args.out).map_err(|e| Diagnostic::io("create", &args.out, &e))?;

    let bin = std::env::current_exe().map_err(|e| Diagnostic::new(Kind::Io, format!("{e}")))?;
    let count = args.frames.min(total);
    for i in 0..count {
        let frame = if count == 1 {
            0
        } else {
            (i as u64 * (total as u64 - 1) / (count as u64 - 1)) as u32
        };
        let status = Command::new(&bin)
            .arg("render")
            .arg(&args.scene)
            .arg("--frames")
            .arg(frame.to_string())
            .arg("--out")
            .arg(&args.out)
            .status();
        match status {
            Ok(s) if s.success() => {}
            Ok(s) => {
                return Err(Diagnostic::new(
                    Kind::Invalid,
                    format!("render exited with {s}"),
                ));
            }
            Err(e) => {
                return Err(Diagnostic::new(
                    Kind::Io,
                    format!("could not run render: {e}"),
                ));
            }
        }
    }
    println!("sheet: {} frames in {}", count, args.out.display());
    Ok(ExitCode::SUCCESS)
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
