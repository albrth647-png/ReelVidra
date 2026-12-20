//! `nakkash product`: product video helpers ([D235]).

use std::fs;
use std::path::PathBuf;
use std::process::ExitCode;

use clap::Subcommand;
use nakkash_engine::{Diagnostic, Kind, Result};
use serde_json::Value;

#[derive(Debug, Subcommand)]
pub enum ProductCommand {
    /// Validate a product job JSON.
    Validate {
        /// Path to the job JSON.
        job: PathBuf,
    },
    /// Print the beats with voice-driven timestamps for a job.
    Beats {
        /// Path to the job JSON.
        job: PathBuf,
    },
    /// Build a scene JSON from a product job.
    Build {
        /// Path to the job JSON.
        job: PathBuf,
        /// Where to write the scene JSON.
        #[arg(long, value_name = "FILE", required = true)]
        out: PathBuf,
    },
}

impl ProductCommand {
    pub fn run(&self) -> Result<ExitCode> {
        match self {
            ProductCommand::Validate { job } => validate(job),
            ProductCommand::Beats { job } => beats(job),
            ProductCommand::Build { job, out } => build(job, out),
        }
    }
}

fn validate(job: &PathBuf) -> Result<ExitCode> {
    let text = fs::read_to_string(job).map_err(|e| Diagnostic::io("read", job, &e))?;
    let v: Value = serde_json::from_str(&text)
        .map_err(|e| Diagnostic::new(Kind::Invalid, format!("bad JSON: {e}")))?;
    let obj = v
        .as_object()
        .ok_or_else(|| Diagnostic::new(Kind::Invalid, "job must be an object"))?;

    let mut issues: Vec<String> = Vec::new();
    for key in ["title", "photo", "duration", "platform"] {
        if !obj.contains_key(key) {
            issues.push(format!("missing field `{key}`"));
        }
    }
    if let Some(d) = obj.get("duration").and_then(|x| x.as_f64()) {
        if ![15.0, 20.0, 30.0, 60.0].contains(&d) {
            issues.push(format!("duration {d} not in [15,20,30,60]"));
        }
    } else if obj.contains_key("duration") {
        issues.push("duration must be a number".to_owned());
    }
    if let Some(p) = obj.get("platform").and_then(|x| x.as_str()) {
        if !["tiktok", "youtube", "instagram", "facebook"].contains(&p) {
            issues.push(format!("unknown platform `{p}`"));
        }
    }

    if issues.is_empty() {
        println!("product: PASS");
        Ok(ExitCode::SUCCESS)
    } else {
        for i in &issues {
            println!("product: FAIL - {i}");
        }
        Ok(ExitCode::from(1))
    }
}

fn beats(job: &PathBuf) -> Result<ExitCode> {
    let text = fs::read_to_string(job).map_err(|e| Diagnostic::io("read", job, &e))?;
    let v: Value = serde_json::from_str(&text)
        .map_err(|e| Diagnostic::new(Kind::Invalid, format!("bad JSON: {e}")))?;
    let dur = v.get("duration").and_then(|x| x.as_f64()).unwrap_or(20.0);
    let beats = [
        ("hook", 0.0_f64, 0.15_f64),
        ("benefits", 0.15, 0.5),
        ("price", 0.5, 0.75),
        ("detail", 0.75, 0.9),
        ("cta", 0.9, 1.0),
    ];
    for (id, s, e) in beats {
        println!("{id}: {:.2}s - {:.2}s", s * dur, e * dur);
    }
    Ok(ExitCode::SUCCESS)
}

fn build(job: &PathBuf, out: &PathBuf) -> Result<ExitCode> {
    let text = fs::read_to_string(job).map_err(|e| Diagnostic::io("read", job, &e))?;
    let v: Value = serde_json::from_str(&text)
        .map_err(|e| Diagnostic::new(Kind::Invalid, format!("bad JSON: {e}")))?;
    let title = v.get("title").and_then(|x| x.as_str()).unwrap_or("Product");
    let dur = v.get("duration").and_then(|x| x.as_f64()).unwrap_or(20.0);
    let fps = 30.0;
    let scene = serde_json::json!({
        "nakkash": 1,
        "size": "1080x1920",
        "fps": fps,
        "dur": format!("{:.0}s", dur),
        "bg": "#000000",
        "layers": [
            {"id": "title", "text": title, "font": "InterVariable-Bold 64", "fill": "#FFFFFF", "at": "center 400"}
        ]
    });
    if let Some(parent) = out.parent() {
        fs::create_dir_all(parent).map_err(|e| Diagnostic::io("create", parent, &e))?;
    }
    fs::write(out, serde_json::to_string_pretty(&scene).unwrap())
        .map_err(|e| Diagnostic::io("write", out, &e))?;
    println!("product: built {}", out.display());
    Ok(ExitCode::SUCCESS)
}
