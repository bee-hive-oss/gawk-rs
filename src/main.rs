//! Faithful Rust port of GNU awk (gawk) 5.4.2.
//!
//! This stub handles `--help` and `--version` only. Later commits fill in
//! option parsing and the rest of the tool.

use std::ffi::OsString;
use std::io::{self, Write};
use std::path::Path;

fn version_text() -> &'static str {
    include_str!("version.txt")
}

fn help_text() -> &'static str {
    include_str!("help.txt")
}

/// The text for `--help` or `--version`. Options end at `--` or at the program
/// text; everything after that belongs to the awk program.
fn info_text(args: &[OsString]) -> Option<&'static str> {
    let mut version = None;
    let mut args = args.iter().skip(1);
    while let Some(arg) = args.next() {
        match arg.to_str() {
            Some("-h" | "--help") => return Some(help_text()),
            Some("-V" | "--version") => version = Some(version_text()),
            // -E is always the last option.
            Some("-" | "--" | "-E" | "--exec") => break,
            // These take the next argument as their value.
            Some(
                "-f" | "-F" | "-v" | "-e" | "-i" | "-l" | "--file" | "--field-separator"
                | "--assign" | "--source" | "--include" | "--load",
            ) => {
                args.next();
            }
            _ if arg.as_encoded_bytes().starts_with(b"-") => {}
            _ => break,
        }
    }
    version
}

fn main() {
    let args: Vec<OsString> = std::env::args_os().collect();
    let name = args
        .first()
        .and_then(|prog| Path::new(prog).file_name())
        .and_then(|s| s.to_str())
        .unwrap_or("gawk");
    if let Some(text) = info_text(&args) {
        let mut stdout = io::stdout();
        if let Err(e) = stdout
            .write_all(text.as_bytes())
            .and_then(|()| stdout.flush())
        {
            eprintln!("{name}: error writing standard output: {e}");
            std::process::exit(2);
        }
        return;
    }
    // Not yet a full implementation. Exit 2 so the official suite records a
    // failure rather than a false pass.
    if args.len() > 1 {
        eprintln!("{name}: Try '{name} --help' for more information.");
        std::process::exit(2);
    }
    std::process::exit(2);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn version_matches_gawk_5_4_2() {
        let text = version_text();
        assert!(text.contains("GNU Awk 5.4.2"));
        assert!(text.contains("1989, 1991-2026"));
    }

    #[test]
    fn help_lists_expected_flags_and_bug_address() {
        let body = help_text();
        assert!(body.contains("--field-separator"));
        assert!(body.contains("gawkbug"));
    }

    #[test]
    fn help_and_version_are_options_only_before_the_program() {
        let info = |args: &[&str]| info_text(&args.iter().map(OsString::from).collect::<Vec<_>>());
        assert_eq!(info(&["gawk", "-h"]), Some(help_text()));
        assert_eq!(info(&["gawk", "-b", "-V"]), Some(version_text()));
        assert_eq!(info(&["gawk", "-V", "-h"]), Some(help_text()));
        assert_eq!(info(&["gawk", "-f", "p.awk", "-V"]), Some(version_text()));
        assert_eq!(info(&["gawk", "BEGIN { print ARGV[1] }", "-V"]), None);
        assert_eq!(info(&["gawk", "-F", "-h", "{ print $1 }"]), None);
        assert_eq!(info(&["gawk", "--", "{ print }", "--help"]), None);
        assert_eq!(info(&["gawk", "-E", "p.awk", "--help"]), None);
    }
}
