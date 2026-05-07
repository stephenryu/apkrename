use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

use clap::Parser;

#[derive(Parser)]
#[command(
    version = concat!(env!("CARGO_PKG_VERSION"), env!("GIT_INFO")),
    about = "Rename and copy an APK with its version label"
)]
struct Args {
    /// Source APK file path
    src: PathBuf,

    /// Label prefix for the output filename [default: source filename]
    #[arg(short, long)]
    label: Option<String>,

    /// Output directory [default: current directory]
    #[arg(short, long, default_value = ".")]
    output: PathBuf,

    /// APK version string; if omitted, extracted from the APK via aapt
    #[arg(long = "apk-version")]
    apk_version: Option<String>,

    /// Path to aapt binary [default: aapt from PATH]
    #[arg(long)]
    aapt: Option<PathBuf>,
}

fn main() {
    let args = Args::parse();

    if !args.src.exists() {
        eprintln!("File not found: {}", args.src.display());
        std::process::exit(1);
    }

    let label = args.label.unwrap_or_else(|| {
        args.src.file_stem()
            .unwrap_or(args.src.as_os_str())
            .to_string_lossy()
            .into_owned()
    });

    let version = if let Some(v) = args.apk_version {
        v
    } else {
        let aapt = match args.aapt {
            Some(p) => {
                let aapt_bin = if cfg!(windows) { "aapt.exe" } else { "aapt" };
                let p = if p.is_dir() { p.join(aapt_bin) } else { p };
                if !p.exists() {
                    eprintln!("aapt not found: {}", p.display());
                    std::process::exit(1);
                }
                p
            }
            None => which::which("aapt").unwrap_or_else(|_| {
                eprintln!("aapt not found in PATH; use --aapt to specify the path");
                std::process::exit(1);
            }),
        };
        extract_version(&aapt, &args.src).unwrap_or_else(|| "0.0.0".to_string())
    };

    let dest_name = format!("{}_{}.apk", label, version);
    let dest = args.output.join(&dest_name);

    println!("label: {} \nversion: {}", label, version);
    println!("destination: {}", dest_name);

    if let Err(e) = fs::copy(&args.src, &dest) {
        eprintln!("Failed to copy: {}", e);
        std::process::exit(1);
    }
}


fn extract_version(aapt: &Path, apk: &Path) -> Option<String> {
    let output = Command::new(aapt)
        .args(["d", "badging"])
        .arg(apk)
        .output()
        .map_err(|e| eprintln!("Failed to run aapt ({}): {}", aapt.display(), e))
        .ok()?;

    if !output.status.success() {
        eprintln!("aapt exited with {}: {}", output.status, String::from_utf8_lossy(&output.stderr).trim());
        return None;
    }

    let stdout = String::from_utf8_lossy(&output.stdout);
    for line in stdout.lines() {
        if let Some(pos) = line.find("versionName='") {
            let rest = &line[pos + "versionName='".len()..];
            if let Some(end) = rest.find('\'') {
                return Some(rest[..end].to_string());
            }
        }
    }

    eprintln!("versionName not found in aapt output");
    None
}
