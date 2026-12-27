//! Against the install: `cargo test -- --ignored`.
//!
//! Each file here checks one thing the game does; `common` holds the fixtures they share.
//! One file's tests run on their own: `cargo test --test install weapons:: -- --ignored`.

mod aims;
mod audio;
mod base;
mod campaign;
mod common;
mod keys;
mod maps;
mod menus;
mod mission_01;
mod mission_02;
mod mission_03;
mod mission_04;
mod motion;
mod saves;
mod scene;
mod selection;
mod smoke;
mod squad;
mod towers;
mod valley_tower;
mod view;
mod weapons;
mod weather;
mod winnable;
