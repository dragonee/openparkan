//! The program run as a player or a script runs it, as far as it goes with no install and no
//! window.

use std::path::{Path, PathBuf};
use std::process::{Command, Output};

fn parkan(args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_parkan")).args(args).output().unwrap()
}

/// A player with a home of their own, and the program's folder in it.
struct Player {
    home: PathBuf,
}

impl Player {
    fn new(name: &str) -> Player {
        let home = std::env::temp_dir().join(format!("openparkan-player-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&home);
        std::fs::create_dir_all(&home).unwrap();
        Player { home }
    }

    /// The program run by this player, from no terminal and hands off: `--trace` has it open no
    /// dialog.
    fn runs(&self, args: &[&str]) -> Output {
        let mut program = Command::new(env!("CARGO_BIN_EXE_parkan"));
        program.env("HOME", &self.home).env("USERPROFILE", &self.home);
        program.env("PARKAN_USER_DIR", self.home.join("kept")).env_remove("PARKAN_DIR");
        program.arg("--trace").args(args).output().unwrap()
    }

    fn file(&self, name: &str) -> String {
        std::fs::read_to_string(self.home.join("kept").join(name)).unwrap_or_default()
    }
}

impl Drop for Player {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.home);
    }
}

#[test]
fn the_program_says_which_build_it_is() {
    let said = parkan(&["--version"]);
    assert!(said.status.success());
    let said = String::from_utf8(said.stdout).unwrap();
    assert_eq!(said, format!("openparkan {}\n", env!("OPENPARKAN_BUILD")));
    assert!(
        said.contains(env!("CARGO_PKG_VERSION")) || option_env!("OPENPARKAN_VERSION").is_some(),
        "{said}"
    );
}

#[test]
fn a_run_leaves_a_log_that_says_what_it_was_and_not_whose() {
    let ann = Player::new("log");
    let nowhere = ann.home.join("no game here");
    let run = ann.runs(&["--game", nowhere.to_str().unwrap()]);
    assert!(!run.status.success());
    let log = ann.file("openparkan.log");
    assert!(log.contains(&format!("openparkan {}", env!("OPENPARKAN_BUILD"))), "{log}");
    assert!(log.contains(std::env::consts::ARCH) && log.contains("--trace"), "{log}");
    assert!(log.contains("no Parkan install in ~"), "{log}");
    let home = ann.home.file_name().and_then(|n| n.to_str()).unwrap();
    assert!(!log.contains(home), "{log}");
    assert!(String::from_utf8_lossy(&run.stderr).contains("no Parkan install in"), "said there as ever");
    // The next run begins another, and leaves this one beside it.
    ann.runs(&["--game", "elsewhere"]);
    assert_eq!(ann.file("openparkan.previous.log"), log);
    assert!(ann.file("openparkan.log").contains("no Parkan install in elsewhere"));
}

#[test]
fn a_run_with_no_window_leaves_the_log_alone() {
    let ann = Player::new("headless");
    ann.runs(&["--headless", "--game", "elsewhere"]);
    ann.runs(&["--screenshot", "none.png", "--game", "elsewhere"]);
    assert!(!Path::new(&ann.home.join("kept")).exists());
}

#[test]
fn a_log_that_cannot_be_written_stops_nothing() {
    let ann = Player::new("unwritable");
    std::fs::write(ann.home.join("kept"), "a file where the folder would be").unwrap();
    let run = ann.runs(&["--game", "elsewhere"]);
    let said = String::from_utf8_lossy(&run.stderr);
    assert!(said.contains("no log: ") && said.contains("no Parkan install in elsewhere"), "{said}");
}

#[test]
fn a_panic_is_in_the_log_with_its_place_and_the_way_to_it() {
    let ann = Player::new("panic");
    let run = ann.runs(&["--panic", "start"]);
    assert_eq!(run.status.code(), Some(101));
    assert!(String::from_utf8_lossy(&run.stderr).contains("asked for with --panic start"));
    let log = ann.file("openparkan.log");
    let panic = log.split_once("panic on the main thread").expect(&log).1;
    assert!(panic.lines().next().unwrap().contains("crash.rs:"), "{log}");
    assert!(panic.contains("asked for with --panic start"), "{log}");
    // The trace, with names in it.
    assert!(panic.contains("parkan::main") || panic.contains("parkan::run"), "{log}");
    assert!(!log.contains("closed"), "{log}");
}
