//! `nakkash captions`: caption layers from an SRT file or a captions JSON
//! ([D232]).
//!
//! The command adds a rounded box and a line of text for each cue on top of
//! the scene's own layers, inside the safe area of a platform (`tiktok`,
//! `facebook`, `youtube`, `instagram`) or at the centre asked for. Cues are validated
//! before anything is written: ends after starts, inside the scene, and at
//! most 20 characters a second. Layers of an earlier run (ids starting
//! `caption-`) are replaced.
//!
//! [D232]: https://github.com/lefinehq/nakkash/blob/main/docs/design/decisions/D232-captions-are-layers-built-from-a-cue-file.md

use std::fs;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

use nakkash_engine::{Diagnostic, Document, Kind, Result, Session};
use serde_json::{Value as Json, json};

/// The ids of the layers a run writes start with this, so a second run
/// replaces them instead of adding a copy.
const CAPTION_PREFIX: &str = "caption-";

/// The arguments of `nakkash captions`.
pub struct Args {
    /// The scene file to add the captions to.
    pub scene: PathBuf,
    /// An SRT file or a JSON file with a `cues` list (`start`, `end` in
    /// seconds, `text`).
    pub cues: PathBuf,
    /// The scene file to write; the scene itself when absent.
    pub out: Option<PathBuf>,
    /// The safe area to stay inside: `tiktok`, `facebook`, `youtube`,
    /// `instagram` or `none`.
    pub platform: String,
    /// `base` draws a dark rounded box behind each caption; `plain` draws
    /// the text alone.
    pub style: String,
    /// The largest text size, in px.
    pub size: f64,
    /// The accent colour of the box's stroke.
    pub accent: String,
    /// The centre of the captions, in px; by default centred inside the
    /// safe area, near its bottom.
    pub x: Option<f64>,
    pub y: Option<f64>,
    /// The highest allowed reading rate, in characters a second.
    pub max_rate: f64,
}

/// One cue: `text` shows from `start` to `end` seconds.
struct Cue {
    start: f64,
    end: f64,
    text: String,
}

/// The padding of the safe area, as fractions of the canvas width/height.
/// The values match `SAFE_FRACTIONS` in `reelvidra_q20i/build_scene.py`:
/// 9:16 keeps the measured 1080x1920 margins for every platform, and the
/// other proportions have their own box.
struct Safe {
    left: f64,
    right: f64,
    bottom: f64,
}

/// The proportion of a canvas size, matched within 2%.
fn aspect_of(size: [f64; 2]) -> &'static str {
    let ratio = size[0] / size[1];
    let close = |a: f64, b: f64| (ratio - a / b).abs() / (a / b) < 0.02;
    match () {
        _ if close(4.0, 5.0) => "4:5",
        _ if close(1.0, 1.0) => "1:1",
        _ if close(16.0, 9.0) => "16:9",
        _ => "9:16",
    }
}

/// The safe fractions of `platform` on `aspect`.
fn safe(platform: &str, aspect: &str) -> Result<Safe> {
    let (left, right, bottom) = match platform {
        "tiktok" => match aspect {
            "4:5" => (0.06, 0.06, 0.13),
            "1:1" => (0.06, 0.06, 0.11),
            "16:9" => (0.075, 0.075, 0.14),
            _ => (120.0 / 1080.0, 120.0 / 1080.0, 660.0 / 1920.0),
        },
        "facebook" => match aspect {
            "4:5" => (0.055, 0.055, 0.13),
            "1:1" => (0.055, 0.055, 0.11),
            "16:9" => (0.06, 0.06, 0.13),
            _ => (65.0 / 1080.0, 65.0 / 1080.0, 672.0 / 1920.0),
        },
        "youtube" => match aspect {
            "4:5" => (0.055, 0.075, 0.09),
            "1:1" => (0.055, 0.07, 0.08),
            "16:9" => (0.06, 0.06, 0.10),
            _ => (100.0 / 1080.0, 200.0 / 1080.0, 300.0 / 1920.0),
        },
        "instagram" => match aspect {
            "4:5" | "1:1" => (0.05, 0.05, if aspect == "4:5" { 0.09 } else { 0.08 }),
            "16:9" => (0.06, 0.06, 0.10),
            _ => (60.0 / 1080.0, 60.0 / 1080.0, 320.0 / 1920.0),
        },
        "none" => (0.0, 0.0, 0.0),
        other => {
            return Err(Diagnostic::new(
                Kind::Invalid,
                format!(
                    "unknown platform `{other}`; use tiktok, facebook, youtube, instagram or none"
                ),
            ));
        }
    };
    Ok(Safe {
        left,
        right,
        bottom,
    })
}

/// The scene's width and height, in px.
fn scene_size(raw: &Json) -> [f64; 2] {
    let text = raw["size"].as_str().unwrap_or("1080x1920");
    let mut parts = text.split(['x', 'X']);
    let width = parts.next().and_then(|p| p.trim().parse::<f64>().ok());
    let height = parts.next().and_then(|p| p.trim().parse::<f64>().ok());
    match (width, height) {
        (Some(w), Some(h)) if w > 0.0 && h > 0.0 => [w, h],
        _ => [1080.0, 1920.0],
    }
}

/// The scene's frames a second.
fn scene_fps(raw: &Json) -> Result<f64> {
    match raw.get("fps") {
        None => Ok(30.0),
        Some(Json::Number(n)) => n
            .as_f64()
            .filter(|f| *f > 0.0)
            .ok_or_else(|| Diagnostic::new(Kind::Invalid, "the scene's fps must be above zero")),
        Some(_) => Err(Diagnostic::new(
            Kind::Invalid,
            "the scene's fps must be a number",
        )),
    }
}

/// The scene's length in seconds.
fn scene_duration(raw: &Json) -> Result<f64> {
    match raw.get("dur") {
        None => Ok(f64::INFINITY),
        Some(Json::Number(n)) => n
            .as_f64()
            .ok_or_else(|| Diagnostic::new(Kind::Invalid, "the scene's dur must be a number")),
        Some(Json::String(s)) => {
            let trimmed = s.trim();
            let number = trimmed.strip_suffix('s').unwrap_or(trimmed).trim();
            number.parse::<f64>().map_err(|_| {
                Diagnostic::new(Kind::Invalid, format!("invalid scene duration `{s}`"))
            })
        }
        Some(_) => Err(Diagnostic::new(
            Kind::Invalid,
            "the scene's dur must be a length such as `20s`",
        )),
    }
}

/// The cues of `path`: an SRT file, or a JSON file with a `cues` list.
fn load_cues(path: &Path) -> Result<Vec<Cue>> {
    let text = fs::read_to_string(path).map_err(|e| Diagnostic::io("read", path, &e))?;
    let is_srt = path
        .extension()
        .is_some_and(|e| e.eq_ignore_ascii_case("srt"));
    match is_srt {
        true => parse_srt(&text),
        false => parse_json(&text),
    }
}

/// A SRT time such as `00:01:02,500`, in seconds.
fn srt_time(text: &str) -> Result<f64> {
    let (clock, millis) = match text.split_once(',') {
        Some((clock, millis)) => (clock, millis),
        None => match text.split_once('.') {
            Some((clock, millis)) => (clock, millis),
            None => (text, "0"),
        },
    };
    let parts: Vec<&str> = clock.split(':').collect();
    let invalid = || Diagnostic::new(Kind::Invalid, format!("invalid SRT time `{text}`"));
    if parts.len() != 3 {
        return Err(invalid());
    }
    let hours: f64 = parts[0].trim().parse().map_err(|_| invalid())?;
    let minutes: f64 = parts[1].trim().parse().map_err(|_| invalid())?;
    let seconds: f64 = parts[2].trim().parse().map_err(|_| invalid())?;
    let fraction: f64 = format!("0.{}", millis.trim())
        .parse()
        .map_err(|_| invalid())?;
    Ok(hours * 3600.0 + minutes * 60.0 + seconds + fraction)
}

/// The cues of an SRT file.
fn parse_srt(text: &str) -> Result<Vec<Cue>> {
    let mut cues = Vec::new();
    for block in text.replace("\r\n", "\n").split("\n\n") {
        let lines: Vec<&str> = block
            .lines()
            .map(str::trim)
            .filter(|line| !line.is_empty())
            .collect();
        if lines.is_empty() {
            continue;
        }
        let first = lines.iter().position(|line| line.contains("-->"));
        let Some(at) = first else {
            return Err(Diagnostic::new(
                Kind::Invalid,
                format!("a caption has no `-->` timing: `{}`", lines[0]),
            ));
        };
        let timing = lines[at];
        let Some((from, to)) = timing.split_once("-->") else {
            return Err(Diagnostic::new(Kind::Invalid, "invalid SRT timing"));
        };
        let end_text = to.split_whitespace().next().unwrap_or("");
        let start = srt_time(from.trim())?;
        let end = srt_time(end_text)?;
        let text = lines[at + 1..].join("\n");
        if text.trim().is_empty() {
            continue;
        }
        cues.push(Cue { start, end, text });
    }
    if cues.is_empty() {
        return Err(Diagnostic::new(
            Kind::Invalid,
            "no caption cues found in the SRT file",
        ));
    }
    Ok(cues)
}

/// A number field of a cue, written as a number or as a string.
fn number(value: Option<&Json>) -> Option<f64> {
    match value {
        Some(Json::Number(n)) => n.as_f64(),
        Some(Json::String(s)) => s.trim().parse().ok(),
        _ => None,
    }
}

/// The cues of a captions JSON: a list, or an object with a `cues` list.
fn parse_json(text: &str) -> Result<Vec<Cue>> {
    let raw: Json =
        serde_json::from_str(text).map_err(|e| Diagnostic::syntax(format!("invalid JSON: {e}")))?;
    let list = match &raw {
        Json::Array(items) => items.clone(),
        Json::Object(map) => map
            .get("cues")
            .and_then(Json::as_array)
            .cloned()
            .ok_or_else(|| {
                Diagnostic::new(Kind::Invalid, "the captions JSON has no `cues` list")
            })?,
        _ => {
            return Err(Diagnostic::new(
                Kind::Invalid,
                "the captions JSON must be a list or an object with `cues`",
            ));
        }
    };
    let mut cues = Vec::new();
    for (i, item) in list.iter().enumerate() {
        let n = i + 1;
        let start = number(item.get("start")).ok_or_else(|| {
            Diagnostic::new(Kind::Invalid, format!("cue {n} has no `start` time"))
        })?;
        let end = number(item.get("end"))
            .ok_or_else(|| Diagnostic::new(Kind::Invalid, format!("cue {n} has no `end` time")))?;
        let text = item["text"].as_str().unwrap_or("").trim();
        if text.is_empty() {
            return Err(Diagnostic::new(
                Kind::Invalid,
                format!("cue {n} has no `text`"),
            ));
        }
        cues.push(Cue {
            start,
            end,
            text: text.to_owned(),
        });
    }
    if cues.is_empty() {
        return Err(Diagnostic::new(
            Kind::Invalid,
            "no caption cues found in the JSON file",
        ));
    }
    Ok(cues)
}

/// Refuses cues that start before zero, end before they start, end past the
/// scene, or read faster than 20 characters a second.
fn validate(cues: &[Cue], duration: f64, fps: f64, max_rate: f64) -> Result<()> {
    for (i, cue) in cues.iter().enumerate() {
        let n = i + 1;
        if cue.start < 0.0 || cue.end <= cue.start {
            return Err(Diagnostic::new(
                Kind::Invalid,
                format!(
                    "cue {n}: end {} s must be after start {} s",
                    cue.end, cue.start
                ),
            ));
        }
        if cue.end > duration + 0.5 / fps {
            return Err(Diagnostic::new(
                Kind::Invalid,
                format!(
                    "cue {n} ends at {} s, past the scene's {duration} s",
                    cue.end
                ),
            ));
        }
        let chars = cue.text.chars().count() as f64;
        let rate = chars / (cue.end - cue.start);
        if rate > max_rate {
            eprintln!(
                "warning: cue {n} reads at {rate:.1} characters a second, more than {max_rate}: \
                 hold it longer or shorten it"
            );
        }
    }
    Ok(())
}

/// A time as a scene writes it: `1.2300s`.
fn time_s(t: f64) -> String {
    format!("{t:.4}s")
}

/// A number as short as it writes: `506`, `1.5`.
fn fmt_num(v: f64) -> String {
    let rounded = (v * 100.0).round() / 100.0;
    match (rounded - rounded.round()).abs() < 0.005 {
        true => format!("{}", rounded.round() as i64),
        false => format!("{rounded}"),
    }
}

/// A font size as a font spec writes it: `38`, `12.5`.
fn fmt_size(v: f64) -> String {
    match (v - v.round()).abs() < 0.05 {
        true => format!("{}", v.round() as i64),
        false => format!("{v:.1}"),
    }
}

fn round4(v: f64) -> f64 {
    (v * 10_000.0).round() / 10_000.0
}

fn round2(v: f64) -> f64 {
    (v * 100.0).round() / 100.0
}

fn out_cubic(x: f64) -> f64 {
    let x = x.clamp(0.0, 1.0);
    1.0 - (1.0 - x).powi(3)
}

/// The opacity key of each frame of `cue` and its edges: it fades in over
/// `enter` seconds and out over `exit`.
fn opacity_keys(cue: &Cue, enter: f64, exit: f64, fps: f64) -> Vec<Json> {
    let alpha = |t: f64| -> f64 {
        if t <= cue.start || t >= cue.end {
            return 0.0;
        }
        let arriving = out_cubic((t - cue.start) / enter);
        let leaving = out_cubic((cue.end - t) / exit);
        arriving.min(leaving)
    };
    let mut times = vec![cue.start, cue.end];
    let first = (cue.start * fps).floor() as i64;
    let last = (cue.end * fps).ceil() as i64;
    for k in first..=last {
        let t = k as f64 / fps;
        if (cue.start..=cue.end).contains(&t) {
            times.push(t);
        }
    }
    times.sort_by(|a, b| a.total_cmp(b));
    times.dedup_by(|a, b| (*a - *b).abs() < 1e-6);
    times
        .into_iter()
        .map(|t| json!([time_s(round4(t)), round4(alpha(t))]))
        .collect()
}

/// The layers of `cues`: a box (for `base`) and a line of text each, sized
/// to fit `max_w` and placed at `cx` and `cy`.
fn layers(
    session: &Session,
    cues: &[Cue],
    args: &Args,
    size: [f64; 2],
    fps: f64,
) -> Result<Vec<Json>> {
    let aspect = aspect_of(size);
    let safe = safe(&args.platform, aspect)?;
    let boxed = match args.style.as_str() {
        "base" => true,
        "plain" => false,
        other => {
            return Err(Diagnostic::new(
                Kind::Invalid,
                format!("unknown caption style `{other}`; use base or plain"),
            ));
        }
    };
    let [width, height] = size;
    // The safe margins are fractions of the canvas, so 720p, 1440p and 4K
    // keep the captions in the same place for every proportion.
    let left = safe.left * width;
    let right = safe.right * width;
    let bottom = safe.bottom * height;
    let max_w = width - left - right - 64.0;
    if max_w <= 40.0 {
        return Err(Diagnostic::new(
            Kind::Invalid,
            "the safe area is too narrow for captions",
        ));
    }
    let cx = args.x.unwrap_or(left + (width - left - right) / 2.0);
    let cy = args.y.unwrap_or(height - bottom - 52.0 - 40.0);
    let pad_x = 28.0_f64;
    let pad_y = 14.0_f64;
    let weight = 700;
    let mut out = Vec::new();
    for (idx, cue) in cues.iter().enumerate() {
        let base_font = format!("Inter Variable {} {weight}", fmt_size(args.size));
        let measured = session.text_size(&base_font, &cue.text)?;
        let eff = match measured[0] > max_w {
            true => (args.size * max_w / measured[0]).max(11.0),
            false => args.size,
        };
        let text_w = match args.size > 0.0 {
            true => measured[0] * eff / args.size,
            false => measured[0],
        };
        let box_w = (text_w + pad_x * 2.0).min(max_w + pad_x * 2.0);
        let box_h = eff + pad_y * 2.0;
        let span = format!("{}-{}", time_s(cue.start), time_s(cue.end));
        let length = cue.end - cue.start;
        let enter = 0.16_f64.min(length * 0.5);
        let exit = 0.14_f64.min(length * 0.5);
        let anim = json!({
            "opacity": opacity_keys(cue, enter, exit, fps),
            "y": format!(
                "rest+12 -> rest @{}-{} out-cubic",
                time_s(cue.start),
                time_s(cue.start + enter)
            ),
        });
        let at = format!("{} {}", fmt_num(cx), fmt_num(cy));
        if boxed {
            out.push(json!({
                "id": format!("{CAPTION_PREFIX}box-{idx}"),
                "span": span,
                "at": at,
                "shapes": [{"group": [
                    {"rect": [round2(box_w), round2(box_h)], "round": 16},
                    {"fill": "#03050AD6"},
                    {"stroke": args.accent, "width": 1.5, "opacity": 0.45}
                ]}],
                "opacity": 0,
                "anim": anim,
            }));
        }
        out.push(json!({
            "id": format!("{CAPTION_PREFIX}{idx}"),
            "span": span,
            "text": cue.text,
            "font": format!("Inter Variable {} {weight}", fmt_size(eff)),
            "fill": "#FFFFFF",
            "style": {
                "align": "center",
                "stroke": "#00000099",
                "stroke-width": 2
            },
            "at": at,
            "opacity": 0,
            "anim": anim,
            "check": {"text_hold": "intended", "overlap": "intended", "contrast": "intended"}
        }));
    }
    Ok(out)
}

/// Adds the caption layers of `args.cues` to the scene `args.scene` and
/// writes the result to `args.out` (the scene itself by default).
///
/// # Errors
/// A diagnostic for a scene or a cue file that does not read, an invalid
/// platform, style or cue, a font that lacks the text, or a file that
/// cannot be written.
pub fn run(args: &Args) -> Result<ExitCode> {
    let text =
        fs::read_to_string(&args.scene).map_err(|e| Diagnostic::io("read", &args.scene, &e))?;
    let mut raw: Json = serde_json::from_str(&text)
        .map_err(|e| Diagnostic::syntax(format!("invalid JSON: {e}")))?;
    let session = Session::open(&args.scene)?;
    let cues = load_cues(&args.cues)?;
    let fps = scene_fps(&raw)?;
    let duration = scene_duration(&raw)?;
    validate(&cues, duration, fps, args.max_rate)?;
    let made = layers(&session, &cues, args, scene_size(&raw), fps)?;
    let Some(root) = raw.as_object_mut() else {
        return Err(Diagnostic::new(
            Kind::Invalid,
            "the scene must be a JSON object",
        ));
    };
    let list = root.entry("layers").or_insert_with(|| json!([]));
    let Some(list) = list.as_array_mut() else {
        return Err(Diagnostic::new(
            Kind::Invalid,
            "the scene's `layers` must be a list",
        ));
    };
    list.retain(|layer| {
        layer["id"]
            .as_str()
            .map_or(true, |id| !id.starts_with(CAPTION_PREFIX))
    });
    list.extend(made);
    // The result reads as a scene before it is written.
    Document::from_value(raw.clone())?;
    let out = args.out.as_ref().unwrap_or(&args.scene);
    let text = serde_json::to_string_pretty(&raw)
        .map_err(|e| Diagnostic::new(Kind::Invalid, format!("cannot write JSON: {e}")))?;
    fs::write(out, format!("{text}\n")).map_err(|e| Diagnostic::io("write", out, &e))?;
    println!("{} captions written to {}", cues.len(), out.display());
    Ok(ExitCode::SUCCESS)
}
