use std::process::Command;

fn main() {
    let build_date = build_date();
    let git_info = match git_hash() {
        Some(h) => format!(" ({} {})", h, build_date),
        None => format!(" ({})", build_date),
    };

    println!("cargo:rustc-env=GIT_INFO={}", git_info);
    println!("cargo:rerun-if-changed=.git/HEAD");
    println!("cargo:rerun-if-changed=.git/refs/");
}

fn git_hash() -> Option<String> {
    let out = Command::new("git").args(["rev-parse", "--short", "HEAD"]).output().ok()?;
    out.status.success().then(|| String::from_utf8(out.stdout).ok())?.map(|s| s.trim().to_string())
}

fn build_date() -> String {
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs();
    let days = now / 86400;
    let (mut y, mut m, mut d) = (1970u32, 1u32, 1u32);
    let mut remaining = days;
    loop {
        let days_in_year = if y % 4 == 0 && (y % 100 != 0 || y % 400 == 0) { 366 } else { 365 };
        if remaining < days_in_year { break; }
        remaining -= days_in_year;
        y += 1;
    }
    let leap = y % 4 == 0 && (y % 100 != 0 || y % 400 == 0);
    for days_in_month in [31, if leap { 29 } else { 28 }, 31, 30, 31, 30, 31, 31, 30, 31, 30, 31] {
        if remaining < days_in_month { break; }
        remaining -= days_in_month;
        m += 1;
    }
    d += remaining as u32;
    format!("{:04}-{:02}-{:02}", y, m, d)
}
