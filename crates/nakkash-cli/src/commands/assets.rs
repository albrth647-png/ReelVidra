//! `nakkash assets prepare`: fetch or copy an image safely, validate it and
//! cache it by content hash ([D234]).
//!
//! Only `https://` URLs or relative paths are accepted. No `..`, no
//! non-image MIME, size cap, SHA-256 cache. The ONNX cutout stays a separate
//! step (it needs a downloaded model).

use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, ExitCode};

use nakkash_engine::{Diagnostic, Kind, Result};
use sha2::{Digest, Sha256};

use clap::Subcommand;

/// The `nakkash assets` commands.
#[derive(Debug, Subcommand)]
pub enum AssetsCommand {
    /// Prepare an image: validate, hash and cache it.
    Prepare {
        /// URL (https://) or relative path to an image.
        input: String,
        /// Where to write the prepared asset.
        #[arg(long, value_name = "FILE", required = true)]
        out: PathBuf,
        /// Maximum download size in bytes.
        #[arg(long, value_name = "N", default_value_t = 10 * 1024 * 1024)]
        max_bytes: u64,
        /// Folder for the content-hash cache.
        #[arg(long, value_name = "DIR")]
        cache_dir: Option<PathBuf>,
    },
}

impl AssetsCommand {
    pub fn run(&self) -> Result<ExitCode> {
        match self {
            AssetsCommand::Prepare {
                input,
                out,
                max_bytes,
                cache_dir,
            } => run(&Args {
                input: input.clone(),
                out: out.clone(),
                max_bytes: *max_bytes,
                cache_dir: cache_dir.clone(),
            }),
        }
    }
}

pub struct Args {
    /// URL (https://) or relative path to an image.
    pub input: String,
    /// Where to write the prepared asset.
    pub out: PathBuf,
    /// Maximum download size in bytes.
    pub max_bytes: u64,
    /// Folder for the content-hash cache.
    pub cache_dir: Option<PathBuf>,
}

pub fn run(args: &Args) -> Result<ExitCode> {
    // Reject traversal and non-https URLs.
    if args.input.contains("..") {
        return Err(Diagnostic::new(
            Kind::Invalid,
            "path traversal is not allowed",
        ));
    }
    let is_url = args.input.starts_with("http://") || args.input.starts_with("https://");
    if is_url && !args.input.starts_with("https://") {
        return Err(Diagnostic::new(
            Kind::Invalid,
            "only https:// URLs are allowed",
        ));
    }

    let cache_dir = args
        .cache_dir
        .clone()
        .unwrap_or_else(|| PathBuf::from(".nakkash-assets"));
    fs::create_dir_all(&cache_dir).map_err(|e| Diagnostic::io("create", &cache_dir, &e))?;

    // Fetch or read into a temp file.
    let tmp = std::env::temp_dir().join(format!("nakkash-asset-{}.bin", std::process::id()));
    if is_url {
        let status = Command::new("curl")
            .arg("-sS")
            .arg("-L")
            .arg("--max-filesize")
            .arg(args.max_bytes.to_string())
            .arg("-o")
            .arg(&tmp)
            .arg(&args.input)
            .status();
        match status {
            Ok(s) if s.success() => {}
            Ok(s) => {
                return Err(Diagnostic::new(
                    Kind::Invalid,
                    format!("curl exited with {s}"),
                ));
            }
            Err(e) => {
                return Err(Diagnostic::new(
                    Kind::Io,
                    format!("could not run curl ({e})"),
                ));
            }
        }
    } else {
        let p = Path::new(&args.input);
        if p.is_absolute() {
            return Err(Diagnostic::new(
                Kind::Invalid,
                "absolute paths are not allowed",
            ));
        }
        fs::copy(p, &tmp).map_err(|e| Diagnostic::io("copy", p, &e))?;
    }

    let bytes = fs::read(&tmp).map_err(|e| Diagnostic::io("read", &tmp, &e))?;
    let _ = fs::remove_file(&tmp);

    if bytes.is_empty() {
        return Err(Diagnostic::new(Kind::Invalid, "the asset is empty"));
    }
    if bytes.len() as u64 > args.max_bytes {
        return Err(Diagnostic::new(
            Kind::Invalid,
            format!(
                "asset is {} bytes, over the {} limit",
                bytes.len(),
                args.max_bytes
            ),
        ));
    }
    if !is_image(&bytes) {
        return Err(Diagnostic::new(
            Kind::Invalid,
            "not a recognised image (PNG/JPEG/WebP)",
        ));
    }

    // Content hash.
    let mut h = Sha256::new();
    h.update(&bytes);
    let hash = format!("{:x}", h.finalize());
    let cached = cache_dir.join(format!("{hash}.bin"));

    if !cached.exists() {
        fs::write(&cached, &bytes).map_err(|e| Diagnostic::io("write", &cached, &e))?;
    }

    if let Some(parent) = args.out.parent() {
        fs::create_dir_all(parent).map_err(|e| Diagnostic::io("create", parent, &e))?;
    }
    fs::copy(&cached, &args.out).map_err(|e| Diagnostic::io("write", &args.out, &e))?;

    println!(
        "asset prepared: {} (sha256 {})",
        args.out.display(),
        &hash[..12]
    );
    Ok(ExitCode::SUCCESS)
}

fn is_image(bytes: &[u8]) -> bool {
    if bytes.len() < 12 {
        return false;
    }
    // PNG
    if bytes.starts_with(&[0x89, 0x50, 0x4E, 0x47, 0x0D, 0x0A, 0x1A, 0x0A]) {
        return true;
    }
    // JPEG
    if bytes.starts_with(&[0xFF, 0xD8, 0xFF]) {
        return true;
    }
    // WebP: RIFF....WEBP
    if bytes.starts_with(b"RIFF") && bytes[8..12] == *b"WEBP" {
        return true;
    }
    false
}
