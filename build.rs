use std::process::Command;

fn git(args: &[&str]) -> Option<String> {
    let out = Command::new("git").args(args).output().ok()?;
    if !out.status.success() {
        return None;
    }
    let s = String::from_utf8_lossy(&out.stdout).trim().to_string();
    if s.is_empty() {
        None
    } else {
        Some(s)
    }
}

fn main() {
    println!("cargo:rerun-if-changed=build.rs");
    println!("cargo:rerun-if-changed=build-number.txt");
    println!("cargo:rerun-if-changed=src");

    let from_file = std::fs::read_to_string("build-number.txt").unwrap_or_default();
    let build = std::env::var("BRUSHWORKS_BUILD")
        .ok()
        .or_else(|| Some(from_file.trim().to_string()))
        .filter(|s| s.parse::<u64>().is_ok())
        .unwrap_or_else(|| "1".to_string());

    let date = std::env::var("SOURCE_DATE_EPOCH").ok();
    let build_date = if date.is_some() {
        String::new()
    } else {
        Command::new("date")
            .arg("+%Y-%m-%d")
            .output()
            .ok()
            .map(|o| String::from_utf8_lossy(&o.stdout).trim().to_string())
            .unwrap_or_default()
    };

    let commit = git(&["rev-parse", "--short=7", "HEAD"]).unwrap_or_else(|| "unversioned".into());
    let dirty = git(&["status", "--porcelain"]).is_some_and(|s| !s.is_empty());
    let commit = if dirty { format!("{commit}-dirty") } else { commit };

    println!("cargo:rustc-env=BRUSHWORKS_BUILD={build}");
    println!("cargo:rustc-env=BRUSHWORKS_BUILD_DATE={build_date}");
    println!("cargo:rustc-env=BRUSHWORKS_COMMIT={commit}");
}
