//! What this build is called, for `--version`, the main menu and the log: the version a release's
//! script was given, which is its tag's, or the workspace's own and that it was built from
//! source, at which commit if git can tell.

use std::process::Command;

fn main() {
    const RELEASE: &str = "OPENPARKAN_VERSION";
    println!("cargo::rerun-if-changed=build.rs");
    println!("cargo::rerun-if-env-changed={RELEASE}");
    let version = match std::env::var(RELEASE) {
        Ok(version) if !version.is_empty() => version,
        _ => {
            let at = commit().map_or(String::new(), |commit| format!(" at {commit}"));
            format!("{}, from source{at}", env!("CARGO_PKG_VERSION"))
        }
    };
    println!("cargo::rustc-env=OPENPARKAN_BUILD={version}");
}

/// The commit checked out, and this script run again once it is another; `None` with no git, or
/// where this is no checkout of the project: an archive unpacked inside some other repository has
/// that one's commit and not its own.
fn commit() -> Option<String> {
    let asked = ["rev-parse", "--show-prefix", "--git-path", "logs/HEAD", "--short", "HEAD"];
    let out = Command::new("git").args(asked).output().ok().filter(|out| out.status.success())?;
    let text = String::from_utf8(out.stdout).ok()?;
    let mut lines = text.lines();
    let (folder, log, commit) = (lines.next()?, lines.next()?, lines.next()?);
    if folder != "engine/crates/parkan/" {
        return None;
    }
    // A file that is not there would have every build run this again.
    if std::path::Path::new(log).exists() {
        println!("cargo::rerun-if-changed={log}");
    }
    Some(commit.to_owned())
}
