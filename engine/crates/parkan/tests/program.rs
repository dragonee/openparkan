//! The program run as a player or a script runs it, as far as it goes with no install and no
//! window.

use std::process::{Command, Output};

fn parkan(args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_parkan")).args(args).output().unwrap()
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
