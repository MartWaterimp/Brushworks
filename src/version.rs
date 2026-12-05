//! Version and build identity. Users quote the build number in bug reports.

pub const VERSION: &str = env!("CARGO_PKG_VERSION");

/// Human readable release name for the beta line.
pub const DISPLAY_VERSION: &str = "0.1 beta";

/// Monotonic build number, bumped by `scripts/bump-build.sh` for every packaged build.
pub fn build_number() -> u64 {
    option_env!("BRUSHWORKS_BUILD")
        .and_then(|s| s.trim().parse().ok())
        .unwrap_or(1)
}

pub fn build_date() -> &'static str {
    option_env!("BRUSHWORKS_BUILD_DATE").unwrap_or("")
}

pub fn commit() -> &'static str {
    option_env!("BRUSHWORKS_COMMIT").unwrap_or("unversioned")
}

/// Short label used in the status bar and window subtitle: `0.1 beta · build 7`.
pub fn short_line() -> String {
    format!("{DISPLAY_VERSION} · build {}", build_number())
}

/// Full line, used by `--build-info`, the About box and bug report links.
pub fn long_line() -> String {
    let date = build_date();
    let date = if date.is_empty() {
        String::new()
    } else {
        format!(" · built {date}")
    };
    format!(
        "Brushworks {DISPLAY_VERSION} ({}), build {} · commit {}{date}",
        VERSION,
        build_number(),
        commit()
    )
}

/// Pre-filled GitHub issue URL so reports always carry the build number.
pub fn bug_report_url() -> String {
    let title = format!("Bug report — build {}", build_number());
    let body = format!(
        "**What happened**\n\n\n**Steps to reproduce**\n1. \n2. \n\n**Expected**\n\n\n\
         ---\n{}",
        long_line()
    );
    format!(
        "https://github.com/MartWaterimp/Brushworks/issues/new?title={}&body={}",
        urlencode(&title),
        urlencode(&body)
    )
}

fn urlencode(s: &str) -> String {
    let mut out = String::with_capacity(s.len() * 3);
    for b in s.bytes() {
        match b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => {
                out.push(b as char)
            }
            b' ' => out.push_str("%20"),
            _ => out.push_str(&format!("%{b:02X}")),
        }
    }
    out
}
