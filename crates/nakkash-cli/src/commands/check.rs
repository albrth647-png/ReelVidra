//! `nakkash check`: print a scene's check report.

use std::path::Path;
use std::process::ExitCode;

use nakkash_engine::{Report, Result, Session};
use serde_json::json;

use super::print_new;

/// Checks the scene file, with the pixel gates after the scene's rules;
/// exits 1 when the report has an error line. A template's own values
/// that break its slots' contracts are printed first, as warnings. With a `baseline`, an earlier
/// version of the scene, only what the baseline does not already have is
/// printed and counted.
pub fn run(path: &Path, baseline: Option<&Path>, strict: bool, json: bool) -> Result<ExitCode> {
    let session = Session::open(path)?;
    for problem in nakkash_engine::instance::own_problems(&session) {
        println!("{problem}");
    }
    let report = full_session(&session)?;
    let base = baseline.map(full).transpose()?.unwrap_or_default();
    let has_warnings = report
        .violations
        .iter()
        .any(|v| v.severity == nakkash_engine::Severity::Warning);
    if json {
        let violations: Vec<_> = report
            .violations
            .iter()
            .map(|v| {
                json!({
                    "severity": v.severity.to_string(),
                    "code": v.code.to_string(),
                    "address": v.address.to_string(),
                    "first_frame": v.first_frame,
                    "last_frame": v.last_frame,
                    "measure": v.measure.to_string(),
                    "fix": v.fix,
                    "with": v.with.as_ref().map(ToString::to_string),
                    "copies": v.copies.iter().map(ToString::to_string).collect::<Vec<_>>()
                })
            })
            .collect();
        println!(
            "{}",
            serde_json::to_string_pretty(&json!({
                "passed": report.passed,
                "violations": violations
            }))
            .unwrap_or_default()
        );
        if report.has_errors() {
            return Ok(ExitCode::from(1));
        }
        if strict && has_warnings {
            return Ok(ExitCode::from(1));
        }
        return Ok(ExitCode::SUCCESS);
    }
    let code = print_new(report, &base);
    if strict && has_warnings && code == ExitCode::SUCCESS {
        return Ok(ExitCode::from(1));
    }
    Ok(code)
}

/// The scene's rules, its pixel gates, then its audio report ([D231]).
fn full_session(session: &Session) -> Result<Report> {
    let mut report = session.full_check()?;
    report.join(session.audio_check()?);
    Ok(report)
}

/// The scene's rules, then its pixel gates.
fn full(path: &Path) -> Result<Report> {
    full_session(&Session::open(path)?)
}
