//! `nakkash preview`: a tiny local HTTP server that renders frames of a scene
//! on demand, so it can be inspected in a browser without rendering the whole
//! video ([D237]).

use std::fs;
use std::io::{Read, Write};
use std::net::TcpListener;
use std::path::{Path, PathBuf};
use std::process::{Command, ExitCode};

use nakkash_engine::{Diagnostic, Kind, Result};

pub struct Args {
    pub scene: PathBuf,
    pub port: u16,
}

pub fn run(args: &Args) -> Result<ExitCode> {
    let text =
        fs::read_to_string(&args.scene).map_err(|e| Diagnostic::io("read", &args.scene, &e))?;
    let v: serde_json::Value = serde_json::from_str(&text)
        .map_err(|e| Diagnostic::new(Kind::Invalid, format!("bad JSON: {e}")))?;
    let fps = v.get("fps").and_then(|x| x.as_f64()).unwrap_or(30.0);
    let dur_str = v.get("dur").and_then(|x| x.as_str()).unwrap_or("0");
    let dur = parse_dur(dur_str, fps);
    let total = (dur * fps).round() as u32;

    let cache = std::env::temp_dir().join("nakkash-preview");
    fs::create_dir_all(&cache).map_err(|e| Diagnostic::io("create", &cache, &e))?;

    let bin = std::env::current_exe().map_err(|e| Diagnostic::new(Kind::Io, format!("{e}")))?;

    let listener = TcpListener::bind(format!("127.0.0.1:{}", args.port))
        .map_err(|e| Diagnostic::new(Kind::Io, format!("bind: {e}")))?;
    println!(
        "preview: http://127.0.0.1:{}  ({} frames)",
        args.port, total
    );
    for stream in listener.incoming() {
        let mut stream = match stream {
            Ok(s) => s,
            Err(_) => continue,
        };
        let mut buf = [0u8; 4096];
        let n = stream.read(&mut buf).unwrap_or(0);
        let req = String::from_utf8_lossy(&buf[..n]);
        let path = req
            .lines()
            .next()
            .unwrap_or("")
            .split_whitespace()
            .nth(1)
            .unwrap_or("/");
        if path == "/" {
            let html = format!(
                "<!doctype html><html><head><meta charset=utf-8><title>preview</title></head><body>\
                <h1>nakkash preview</h1><p>frames: {total}</p>\
                <input type=range min=0 max={max} value=0 id=r oninput=\"document.getElementById('i').src='/frame/'+this.value+'.png'\">\
                <br><img id=i src=/frame/0.png style=max-width:100%></body></html>",
                max = total.saturating_sub(1)
            );
            let _ = write_response(&mut stream, "text/html", html.as_bytes());
        } else if let Some(name) = path.strip_prefix("/frame/") {
            let idx: u32 = name.trim_end_matches(".png").parse().unwrap_or(0);
            let idx = idx.min(total.saturating_sub(1));
            let png = ensure_frame(&bin, &args.scene, idx, &cache);
            match png {
                Some(bytes) => {
                    let _ = write_response(&mut stream, "image/png", &bytes);
                }
                None => {
                    let _ = write_response(&mut stream, "text/plain", b"render failed");
                }
            }
        } else {
            let _ = write_response(&mut stream, "text/plain", b"not found");
        }
    }
    Ok(ExitCode::SUCCESS)
}

fn ensure_frame(bin: &Path, scene: &Path, idx: u32, cache: &Path) -> Option<Vec<u8>> {
    let name = format!("frame-{:05}.png", idx);
    let p = cache.join(&name);
    if !p.exists() {
        let status = Command::new(bin)
            .arg("render")
            .arg(scene)
            .arg("--frames")
            .arg(idx.to_string())
            .arg("--out")
            .arg(cache)
            .status()
            .ok()?;
        if !status.success() {
            return None;
        }
    }
    fs::read(&p).ok()
}

fn write_response(
    stream: &mut std::net::TcpStream,
    ctype: &str,
    body: &[u8],
) -> std::io::Result<()> {
    write!(
        stream,
        "HTTP/1.1 200 OK\r\nContent-Type: {}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
        ctype,
        body.len()
    )?;
    stream.write_all(body)?;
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
