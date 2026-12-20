//! `parkan`: Parkan: Iron Strategy, played from the install.
//!
//! With no mission given it opens the game's menus, which lead to every campaign's missions and
//! the single ones; a mission started there comes back to them when it is left. With one, or a
//! flag that says where its hero starts, it opens that mission in its hero's cockpit, or flies a
//! debug camera over it, and leaving it closes the window.
//!
//! ```text
//! parkan [--game DIR | --choose-game] [--mission MISSIONS/…] [--fly]
//!        [--screenshot OUT.png] [--size WxH] [--top-down] [--look X,Y,Z,TX,TY,TZ]
//!        [--headless] [--log] [--level easy|medium|hard] [--ticks N] [--hold SCAN_W,SCAN_A] [--press N] [--release N] [--tap TICK:SCAN,…] [--mouse DX,DY] [--trace] [--silent] [--sway]
//!        [--capture-idle] [--god-mode] [--stretch-hud] [--save-to-game] [--outcome won|lost] [--text "…"] [--face NAME,DISTANCE] [--at X,Y,YAW[,Z]] [--pod NAME] [--drive PATH] [--upgrade NAME] [--sight-level] [--hq] [--take NAME] [--designer] [--design PART,…]
//!        [--skip-briefing] [--briefing-at SECONDS] [--objectives] [--map] [--game-menu] [--help-screen PAGE]
//!        [--load SLOT] [--menu SCREEN] [--cursor X,Y] [--wipe MS] [--keys MS:KEY,…]
//!        [--all-missions] [--same-row] [--play-on] [--run-on] [--game-keys] [--fullscreen | --windowed] [--frames SECONDS]
//! parkan --version
//! ```
//!
//! In the cockpit the hero's own input table drives it: W/S walk, A/D strafe,
//! the mouse turns the hull and tilts the turret, Shift and the mouse look
//! around. A click grabs the mouse; on foot Escape opens the game menu, which lets it go.
//! With `--fly`: W/A/S/D and Q/E fly, the right mouse button held turns, Shift is
//! faster.
//!
//! `--ticks`, `--hold` and `--mouse` play the hero for that many 60 Hz ticks
//! holding those keys and moving the mouse by that many counts a tick, before a
//! `--screenshot`, drawn off screen, or with `--headless` printing where it got to, and with
//! both, both. In the window
//! `--hold` keeps those keys down and `--mouse` adds its counts every tick, and
//! `--trace` prints where the hero is every second, and the window's key, modifier and
//! focus events, and how long its frames take. `--silent` opens no sound device.
//!
//! `--frames SECONDS` plays the mission for so long with no window, drawing each frame as the
//! window would into a picture of `--size`, and prints how long they take: `--frames 10
//! --skip-briefing --mouse 6,0` turns the hero round meanwhile.
//!
//! The flags that say where the hero starts and what it is driving — `--at`, `--face`,
//! `--pod`, `--drive`, `--take`, `--hq`, `--build`, `--upgrade`, `--wingmen`, `--capture` — apply in all
//! three, the window included.
//!
//! Cmd frees the cursor and lets every key up, as leaving the window does, so a system
//! shortcut such as Cmd-Shift-4 leaves nothing held.
//!
//! The hero's view holds the heading it moves along; `--sway` lets it swing with the
//! gait, ten degrees each way on a run, as the game's does.
//!
//! `--god-mode` is a cheat of the engine's own: the hero walks 2.5 times as fast, has 10 times
//! the hit points and its rounds do 10 times the damage.
//!
//! A captured bot stands by until it is given an order; `--capture-idle` leaves it with
//! none, as the game's capture does, so it engages a hostile within 500 on its own.
//! The cockpit's HUD keeps the game's 640 × 480 layout round on a wide window, its corners
//! on the window's; `--stretch-hud` stretches it across as the game's does. F2 hides the
//! message box or shows it again. The warbot designer saves a design to the player's own
//! folder (`openparkan/units` in `~/Library/Application Support` on macOS); `--save-to-game`
//! writes it into the game's `units/`, as the game does.
//!
//! `--text` draws a string in the game font near the top of a `--screenshot`,
//! `--outcome won|lost` has the mission won or lost from its start, or a screenshot's as it is
//! drawn, and `--face NAME,DISTANCE`
//! stands the hero that far from the mission object whose path ends in NAME, facing it, before
//! `--ticks` play.
//!
//! Once a mission is won or lost its panel takes the HUD's place and play goes on under
//! it: Esc leaves, and after a loss R restarts the mission.
//!
//! A campaign mission opens on its briefing: the camera flies its waypoints over the paused
//! world while its voices speak and its subtitles run, until the path ends or Esc skips it.
//! `--skip-briefing` starts in the cockpit at once, and `--briefing-at SECONDS` draws a
//! `--screenshot` of the briefing that far in.
//!
//! The objectives screen opens as the cockpit first shows and closes 7 s later; F12 opens and
//! closes it, and Esc closes it. M opens the satellite map, and ] and [ make it more or less
//! opaque. A `--screenshot` draws the cockpit with neither, unless `--objectives` or `--map`;
//! `--game-menu` draws the game menu with the cursor on *Resume game*, and `--help-screen` the
//! help screen on its page `mission`, `controls` or `history`.
//!
//! `--load SLOT` starts with the saved game in that slot, 1 to 7, the last being F7's.
//!
//! `--menu SCREEN` opens the menus on that screen, or draws a `--screenshot` of it: `main`,
//! `start`, `campaigns`, `missions=N` (campaign N), `singles`, `load`, `options`, `video`, `audio`,
//! `controls`, `quit`, or for a screenshot `loading`. `--cursor X,Y` puts the screenshot's cursor there on
//! the 640 × 480 page, and `--wipe MS` draws it that far into going black.
//!
//! `--keys MS:KEY,…` works the menus' window without hands: each of `up`, `down`, `left`,
//! `right`, `enter` and `escape` is pressed that long after the window opens, and the mouse is
//! not heard; a `--screenshot` of the menus is drawn after them all. In a mission `escape` skips
//! its briefing, or leaves it as *Quit game* does, and a scan name, `SCAN_F7`, presses that key. With
//! `--trace` each change of what the window shows is printed.
//!
//! The menus open the campaigns one by one, by the wins kept in the player's own folder
//! (`openparkan/MISSIONS/dispatcher.ini`, or with `--save-to-game` the install's own);
//! `--all-missions` opens everything. A mission won comes back to the next one's row, or with
//! `--same-row` to its own as the game's does, and takes no more of the player's keys under its
//! panel, or with `--play-on` does.
//!
//! Alt+Enter goes between a window and fullscreen, and so do F11 on Windows and Linux and
//! Ctrl+Cmd+F on a Mac; which of the two it was is kept in the player's own `Iron_3D.ini`, and so
//! is the window's size.
//! `--fullscreen` and `--windowed` open it so this once, and `fullscreen` among `--keys` is the
//! same switch without hands.
//!
//! A mission stands still while another window has the keyboard, and goes on from there; with
//! `--run-on` it runs on, as the game's does. One worked by `--hold`, `--mouse`, `--keys` or
//! `--trace` runs on whatever has the keyboard, and keeps its keys down.

// Opened from its icon on Windows, a release has its window and no console behind it. A debug
// build keeps the console, for what is printed there.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod about;
mod audio;
mod camera;
mod chronicle;
mod crash;
mod dialog;
mod frames;
mod health;
mod keyboard;
mod locate;
mod menu;
mod mouse;
mod notice;
#[cfg(test)]
mod offscreen;
mod prefs;
mod program;
mod saves;
mod scene;
mod window;

use std::collections::HashSet;
use std::path::{Path, PathBuf};
use std::process::ExitCode;
use std::sync::Arc;
use std::time::Instant;

use anyhow::{Context, Result, bail};
use camera::FlyCamera;
use glam::Vec3;
use mouse::Hold;
use parkan_formats::{fault, gamedir, note};
use parkan_render::{Gpu, Renderer};
use parkan_world::keys::Keys;
use parkan_world::shell::loading::Step;
use parkan_world::terrain::Terrain;
use winit::event::{DeviceEvent, ElementState, MouseButton, WindowEvent};
use winit::event_loop::{ActiveEventLoop, ControlFlow, EventLoop};
use winit::keyboard::{KeyCode, PhysicalKey};
use winit::window::Window;

/// What this build is called (`build.rs`).
const VERSION: &str = env!("OPENPARKAN_BUILD");
/// The simulation runs at a fixed 60 ticks a second.
const TICK_MS: f64 = 1000.0 / 60.0;
/// How long after the window has the keyboard back a click is still the one that gave it.
const CLICK_BACK: std::time::Duration = std::time::Duration::from_millis(250);

#[derive(Clone)]
struct Args {
    game: Option<PathBuf>,
    /// Ask for the game's folder, whether or not one is known.
    choose_game: bool,
    /// `--mission`, or none for the menus or, where another flag asks for a mission, Mission 01.
    mission: Option<String>,
    /// `--load SLOT`: the saved game in that slot, 1 to 7, the last the quick save's.
    load: Option<usize>,
    /// `--menu SCREEN`: the menus open on that screen; `--cursor X,Y` and `--wipe MS`: where a
    /// screenshot's cursor is on their page, and how far into going black they are.
    menu: Option<String>,
    cursor: Option<[f32; 2]>,
    wipe: Option<f64>,
    /// `--keys MS:KEY,…`: the menus' keys and a mission's, each pressed so long after the window
    /// opens.
    keys: Vec<(f64, menu::Pressed)>,
    fly: bool,
    screenshot: Option<PathBuf>,
    size: (u32, u32),
    top_down: bool,
    /// `--look X,Y,Z,TX,TY,TZ`: a screenshot camera at X,Y,Z looking at TX,TY,TZ.
    look: Option<[f32; 6]>,
    headless: bool,
    /// `--silent`: the sound device is not opened, for trying things without hands.
    silent: bool,
    /// `--frames SECONDS`: how long the mission's frames take, with no window.
    frames: Option<f64>,
    /// `--trace`: the window prints where the hero is every second of game time, its key, modifier
    /// and focus events, and how long its frames take.
    trace: bool,
    /// `--sway`: the view swings with the hero's gait, as the game's does.
    sway: bool,
    /// `--capture-idle`: a captured bot is given no order, as the game's capture gives none.
    capture_idle: bool,
    /// `--tap TICK:SCAN,…`: each key goes down at its tick of `--ticks` and up two ticks on,
    /// run through the game's chords as a key of the window is: `--tap 120:SCAN_ENTER`.
    tap: Vec<(u32, String)>,
    /// `--log`: with `--headless`, a line for each unit made, lost or captured, each task a
    /// robot takes up and each objective's change, in place of the line a second.
    log: bool,
    /// `--god-mode`: the hero is 2.5× as fast, has 10× the hit points and does 10× the damage.
    god_mode: bool,
    /// `--level easy|medium|hard`, or 0 to 2: the game level, in place of `Iron_3D.ini`'s
    /// `[CS] GAME_LEVEL`. The clans' scripts take their `fDifficulty` from it and the other
    /// clans' units their hit points.
    level: Option<usize>,
    /// `--fire-below`: a building's guns fire on a target below the lowest its turret looks, as
    /// the game's do.
    fire_below: bool,
    /// `--stretch-hud`: the HUD's layout stretches to the window, as the game's does.
    stretch_hud: bool,
    /// `--save-to-game`: the warbot designer saves into the game's `units/`, and wins are kept in
    /// its `MISSIONS/dispatcher.ini`, as the game does.
    save_to_game: bool,
    /// `--play-on`: a won mission stays in the player's hands under its panel, and can still be
    /// lost, as the game's does.
    play_on: bool,
    /// `--run-on`: a mission runs on while another window has the keyboard, as the game's does.
    run_on: bool,
    /// `--same-row`: the menus come back on the row of the mission just won, as the game's do,
    /// and not on the next one's.
    same_row: bool,
    /// `--game-keys`: the install's own keys alone, with neither the engine's second ones nor the
    /// player's.
    game_keys: bool,
    /// `--all-missions`: the menus have every campaign and mission open, as `[COMMON]
    /// ALL_AVAILABLE` in `MISSIONS/dispatcher.ini` has the game's.
    all_missions: bool,
    /// `--fullscreen` or `--windowed`: how the window opens this once, whatever is kept.
    fullscreen: Option<bool>,
    /// `--outcome won|lost`: the mission is taken to have that outcome from its start.
    outcome: Option<bool>,
    /// `--text`: a string a screenshot draws in the game font.
    text: Option<String>,
    /// `--face NAME,DISTANCE`: the hero starts that far from that object, facing it.
    face: Option<(String, f32)>,
    /// `--at X,Y,YAW[,Z]`: the hero starts on the ground at X,Y, turned to YAW; with Z, on the
    /// highest floor at or below Z, as in a building's buried rooms.
    at: Option<[f32; 4]>,
    /// `--pod NAME`: the hero starts on the control pod of the building whose path ends in NAME.
    pod: Option<String>,
    /// `--drive PATH`: a unit of that design is made beside the hero, and the hero boards it.
    drive: Option<String>,
    /// `--hq`: the hero takes and boards the mission's first HQ unit with Enter from 12 m, and
    /// Enter again opens its command view, before `--ticks` play.
    hq: bool,
    /// `--take NAME`: from the command view `--hq` or `--pod` opens, the player's unit whose path
    /// ends in NAME is taken over by telepresence, before `--ticks` play.
    take: Option<String>,
    /// `--designer`: a screenshot with the warbot designer open on the first factory, and
    /// `--design PART,…` the parts fitted to it in turn.
    designer: bool,
    design: Vec<String>,
    /// `--skip-briefing`: the mission starts in the cockpit, as Esc in its briefing would.
    skip_briefing: bool,
    /// `--briefing-at SECONDS`: a screenshot of the briefing that far in.
    briefing_at: Option<f64>,
    /// `--objectives`, `--map`: a screenshot with the objectives screen up, or the map open.
    objectives: bool,
    map: bool,
    /// `--game-menu`: the game menu up, the cursor on *Resume game* (docs/39).
    game_menu: bool,
    /// `--help-screen mission|controls|history`: the help screen up on that page.
    help_screen: Option<usize>,
    /// `--page N`: a screenshot in command mode with the commander panel on page N.
    page: Option<u8>,
    /// `--ghost X,Y`: a screenshot in command mode with the first builder placing a mine at X,Y.
    ghost: Option<[f32; 2]>,
    /// `--camera-yaw RAD`: command mode's camera turned to that yaw for a screenshot.
    camera_yaw: Option<f32>,
    /// `--build X,Y`: the first builder of the player's clan is ordered to build a mine at X,Y
    /// before `--ticks` play.
    build: Option<[f32; 2]>,
    /// `--upgrade NAME`: the first builder of the player's clan, or one of [`UPGRADER`] made
    /// beside the hero where it has none, is ordered to upgrade the building whose path ends in
    /// NAME before `--ticks` play.
    upgrade: Option<String>,
    /// `--sight-level`: the hero's sight is brought down to level once it is placed, as a
    /// player brings it down with the mouse; the game takes it 24.4° up (docs/30).
    sight_level: bool,
    /// `--capture`: every unit of the player's clan that may capture is given Search and
    /// capture before `--ticks` play.
    capture: bool,
    /// `--wingmen`: the hero takes every neutral warbot with Enter from 12 m, one after the
    /// other, before `--ticks` play; `--tilde` then presses the tilde once `--ticks` have played.
    wingmen: bool,
    tilde: bool,
    /// `--outer N`: after `--ticks` play, C is pressed N times, half a second apart, so a
    /// screenshot shows the outer camera's Nth place (5 is back in the eye). The camera looks
    /// along the hero's own look, which starts 24.4° up: `--sight-level` brings the hero into
    /// the frame.
    outer: usize,
    /// `--zoom`: after `--ticks` (and `--outer`) play, Z is pressed and a quarter of a second
    /// plays, so a screenshot shows the view zoomed.
    zoom: bool,
    ticks: u32,
    hold: Vec<String>,
    /// `--press N` and `--release N`: the `--hold` keys go down after N of the `--ticks` (0 when
    /// not given) and come up after N.
    press: u32,
    release: Option<u32>,
    mouse: [f32; 2],
    /// `--panic WHERE`: a panic on purpose, to see what it leaves ([`crash::on_purpose`]).
    panic: Option<String>,
}

fn args(mut it: impl Iterator<Item = String>) -> Result<Args> {
    let mut out = Args {
        game: None,
        choose_game: false,
        mission: None,
        load: None,
        menu: None,
        cursor: None,
        wipe: None,
        keys: Vec::new(),
        fly: false,
        screenshot: None,
        size: (1280, 720),
        top_down: false,
        look: None,
        headless: false,
        silent: false,
        frames: None,
        trace: false,
        sway: false,
        capture_idle: false,
        fire_below: false,
        tap: Vec::new(),
        log: false,
        god_mode: false,
        level: None,
        stretch_hud: false,
        save_to_game: false,
        play_on: false,
        run_on: false,
        same_row: false,
        game_keys: false,
        all_missions: false,
        fullscreen: None,
        outcome: None,
        text: None,
        face: None,
        at: None,
        pod: None,
        drive: None,
        hq: false,
        take: None,
        designer: false,
        design: Vec::new(),
        skip_briefing: false,
        briefing_at: None,
        objectives: false,
        map: false,
        game_menu: false,
        help_screen: None,
        page: None,
        ghost: None,
        camera_yaw: None,
        build: None,
        upgrade: None,
        sight_level: false,
        capture: false,
        wingmen: false,
        tilde: false,
        outer: 0,
        zoom: false,
        ticks: 0,
        hold: Vec::new(),
        press: 0,
        release: None,
        mouse: [0.0; 2],
        panic: None,
    };
    while let Some(flag) = it.next() {
        let mut value = || it.next().with_context(|| format!("{flag} needs a value"));
        match flag.as_str() {
            "--game" => out.game = Some(PathBuf::from(value()?)),
            "--choose-game" => out.choose_game = true,
            "--mission" => out.mission = Some(value()?),
            "--load" => out.load = Some(value()?.parse().context("--load takes a slot's number")?),
            "--menu" => out.menu = Some(value()?),
            "--wipe" => out.wipe = Some(value()?.parse()?),
            "--keys" => {
                for key in value()?.split(',') {
                    let (at, name) = key.split_once(':').context("--keys is MS:KEY,…")?;
                    let key = menu::key(name).with_context(|| format!("--keys: no key {name}"))?;
                    out.keys.push((at.parse()?, key));
                }
            }
            "--cursor" => {
                let v: Vec<f32> = value()?.split(',').map(str::parse).collect::<Result<_, _>>()?;
                out.cursor = Some(v.try_into().map_err(|_| anyhow::anyhow!("--cursor takes X,Y"))?);
            }
            "--fly" => out.fly = true,
            "--screenshot" => out.screenshot = Some(PathBuf::from(value()?)),
            "--top-down" => out.top_down = true,
            "--headless" => out.headless = true,
            "--silent" => out.silent = true,
            "--frames" => {
                out.frames = Some(value()?.parse()?);
                out.silent = true;
            }
            "--trace" => out.trace = true,
            "--sway" => out.sway = true,
            "--capture-idle" => out.capture_idle = true,
            "--fire-below" => out.fire_below = true,
            "--tap" => {
                for tap in value()?.split(',') {
                    let (tick, scan) = tap.split_once(':').context("--tap is TICK:SCAN,…")?;
                    out.tap.push((tick.parse()?, scan.to_owned()));
                }
            }
            "--log" => out.log = true,
            "--god-mode" => out.god_mode = true,
            "--level" => {
                out.level = Some(match value()?.to_ascii_lowercase().as_str() {
                    "easy" => 0,
                    "medium" => 1,
                    "hard" => 2,
                    n => n.parse().context("--level is easy, medium, hard or 0 to 2")?,
                })
            }
            "--stretch-hud" => out.stretch_hud = true,
            "--save-to-game" => out.save_to_game = true,
            "--play-on" => out.play_on = true,
            "--run-on" => out.run_on = true,
            "--same-row" => out.same_row = true,
            "--game-keys" => out.game_keys = true,
            "--all-missions" => out.all_missions = true,
            "--fullscreen" => out.fullscreen = Some(true),
            "--windowed" => out.fullscreen = Some(false),
            "--outcome" => out.outcome = Some(value()? == "won"),
            "--text" => out.text = Some(value()?),
            "--skip-briefing" => out.skip_briefing = true,
            "--objectives" => out.objectives = true,
            "--map" => out.map = true,
            "--game-menu" => out.game_menu = true,
            "--help-screen" => {
                let pages = ["mission", "controls", "history"];
                let page = value()?;
                let at = pages.iter().position(|p| *p == page);
                out.help_screen = Some(at.context("--help-screen is mission, controls or history")?);
            }
            "--page" => out.page = Some(value()?.parse()?),
            "--camera-yaw" => out.camera_yaw = Some(value()?.parse()?),
            "--capture" => out.capture = true,
            "--wingmen" => out.wingmen = true,
            "--tilde" => out.tilde = true,
            "--outer" => out.outer = value()?.parse()?,
            "--zoom" => out.zoom = true,
            "--build" => {
                let v: Vec<f32> = value()?.split(',').map(str::parse).collect::<Result<_, _>>()?;
                out.build = v.get(..2).map(|v| [v[0], v[1]]);
            }
            "--upgrade" => out.upgrade = Some(value()?.to_ascii_lowercase()),
            "--sight-level" => out.sight_level = true,
            "--ghost" => {
                let v: Vec<f32> = value()?.split(',').map(str::parse).collect::<Result<_, _>>()?;
                out.ghost = v.get(..2).map(|v| [v[0], v[1]]);
            }
            "--briefing-at" => out.briefing_at = Some(value()?.parse()?),
            "--face" => {
                let v = value()?;
                let (name, distance) = v.split_once(',').context("--face is NAME,DISTANCE")?;
                out.face = Some((name.to_ascii_lowercase(), distance.parse()?));
            }
            "--at" => {
                let mut v: Vec<f32> = value()?.split(',').map(str::parse).collect::<Result<_, _>>()?;
                if v.len() == 3 {
                    v.push(10_000.0);
                }
                out.at = Some(v.try_into().map_err(|_| anyhow::anyhow!("--at takes X,Y,YAW or X,Y,YAW,Z"))?);
            }
            "--pod" => out.pod = Some(value()?.to_ascii_lowercase()),
            "--drive" => out.drive = Some(value()?),
            "--hq" => out.hq = true,
            "--take" => out.take = Some(value()?.to_ascii_lowercase()),
            "--designer" => out.designer = true,
            "--design" => out.design = value()?.split(',').map(str::to_owned).collect(),
            "--ticks" => out.ticks = value()?.parse()?,
            "--hold" => out.hold = value()?.split(',').map(str::to_owned).collect(),
            "--panic" => out.panic = Some(value()?),
            "--press" => out.press = value()?.parse()?,
            "--release" => out.release = Some(value()?.parse()?),
            "--mouse" => {
                let v: Vec<f32> = value()?.split(',').map(str::parse).collect::<Result<_, _>>()?;
                out.mouse = v.try_into().map_err(|_| anyhow::anyhow!("--mouse takes two numbers"))?;
            }
            "--look" => {
                let v: Vec<f32> = value()?.split(',').map(str::parse).collect::<Result<_, _>>()?;
                out.look = Some(v.try_into().map_err(|_| anyhow::anyhow!("--look takes six numbers"))?);
            }
            "--size" => {
                let v = value()?;
                let (w, h) = v.split_once('x').context("--size is WIDTHxHEIGHT")?;
                out.size = (w.parse()?, h.parse()?);
            }
            other => bail!("unknown argument {other}"),
        }
    }
    Ok(out)
}

impl Args {
    /// Whether a flag works the window in the player's place, where others of those that are
    /// [`Args::hands_off`] only set the scene for them.
    fn unattended(&self) -> bool {
        self.trace || !self.keys.is_empty() || !self.hold.is_empty() || self.mouse != [0.0; 2]
    }

    /// Whether the menus open: asked for, or with no mission named and nothing that needs one.
    fn opens_menus(&self) -> bool {
        self.menu.is_some()
            || self.mission.is_none()
                && !(self.fly
                    || self.headless
                    || self.screenshot.is_some()
                    || self.frames.is_some()
                    || self.places_hero())
    }

    /// Whether a flag says where the hero starts, what it is driving or what it does, which is
    /// said of one mission.
    fn places_hero(&self) -> bool {
        self.face.is_some()
            || self.at.is_some()
            || self.pod.is_some()
            || self.drive.is_some()
            || self.hq
            || self.take.is_some()
            || self.build.is_some()
            || self.upgrade.is_some()
            || self.capture
            || self.wingmen
            || self.ticks > 0
            || !self.hold.is_empty()
            || !self.tap.is_empty()
    }

    /// Whether the flags work the program, and nobody is at its window to read a dialog.
    fn hands_off(&self) -> bool {
        self.headless
            || self.screenshot.is_some()
            || self.frames.is_some()
            || self.trace
            || !self.keys.is_empty()
            || self.mouse != [0.0; 2]
            || self.places_hero()
    }

    /// The mission a command line that opens one opens.
    fn mission(&self) -> &str {
        self.mission.as_deref().unwrap_or(gamedir::MISSION_01)
    }
}

/// The screen the HUD's layout is drawn on, stretched with `--stretch-hud`.
fn hud_space(width: u32, height: u32, args: &Args) -> parkan_world::hud::Space {
    parkan_world::hud::Space {
        stretch: args.stretch_hud,
        ..parkan_world::hud::Space::new(width as f32, height as f32)
    }
}

fn start_camera(loaded: &scene::Loaded) -> FlyCamera {
    match loaded.hero {
        Some((position, heading)) => FlyCamera::behind(position, heading),
        None => FlyCamera { position: Vec3::new(0.0, 0.0, 50.0), yaw: 0.0, pitch: -0.3 },
    }
}

/// The whole map from straight above, north up, for comparing with
/// `openparkan heightmap`.
fn top_down(terrain: &Terrain, aspect: f32) -> glam::Mat4 {
    let (lo, hi) = terrain.land.bounds();
    let centre = Vec3::new((lo[0] + hi[0]) / 2.0, (lo[1] + hi[1]) / 2.0, hi[2] + 100.0);
    let half = ((hi[0] - lo[0]).max(hi[1] - lo[1]) / 2.0).max(1.0);
    let (hw, hh) = if aspect >= 1.0 { (half * aspect, half) } else { (half, half / aspect) };
    let depth = hi[2] - lo[2] + 200.0;
    // Near and far swapped: depth is reversed, so nearer is greater.
    let proj = glam::Mat4::orthographic_rh(-hw, hw, -hh, hh, depth, 0.0);
    proj * glam::Mat4::look_to_rh(centre, -Vec3::Z, Vec3::Y)
}

/// A key going down or up with no window: what the window's own handler does with it, less
/// the screens only a window draws. F7 keeps the play in `quick`, out of the player's slots, and
/// F8 puts it back. Command mode's keys act both ways; a digit is the wingman
/// selector's while it is open; the unit the player drives takes the key; and a press runs
/// the command its chord binds (`ui_other.man`), Enter's take and board among them.
fn feed(
    play: &mut scene::Play,
    keys: &Keys,
    held: &mut HashSet<String>,
    quick: &mut Option<scene::Play>,
    scan: &str,
    pressed: bool,
    aspect: f32,
) {
    use parkan_formats::controls;
    use parkan_world::play::Mode;

    let view = play.view_mode().commands();
    let bound = |held: &HashSet<String>| keys.command(scan, |m| held.contains(m), view).map(str::to_owned);
    // The quick save and load ask neither the mode nor the game menu.
    if pressed {
        match bound(held).as_deref() {
            Some(controls::CMD_QUICK_SAVE) => {
                if play.may_save() {
                    *quick = Some(play.clone());
                }
                return;
            }
            Some(controls::CMD_QUICK_LOAD) => {
                if let Some(save) = quick.as_ref().filter(|save| !save.training) {
                    *play = save.clone().resumed();
                    held.clear();
                }
                return;
            }
            _ => {}
        }
    }
    if view
        && let Some(command) = bound(held)
        && play.command_key(&command, pressed)
    {
        if pressed {
            held.insert(scan.to_owned());
        } else {
            held.remove(scan);
        }
        return;
    }
    let driving = matches!(play.mode(), Mode::OnFoot | Mode::Driving(_) | Mode::Manual(_));
    play.input_key(scan, pressed);
    if !pressed {
        held.remove(scan);
        return;
    }
    held.insert(scan.to_owned());
    let Some(command) = bound(held) else { return };
    let eye = play.own_eye();
    let view = parkan_world::play::View {
        eye: eye.position,
        look: eye.forward,
        view_proj: camera::first_person(&eye, aspect),
        shift: held.contains("SCAN_LSHIFT") || held.contains("SCAN_RSHIFT"),
    };
    match command.as_str() {
        controls::CMD_GAME_MENU => {
            play.game_menu();
        }
        // The pager, the objectives and the map are the window's own screens.
        controls::CMD_PAGER
        | controls::CMD_JAMES_MISSION_OBJ
        | controls::CMD_JAMES_SATELLITE_MAP
        | controls::CMD_INC_MAP_ALPHA
        | controls::CMD_DEC_MAP_ALPHA => {}
        _ if !driving => {}
        _ => {
            play.command(&command, &view);
        }
    }
}

/// Play the hero for `--ticks`, holding `--hold` and moving `--mouse`, from `--face`.
fn rehearse(play: &mut scene::Play, loaded: &scene::Loaded, args: &Args) {
    if let Some((name, distance)) = &args.face {
        let target = play.battle.objects.iter().position(|&o| {
            loaded
                .mission
                .objects
                .get(o)
                .is_some_and(|m| m.path.to_ascii_lowercase().ends_with(name.as_str()))
        });
        match target {
            Some(t) if play.stand_facing(t, *distance, 0.0) => {}
            _ => eprintln!("--face: no place {distance} from an object {name}"),
        }
    }
    if let Some(name) = &args.pod {
        let target = play.battle.objects.iter().position(|&o| {
            loaded
                .mission
                .objects
                .get(o)
                .is_some_and(|m| m.path.to_ascii_lowercase().ends_with(name.as_str()))
        });
        if !target.is_some_and(|t| play.stand_on_pod(t)) {
            eprintln!("--pod: no building {name} with a pod");
        }
    }
    if let Some([x, y, yaw, top]) = args.at
        && !play.stand_below(x, y, top, yaw)
    {
        eprintln!("--at: no ground at {x}, {y}");
    }
    if args.sight_level {
        let rig = &mut play.hero.robot.rig;
        if let Some(c) = rig.pitch {
            let level = rig.channels[c].initial;
            rig.values[c] = level;
            rig.aim[1] = if rig.upright { 1.0 - level } else { level };
        }
    }
    if let Some(path) = &args.drive {
        let at = play.hero.walker.body.position + Vec3::new(8.0, 0.0, 1.0);
        match play.spawn(&project_of(play, path), play.player_clan, at, play.hero.walker.body.yaw) {
            Some(t) => {
                play.tick(TICK_MS, [0.0; 2]);
                if !play.board(t) {
                    eprintln!("--drive: cannot board {path}");
                }
            }
            None => eprintln!("--drive: {path} is not a robot"),
        }
    }
    if args.hq && !take_hq(play) {
        eprintln!("--hq: no HQ unit the hero can take and board");
    }
    if let Some(name) = &args.take {
        let unit = play.robots.iter().map(|(t, _)| *t).find(|&t| {
            play.battle
                .objects
                .get(t)
                .and_then(|&o| loaded.mission.objects.get(o))
                .is_some_and(|o| o.path.to_ascii_lowercase().ends_with(name.as_str()))
        });
        if !unit.is_some_and(|t| play.telepresence(t, 0)) {
            eprintln!("--take: no unit ending in {name} can be taken over from a command view");
        }
    }
    if let Some([x, y]) = args.build {
        let builder = play.own_units_within(parkan_world::selection::BUILDERS).first().copied();
        let z = play.ground.below(x, y, 1.0e5).map_or(0.0, |h| h.point.z);
        let mine = parkan_sim::hq::BUILD_TYPES[0];
        if !builder.is_some_and(|b| play.order_build(b, mine, Vec3::new(x, y, z), 0.0)) {
            eprintln!("--build: no builder can build a mine at {x}, {y}");
        }
    }
    if let Some(name) = &args.upgrade
        && !order_upgrade(play, loaded, name)
    {
        eprintln!("--upgrade: no builder of the player's clan can upgrade a building {name}");
    }
    if args.wingmen && !take_neutrals(play) {
        eprintln!("--wingmen: no neutral warbot the hero can take");
    }
    if args.capture {
        let capturers: Vec<usize> = play
            .own_units_within(parkan_world::selection::BATTLE_UNITS | parkan_world::selection::BUILDERS)
            .into_iter()
            .filter(|&t| matches!(play.record_class(t), 1 | 2))
            .collect();
        if capturers.is_empty() {
            eprintln!("--capture: no unit of the player's clan may capture");
        }
        play.commander.units = capturers;
        play.hq_command(2);
    }
    let mut kills = Vec::new();
    let mut chronicle = (args.headless && args.log).then(|| chronicle::Chronicle::open(play));
    let keys = play.assembly.keys.clone();
    let aspect = args.size.0 as f32 / args.size.1.max(1) as f32;
    let mut held: HashSet<String> = HashSet::new();
    let mut quick = None;
    for tick in 0..args.ticks {
        if tick == args.press {
            for key in &args.hold {
                feed(play, &keys, &mut held, &mut quick, key, true, aspect);
            }
        }
        if args.release == Some(tick) {
            for key in &args.hold {
                feed(play, &keys, &mut held, &mut quick, key, false, aspect);
            }
        }
        for (at, key) in &args.tap {
            if tick == *at {
                feed(play, &keys, &mut held, &mut quick, key, true, aspect);
            } else if tick == at + 2 {
                feed(play, &keys, &mut held, &mut quick, key, false, aspect);
            }
        }
        // Nothing is rendered here, so this run's fixed tick stands in for the frame the
        // game runs the input update on (docs/24); command mode's
        // camera once a tick on the hero's clock.
        play.update_input();
        play.command_frame(play.hero.time_ms / 1000.0, parkan_world::command::Edges::default());
        for e in play.tick(TICK_MS, args.mouse) {
            if let parkan_sim::combat::Event::Killed { target } = e
                && let Some(&object) = play.battle.objects.get(target)
            {
                kills.push(object);
            }
        }
        if !args.headless {
            // A picture's ticks stand for the frames the window would have drawn through the
            // hero's eye: the effects those frames drew fall and turn by them (docs/11, "Type 10
            // is a lump of geometry").
            let eye = play.eye();
            let drawn = play.effects_drawn(eye.position, camera::first_person(&eye, aspect), None, |_| false);
            play.fx.drawn(play.hero.time_ms, &drawn);
        }
        if args.headless {
            // With no window, what the game says is printed.
            for say in std::mem::take(&mut play.says) {
                if let parkan_world::progress::Say::Text(_, text) = say {
                    match chronicle {
                        Some(_) => println!("t {:7.1}  says   {text}", play.hero.time_ms / 1000.0),
                        None => println!("  says: {text}"),
                    }
                }
            }
            match &mut chronicle {
                Some(c) => c.step(play),
                None if (tick + 1) % 60 == 0 => report(play),
                None => {}
            }
        }
    }
    if args.headless && !kills.is_empty() {
        println!("killed mission objects {kills:?}");
    }
    // Keys pressed as the game runs them, each move played out.
    let press = |play: &mut scene::Play, command: &str, ticks: usize| {
        let eye = play.own_eye();
        let view = parkan_world::play::View {
            eye: eye.position,
            look: eye.forward,
            view_proj: glam::Mat4::IDENTITY,
            shift: false,
        };
        play.command(command, &view);
        for _ in 0..ticks {
            play.update_input();
            play.tick(TICK_MS, args.mouse);
        }
    };
    for _ in 0..args.outer {
        press(play, parkan_formats::controls::CMD_JAMES_OUTER_CAMERA, 30);
    }
    if args.zoom {
        press(play, parkan_formats::controls::CMD_JAMES_ZOOM_MODE, 15);
    }
    if args.tilde {
        press(play, parkan_formats::controls::CMD_JAMES_WINGMAN_MENU, 0);
    }
}

/// The builder `--upgrade` makes where the player's clan has none: C03 M01's, on the M-31
/// track chassis.
const UPGRADER: &str = "UNITS\\UNITS\\BUILDER\\31bmtrk1.dat";

/// A unit of the design at `path`, as `--drive` and `--upgrade` make one: its Type from the
/// file's second word.
fn project_of(play: &scene::Play, path: &str) -> parkan_world::factory::Project {
    let data =
        parkan_formats::gamedir::resolve(&play.assembly.game, path).and_then(|p| std::fs::read(p).ok());
    let type_word = data
        .as_ref()
        .and_then(|d| d.get(4..8))
        .map_or(0, |b| u32::from_le_bytes(b.try_into().unwrap_or([0; 4])));
    parkan_world::factory::Project {
        path: path.to_owned(),
        name: String::new(),
        type_word,
        chassis_size: 4,
        ore: 0.0,
        power: 0.0,
        lines: Vec::new(),
        sphere: None,
    }
}

/// `--upgrade NAME`: the player's first builder, or one made 8 m beside the hero, is given
/// `ORDER_ROBOT_UPGRADE` on the player's building whose path ends in NAME, replacing its list,
/// as the commander's Upgrade row gives it (docs/32, "Upgrading a building").
fn order_upgrade(play: &mut scene::Play, loaded: &scene::Loaded, name: &str) -> bool {
    let building = play.battle.objects.iter().position(|&o| {
        loaded.mission.objects.get(o).is_some_and(|m| m.path.to_ascii_lowercase().ends_with(name))
    });
    let Some(building) = building.filter(|&b| play.units[b].clan == Some(play.player_clan)) else {
        return false;
    };
    let builder = match play.own_units_within(parkan_world::selection::BUILDERS).first() {
        Some(&b) => Some(b),
        None => {
            let at = play.hero.walker.body.position + Vec3::new(8.0, 0.0, 1.0);
            play.spawn(&project_of(play, UPGRADER), play.player_clan, at, play.hero.walker.body.yaw)
        }
    };
    let Some(builder) = builder else { return false };
    let order = parkan_sim::orders::Order {
        code: parkan_sim::orders::UPGRADE,
        parameter: play.units[building].type_word as i32,
        target: parkan_sim::orders::Target::LogicId(play.units[building].logical_id),
    };
    let Some((_, robot)) = play.robots.iter_mut().find(|(t, _)| *t == builder) else { return false };
    robot.order = Some(order);
    robot.behaviour.insert_order(&order, parkan_sim::orders::INSERT_REPLACE)
}

/// `--wingmen`: the hero stands 12 m from each neutral warbot in turn, targets it and presses
/// Enter, which captures it (docs/27); whether any was taken.
fn take_neutrals(play: &mut scene::Play) -> bool {
    let neutral: Vec<usize> = play
        .robots
        .iter()
        .map(|(t, _)| *t)
        .filter(|&t| play.units.get(t).is_some_and(|u| u.clan.is_some() && !play.thinks(u.clan)))
        .collect();
    let mut taken = false;
    for bot in neutral {
        if !play.stand_facing(bot, 12.0, 3.5) {
            continue;
        }
        play.tick(TICK_MS, [0.0; 2]);
        for _ in 0..=play.targets.listed.len() {
            if play.targets.current == Some(bot) {
                break;
            }
            play.targets.select_next();
        }
        taken |= play.targets.current == Some(bot) && play.enter();
    }
    taken
}

/// `--hq`: the hero stands 12 m from the first HQ unit, targets it and presses Enter, which
/// takes and boards it, then Enter again for its command view (docs/40, mode 3).
fn take_hq(play: &mut scene::Play) -> bool {
    let Some(hq) = (0..play.units.len()).find(|&t| play.is_hq(t)) else { return false };
    if !play.stand_facing(hq, 12.0, 0.0) {
        return false;
    }
    play.tick(TICK_MS, [0.0; 2]);
    for _ in 0..=play.targets.listed.len() {
        if play.targets.current == Some(hq) {
            break;
        }
        play.targets.select_next();
    }
    for _ in 0..2 {
        let eye = play.eye();
        let view = parkan_world::play::View {
            eye: eye.position,
            look: eye.forward,
            view_proj: glam::Mat4::IDENTITY,
            shift: false,
        };
        play.command(parkan_formats::controls::CMD_ENTER_STATE, &view);
    }
    play.mode() == parkan_world::play::Mode::HqCommand(hq)
}

fn report(play: &scene::Play) {
    let h = &play.hero;
    let b = &h.walker.body;
    let eye = h.eye();
    println!(
        "t {:6.2} s  at ({:.2}, {:.2}, {:.2})  speed {:5.2} m/s  heading {:+.3}  state {:3}  look ({:+.3}, {:+.3}, {:+.3})  rounds {}  targets alive {}  target {:?}  objectives {:?}",
        h.time_ms / 1000.0,
        b.position.x,
        b.position.y,
        b.position.z,
        Vec3::from_array(b.velocity).length(),
        b.heading(),
        h.walker.machine.current,
        eye.forward.x,
        eye.forward.y,
        eye.forward.z,
        play.battle.combat.rounds.len(),
        play.battle
            .combat
            .targets
            .iter()
            .filter(|t| t.alive && t.parts.iter().any(|p| p.life.is_some()))
            .count(),
        play.targets.current.map(|t| play.battle.objects[t]),
        play.progression.as_ref().map(|p| p.progress.objectives.iter().map(|o| o.state).collect::<Vec<_>>()),
    ); // The unit the player drives, where it is not the hero on foot.
    if let parkan_world::play::Mode::Driving(t) | parkan_world::play::Mode::Manual(t) = play.mode()
        && let Some((_, robot)) = play.robots.iter().chain(&play.emplacements).find(|(rt, _)| *rt == t)
    {
        let b = &robot.walker.body;
        println!(
            "           driving object {} at ({:.2}, {:.2}, {:.2})  speed {:5.2} m/s  heading {:+.3}",
            play.battle.objects[t],
            b.position.x,
            b.position.y,
            b.position.z,
            Vec3::from_array(b.velocity).length(),
            b.heading(),
        );
    }
}

fn screenshot(
    loaded: &scene::Loaded,
    game: &Path,
    args: &Args,
    save: Option<&parkan_world::save::Save>,
    out: &Path,
) -> Result<()> {
    let (width, height) = args.size;
    let gpu = pollster::block_on(Gpu::headless())?;
    let mut world = scene::world(game, loaded, &mut |_| {})?;
    let mut play = if args.fly || args.top_down { None } else { saves::open(game, loaded, args, save)? };
    let mut view = None;
    let mut briefing = None;
    if let Some(p) = play.as_mut() {
        view = Some(scene::own_view(&mut world.objects, &mut world.store, p)?);
        p.draw_rounds(&mut world.store, &mut world.objects)?;
        if let Some(at) = args.briefing_at {
            // The briefing played to `at` a frame a tick, the world paused under it.
            let mut b = parkan_world::briefing::Briefing::open(game, &loaded.dir)?
                .context("--briefing-at: the mission has no briefing")?;
            b.subtitles = prefs::picture(game).subtitles;
            p.paused = true;
            let mut t = 0.0;
            while t <= at && !b.finished() {
                b.frame(t);
                p.tick(TICK_MS, [0.0; 2]);
                t += TICK_MS / 1000.0;
            }
            briefing = Some(b);
        } else {
            rehearse(p, loaded, args);
            if let Some(yaw) = args.camera_yaw {
                p.command.yaw = yaw;
            }
        }
        if let (Some(outcome), Some(progression)) = (args.outcome, p.progression.as_mut()) {
            progression.progress.outcome = Some(outcome);
        }
    }
    // What the rehearsal made, and a boarded bot's cockpit, are drawn too.
    if let (Some(p), Some(v)) = (play.as_mut(), view.as_mut())
        && scene::add_targets(&mut world.objects, &mut world.store, v, p)?
    {
        p.draw_rounds(&mut world.store, &mut world.objects)?;
    }
    // And the landscape is drawn cut under every building it put in the ground.
    if let Some(p) = play.as_ref() {
        world.terrain.catch_up(p.ground.cuts(), &mut world.store)?;
    }
    let mut renderer = Renderer::new(&gpu.device, parkan_render::CAPTURE_FORMAT);
    renderer.set_reflections(prefs::picture(game).reflections);
    renderer.set_world(
        &gpu.device,
        &gpu.queue,
        &world.store.textures,
        Some(&world.terrain),
        Some(&world.objects),
    );
    if let Some(p) = play.as_ref() {
        renderer.set_sprite_looks(&gpu.device, &scene::sprite_looks(p));
    }
    if world.atmosphere.is_some() {
        renderer.set_dome(&gpu.device, &parkan_sim::sky::dome(), &parkan_sim::sky::dome_indices());
    }
    let aspect = width as f32 / height as f32;
    let view_proj = if args.top_down {
        top_down(&world.terrain, aspect)
    } else if let Some([x, y, z, tx, ty, tz]) = args.look {
        let (eye, target) = (Vec3::new(x, y, z), Vec3::new(tx, ty, tz));
        glam::Mat4::perspective_infinite_reverse_rh(
            camera::DEBUG_FOV_Y_DEGREES.to_radians(),
            aspect,
            camera::NEAR,
        ) * glam::Mat4::look_at_rh(eye, target, Vec3::Z)
    } else if let Some(b) = &briefing {
        camera::first_person(&b.eye(), aspect)
    } else if let Some(p) = &play {
        camera::first_person(&p.eye(), aspect)
    } else {
        start_camera(loaded).view_proj(aspect)
    };
    // Where the fog is measured from and the flare gate looks along: the camera drawn, and
    // the field of view a portal quad's fade is scaled by.
    let (eye, forward, up, field, far, seconds) = match (&play, args.look) {
        (_, Some([x, y, z, tx, ty, tz])) => {
            let (eye, target) = (Vec3::new(x, y, z), Vec3::new(tx, ty, tz));
            (
                eye,
                (target - eye).normalize_or(Vec3::Y),
                Vec3::Z,
                camera::debug_field(aspect),
                camera::FAR,
                play.as_ref().map_or(0.0, |p| p.hero.time_ms / 1000.0),
            )
        }
        (Some(p), None) => {
            let e = briefing.as_ref().map_or_else(|| p.eye(), |b| b.eye());
            (e.position, e.forward, e.up, e.fov_x, e.far, p.hero.time_ms / 1000.0)
        }
        (None, None) => {
            let c = start_camera(loaded);
            (c.position, c.forward(), Vec3::Z, camera::debug_field(aspect), camera::FAR, 0.0)
        }
    };
    // The camera's infrared is the view's flag `0x20`, which the hero's N turns; the briefing
    // runs before any input does.
    let infrared = briefing.is_none() && play.as_ref().is_some_and(|p| p.infrared());
    let line_clear = scene::sun_line_clear(&world, play.as_ref(), seconds, eye, far);
    renderer.set_field(field);
    if let Some((lighting, colours)) =
        scene::lighting(&world, seconds, eye, forward, field, infrared, line_clear)
    {
        renderer.set_lighting(lighting);
        renderer.set_dome_colours(colours);
        renderer.set_sky_layers(scene::sky_layers(&world, seconds));
        renderer.set_body_sprites(&gpu.device, scene::body_sprites(&world, seconds, infrared));
        renderer.set_flare(&gpu.device, scene::flare(&world, seconds, infrared, line_clear));
    }
    if let Some(p) = play.as_mut() {
        // The weather as a frame drawn a tick before left it, so a raindrop has the length the
        // window's frames give it.
        let weather = parkan_sim::weather::View::new(eye, forward, up, field, (width as f32, height as f32));
        let before = p.hero.time_ms - TICK_MS;
        if let Some(w) = p.weather.as_mut() {
            w.specks(before, &weather);
        }
        // A camera in a building's room is not handed the weather's pass (docs/10, "The
        // weather").
        let weather = (!args.top_down && !p.in_a_room(eye)).then_some(&weather);
        // The effects' levels are cut from their size in this picture's own pixels (docs/11,
        // "An instance's level").
        p.lens = parkan_sim::effects::Lens::new(width as f32, field);
        // A picture stands for a frame whose frame before looked the same way: its mirror is
        // drawn where this one meets a liquid's face (docs/03-terrain.md, "When it draws").
        let due = scene::meets_liquid(&world, eye, view_proj, field);
        renderer.set_mirror_due(due);
        let mirror = scene::mirror(&world, renderer.reflections() && due, eye, field, (width, height));
        scene::sync(
            &mut renderer,
            &gpu.device,
            &gpu.queue,
            p,
            &world.objects,
            view_proj,
            eye,
            weather,
            view.as_ref(),
            mirror.as_ref(),
        );
        if let Some(v) = &view {
            let outside = briefing.is_some() || p.view_mode().shows_cursor() || p.outer_shows();
            let cells = (!args.top_down).then_some((eye, field, briefing.is_none() && p.camera_on_a_unit()));
            scene::place_own_view(&mut renderer, &gpu.queue, v, p, outside, cells);
        }
        scene::panel_fonts(&mut renderer, &gpu.device, &gpu.queue, game);
        let outcome =
            scene::draw_outcome(&mut renderer, &gpu.device, &gpu.queue, p, hud_space(width, height, args));
        if let Some(b) = &briefing {
            scene::draw_briefing(&mut renderer, &gpu.device, &gpu.queue, b, hud_space(width, height, args));
        }
        match scene::hud(&mut renderer, &gpu.device, &gpu.queue, game, &loaded.dir, p, args) {
            Ok(mut hud) => {
                if args.objectives {
                    hud.cockpit.objectives.open_at_start();
                }
                hud.cockpit.map.open = args.map;
                if let Some(page) = args.help_screen
                    && p.game_menu()
                {
                    hud.cockpit.help.open_on(page);
                }
                if args.game_menu && p.game_menu() {
                    let space = hud_space(width, height, args);
                    let resume = space.pixel([300.0, 220.0], parkan_world::hud::Pin::CENTRE);
                    hud.cockpit.commander.cursor =
                        Some(space.layout(resume, parkan_world::hud::Pin::TOP_LEFT));
                }
                if let Some(page) = args.page {
                    hud.cockpit.update(p, p.hero.time_ms);
                    hud.cockpit.commander.turn(p, page, p.hero.time_ms);
                }
                if let Some([x, y]) = args.ghost
                    && let Some(&builder) = p.own_units_within(parkan_world::selection::BUILDERS).first()
                {
                    p.select_unit_alone(builder);
                    p.open_pick(parkan_sim::hq::Act::Build(parkan_sim::hq::BUILD_TYPES[0]));
                    let z = p.ground.below(x, y, 1.0e5).map_or(0.0, |h| h.point.z);
                    let eye = p.eye().position;
                    let direction = (Vec3::new(x, y, z) - eye).normalize();
                    p.update_ghost(parkan_world::pick::Aim::Ray { eye, direction });
                    hud.cockpit.commander.cursor_state = 8;
                }
                if (args.designer || !args.design.is_empty())
                    && let Some(t) = p.factories.first().map(|f| f.target)
                {
                    if p.mode() == parkan_world::play::Mode::OnFoot {
                        p.modes.push(parkan_world::play::Mode::Factory(t));
                    }
                    let cockpit = &mut hud.cockpit;
                    // A screenshot's saves stay in memory, out of every folder.
                    cockpit.designer.saves = None;
                    match cockpit.designer.open(p, t, &cockpit.strings) {
                        Ok(()) => {
                            for part in &args.design {
                                // `accept`, `save` and `load` click their buttons; `type=TEXT`
                                // types into the name field, `\r` for Enter.
                                let button = match part.as_str() {
                                    "accept" => Some([213.0, 462.0]),
                                    "save" => Some([290.0, 462.0]),
                                    "load" => Some([320.0, 462.0]),
                                    _ => None,
                                };
                                if let Some(at) = button {
                                    cockpit.designer.click(p, at, &cockpit.strings);
                                    continue;
                                }
                                if let Some(text) = part.strip_prefix("type=") {
                                    for c in text.replace("\\r", "\r").chars() {
                                        cockpit.designer.key(c, &hud.font);
                                    }
                                    continue;
                                }
                                let Some(s) = cockpit.designer.session.as_mut() else { break };
                                if !s.fit_part(part, &mut p.assembly, &cockpit.strings) {
                                    eprintln!("--design: {part} does not fit");
                                }
                            }
                        }
                        Err(e) => eprintln!("--designer: {e:#}"),
                    }
                }
                // What the game said during the rehearsal: the newest line is in the box.
                let now = p.hero.time_ms;
                for say in std::mem::take(&mut p.says) {
                    if let parkan_world::progress::Say::Text(sender, text) = say {
                        hud.cockpit.say(sender, text, now);
                    }
                }
                // The HUD's model views are cameras of their own, and the infrared is the scene
                // camera's flag alone: it is cleared before anything else is drawn
                // (`Terrain.dll:0x1008481a`).
                let lighting =
                    scene::lighting(&world, seconds, eye, forward, field, false, line_clear).map(|l| l.0);
                if let Some(v) = &view {
                    scene::draw_hud(
                        &mut renderer,
                        &gpu.device,
                        &gpu.queue,
                        &mut hud,
                        p,
                        v,
                        (width, height),
                        view_proj,
                        lighting,
                        !outcome && briefing.is_none(),
                    );
                }
            }
            Err(e) => fault!("no cockpit HUD: {e:#}"),
        }
    }
    if let Some(text) = &args.text {
        use parkan_world::text::{Align, GameFont, TextRun};
        renderer.set_font(&gpu.device, &gpu.queue, GameFont::open(game)?);
        let run = TextRun {
            align: Align::Centre,
            wrap: Some(width as f32 * 0.6),
            ..TextRun::new(text, [0.0, 0.8])
        };
        renderer.set_text(&gpu.device, &gpu.queue, &[run]);
    }
    let pixels = parkan_render::capture(&gpu, &mut renderer, (width, height), view_proj)?;
    write_png(out, (width, height), &pixels)
}

fn write_png(out: &Path, (width, height): (u32, u32), pixels: &[u8]) -> Result<()> {
    let file = std::io::BufWriter::new(std::fs::File::create(out)?);
    let mut encoder = png::Encoder::new(file, width, height);
    encoder.set_color(png::ColorType::Rgba);
    encoder.set_depth(png::BitDepth::Eight);
    encoder.write_header()?.write_image_data(pixels)?;
    println!("wrote {}", out.display());
    Ok(())
}

/// A `--screenshot` of the menus: the screen `--menu` names, its controls as the recording's
/// stand with `--cursor` on one, `--wipe` into going black.
fn menu_screenshot(game: &Path, args: &Args, out: &Path) -> Result<()> {
    use parkan_world::shell::loading::{Loading, Step};
    let name = args.menu.as_deref().unwrap_or("main");
    let (screen, loading) = menu::screen(name).with_context(|| format!("--menu: no screen {name}"))?;
    let gpu = pollster::block_on(Gpu::headless())?;
    let video = parkan_world::shell::Video {
        adapter: gpu.adapter.get_info().name,
        size: args.size,
        sizes: window::SIZES.to_vec(),
        picture: parkan_world::shell::Picture { window: args.size, ..prefs::picture(game) },
    };
    // The wipe that closes from the bottom left, as the recording's does.
    const FROM_TOP_RIGHT: usize = 5;
    let settings = prefs::load(game);
    let mut wins = prefs::wins(prefs::dispatcher(game, args.save_to_game).as_deref());
    wins.all |= args.all_missions;
    let mut menu =
        menu::Menu::open(game, settings, video, wins, None, args.stretch_hud, FROM_TOP_RIGHT, false)?;
    let mut renderer = menu.renderer(&gpu, parkan_render::CAPTURE_FORMAT);
    if loading {
        // As it is half way.
        let mut at = Loading::new(menu.shell.strings());
        for step in Step::ALL.into_iter().take(Step::ALL.len() / 2) {
            at.done(step, menu.shell.strings());
        }
        menu.draw_loading(&mut renderer, &gpu, args.size, &at);
    } else {
        let long_after = 60_000.0;
        menu.shell.frame(long_after);
        if !args.game_keys {
            menu.open_controls();
        }
        menu.shell.set_slots(saves::Slots::players().listed(game));
        menu.shell.go(screen);
        for &(_, key) in &args.keys {
            if let menu::Pressed::Key(key) = key {
                menu.key(key);
            }
        }
        menu.cursor = args.cursor.map(|at| menu.fit(args.size).pixel(at));
        if let Some(at) = args.cursor {
            menu.shell.cursor(at);
        }
        if let Some(wipe) = args.wipe {
            menu.shell.close();
            menu.shell.frame(long_after + wipe);
        }
        menu.draw(&mut renderer, &gpu, args.size);
    }
    let pixels = parkan_render::capture(&gpu, &mut renderer, args.size, glam::Mat4::IDENTITY)?;
    write_png(out, args.size, &pixels)
}

struct Running {
    /// The window and its surface, or the picture drawn in their place.
    window: Option<Arc<Window>>,
    surface: Option<wgpu::Surface<'static>>,
    picture: Option<wgpu::TextureView>,
    config: wgpu::SurfaceConfiguration,
    gpu: Gpu,
    renderer: Renderer,
    health: health::Health,
    desk: window::Desk,
    /// How long the last frame waited for the screen to take it.
    waited: std::time::Duration,
}

impl Running {
    /// The window, and a renderer with nothing to draw yet.
    fn open(event_loop: &ActiveEventLoop, title: &str, opening: &window::Opening) -> Result<Running> {
        let (window, desk) = opening.open(event_loop, title)?;
        let instance = wgpu::Instance::new(wgpu::InstanceDescriptor::new_without_display_handle());
        let surface = instance.create_surface(window.clone())?;
        let gpu = pollster::block_on(Gpu::new(instance, Some(&surface)))?;
        let health = health::Health::of(&gpu.device);
        let size = window.inner_size();
        let mut config = surface
            .get_default_config(&gpu.adapter, size.width.max(1), size.height.max(1))
            .context("the surface does not suit the adapter")?;
        let caps = surface.get_capabilities(&gpu.adapter);
        if let Some(srgb) = caps.formats.iter().copied().find(wgpu::TextureFormat::is_srgb) {
            config.format = srgb;
        }
        // Everything draws into the frame read without sRGB decoding.
        config.view_formats = vec![config.format.remove_srgb_suffix()];
        // A frame for each the screen shows, which is also what holds the next one back.
        config.present_mode = wgpu::PresentMode::Fifo;
        surface.configure(&gpu.device, &config);
        note!("{}", about::graphics(&gpu.adapter.get_info()));
        let mode = if desk.fullscreen() { "fullscreen" } else { "a window" };
        note!("{mode}: {} x {}, at {} times the size", config.width, config.height, window.scale_factor());
        let renderer = Renderer::new(&gpu.device, config.format);
        let (window, surface) = (Some(window), Some(surface));
        Ok(Running {
            window,
            surface,
            picture: None,
            config,
            gpu,
            renderer,
            health,
            desk,
            waited: Default::default(),
        })
    }

    fn size(&self) -> (u32, u32) {
        (self.config.width, self.config.height)
    }

    fn resize(&mut self, size: winit::dpi::PhysicalSize<u32>) {
        self.config.width = size.width.max(1);
        self.config.height = size.height.max(1);
        if let Some(surface) = &self.surface {
            surface.configure(&self.gpu.device, &self.config);
        }
    }

    /// Draw what the renderer has been given and show it.
    fn show(&mut self, view_proj: glam::Mat4) {
        use wgpu::CurrentSurfaceTexture::{Suboptimal, Success};
        let size = self.size();
        if let Some(picture) = &self.picture {
            return self.renderer.draw(&self.gpu.device, &self.gpu.queue, picture, size, view_proj);
        }
        let Some(surface) = self.surface.as_ref().filter(|_| self.desk.seen()) else {
            return self.health.unasked();
        };
        let asked = Instant::now();
        let frame = surface.get_current_texture();
        self.waited = asked.elapsed();
        let frame = match frame {
            Success(frame) | Suboptimal(frame) => {
                self.health.frame();
                frame
            }
            none => {
                // One that has been left owes nobody a frame, whatever covers it.
                if self.health.no_frame(&none, !self.desk.left()) == health::Cure::Configure {
                    surface.configure(&self.gpu.device, &self.config);
                }
                return;
            }
        };
        // The whole frame is written through the view that reads the target without sRGB
        // encoding: the stored values the game's device writes (docs/10, "The frame holds what
        // the files hold").
        let display = frame.texture.create_view(&wgpu::TextureViewDescriptor {
            format: Some(self.renderer.display_format()),
            ..Default::default()
        });
        self.renderer.draw(&self.gpu.device, &self.gpu.queue, &display, size, view_proj);
        self.gpu.queue.present(frame);
    }
}

struct App {
    loaded: scene::Loaded,
    world: scene::World,
    /// The hero's cockpit, or `None` to fly.
    play: Option<scene::Play>,
    /// What the hero's own view draws of it.
    view: Option<scene::OwnView>,
    camera: FlyCamera,
    running: Option<Running>,
    /// The mission has been left: the program closes, or goes back to its menus.
    leave: bool,
    /// The mission is its briefing and nothing more.
    briefing_alone: bool,
    held: HashSet<KeyCode>,
    looking: bool,
    grabbed: bool,
    /// Mouse counts since the last tick.
    counts: [f32; 2],
    /// `--mouse`: counts added every tick.
    mouse: [f32; 2],
    trace: bool,
    last: Instant,
    /// Real time not yet simulated, ms.
    owed: f64,
    audio: Option<audio::Audio>,
    /// The CD's music, as `iron3d.dll`'s CD player drives it (docs/34, "Music").
    cd: Option<parkan_world::music::CdPlayer>,
    /// The mission's ambient variations and when the next one is due (docs/34, "Ambient
    /// sound").
    ambience: Option<parkan_world::resources::Ambience>,
    started: Instant,
    game: PathBuf,
    /// The keys the mission is played with, and the scan names held down.
    keys: Keys,
    scans: HashSet<&'static str>,
    /// The cockpit's HUD, once the window has a renderer to load it into.
    hud: Option<scene::Hud>,
    /// What the window was opened with, for a restart.
    args: Args,
    /// The mission's briefing while it plays, and when its first frame was drawn.
    briefing: Option<parkan_world::briefing::Briefing>,
    briefing_clock: Option<Instant>,
    /// Where the cursor is in the window, in pixels, and whether it is over the window.
    cursor: [f32; 2],
    cursor_in: bool,
    wheel: keyboard::Wheel,
    /// Cmd is down: the keys pressed now are a system shortcut's.
    shortcut: bool,
    /// In command mode: when the left button went down and where, for a band, and whether the
    /// system's cursor is hidden for the software one.
    left_down: Option<(Instant, [f32; 2])>,
    cursor_hidden: bool,
    /// Since when another window has had the keyboard, the mission standing still for it; the
    /// camera the last frame was drawn through; and when this window had it back.
    away: Option<Instant>,
    view_proj: Option<glam::Mat4>,
    back: Option<Instant>,
    /// Whether the last frame met a liquid's face, so this one draws the water's mirror
    /// (docs/03-terrain.md, "When it draws"); the shade's is clear as it is made.
    liquid_met: bool,
    /// The mission's directory, relative to the install, and the slots it is saved into.
    mission: String,
    slots: saves::Slots,
    /// The slot F8 wants loaded, which the program sees to; and whether the mission is left for
    /// the menus' *Load game*.
    wants: Option<usize>,
    to_load: bool,
    /// What the game had said as the save it was loaded from was made, for the cockpit to have.
    resumed: Option<parkan_world::save::Said>,
    /// The mode stack's front at the last frame: a move into a command view drops the press
    /// held down (the transitions' clearing of `0x1010bf7c`–`0x1010bf80`, docs/40).
    last_mode: Option<parkan_world::play::Mode>,
}

/// The mission's briefing, unless `--skip-briefing` or `--fly`; a play has its world paused
/// while one runs.
fn open_briefing(
    game: &Path,
    loaded: &scene::Loaded,
    args: &Args,
    play: Option<&mut scene::Play>,
) -> Option<parkan_world::briefing::Briefing> {
    let play = play?;
    if args.skip_briefing {
        return None;
    }
    let mut briefing = parkan_world::briefing::Briefing::open(game, &loaded.dir)
        .map_err(|e| fault!("no briefing: {e:#}"))
        .ok()
        .flatten()?;
    briefing.subtitles = prefs::picture(game).subtitles;
    play.paused = true;
    Some(briefing)
}

/// The sound device, unless `--silent`.
fn open_audio(game: &Path, args: &Args) -> Option<audio::Audio> {
    if args.silent { None } else { audio::Audio::open(game) }
}

/// A CD player over the install's tracks, `rand()` seeded from the clock as the shell's
/// `srand(timeGetTime())` seeds it (`iron3d.dll:0x1000798f`).
fn cd_player(game: &Path) -> parkan_world::music::CdPlayer {
    let mut cd = parkan_world::music::CdPlayer::open(game, clock_seed());
    cd.enabled = prefs::load(game).play_music;
    cd
}

/// The clock, as a seed.
fn clock_seed() -> u32 {
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_millis() as u32)
}

/// A briefing's start stops the CD and plays its `cd_track`, looping (`iron3d.dll:0x10031431`,
/// `0x10031500`).
fn briefing_music(
    cd: &mut Option<parkan_world::music::CdPlayer>,
    audio: &mut Option<audio::Audio>,
    loaded: &scene::Loaded,
    now_ms: f64,
) {
    let Some(cd) = cd.as_mut() else { return };
    let mut commands = vec![cd.stop()];
    commands.extend(parkan_world::music::briefing_track(&loaded.dir).and_then(|t| cd.play(t, true)));
    for command in commands {
        let length = audio.as_mut().and_then(|a| a.cd(&command));
        if matches!(command, parkan_world::music::Cd::Play { .. }) {
            cd.started(now_ms, length.unwrap_or(0.0));
        }
    }
}

/// The mission's theme, looping (docs/34, "Ambient sound").
fn theme(audio: &mut Option<audio::Audio>, game: &Path, loaded: &scene::Loaded) {
    if let Some(a) = audio.as_mut()
        && let Ok(ambient) = parkan_world::resources::ambient(game, &loaded.dir)
        && let Some(theme) = ambient.theme
    {
        a.theme(&theme);
    }
}

/// The mission's ambient variations, due from its first frame on (docs/34, "Ambient
/// sound"). The names are gathered in the mission's set-up, before any briefing
/// (`iron3d.dll:0x1005f650`).
fn ambience(game: &Path, loaded: &scene::Loaded) -> Option<parkan_world::resources::Ambience> {
    let ambient = parkan_world::resources::ambient(game, &loaded.dir).ok()?;
    // The wait is drawn from the same CRT `rand()` the CD's track picker uses, seeded once
    // from `timeGetTime()` (`iron3d.dll:0x1000798f`).
    // STAND-IN: docs/34-progression.md#ambient-sound--read-and-measured -- the picker's own two
    // words start from the processor's clock (`iron3d.dll:0x10061ea0`), so no two runs of the
    // game draw alike: 0xace1 and 0x1234.
    Some(parkan_world::resources::Ambience::new(ambient, clock_seed(), (0xace1, 0x1234)))
}

impl App {
    /// The mission at `mission`, read and set up, with `audio` to hear it through if that is
    /// open already; each step of the loading screen's is told as it is done.
    fn load(
        game: &Path,
        args: &Args,
        mission: &str,
        audio: Option<audio::Audio>,
        tell: &mut dyn FnMut(Step),
    ) -> Result<App> {
        let level = args.level.map_or("of Iron_3D.ini", |l| ["easy", "medium", "hard"][l.min(2)]);
        note!("mission {mission}, level {level}");
        let loaded = scene::load(game, mission)?;
        describe(mission, &loaded);
        tell(Step::Mission);
        let mut world = scene::world(game, &loaded, tell)?;
        let mut play = if args.fly { None } else { scene::play(game, &loaded, args, tell)? };
        let mut view = None;
        if let Some(p) = play.as_mut() {
            // Where the hero starts and what it is driving are set in the window too: `--at`,
            // `--face`, `--pod`, `--drive`, `--take` and the rest had reached only `--screenshot`
            // and `--headless`, so opening a window with one of them left the hero at the
            // mission's own start. `--ticks` is 0 unless it is asked for, so nothing is played
            // out here.
            rehearse(p, &loaded, args);
            view = Some(scene::own_view(&mut world.objects, &mut world.store, p)?);
            p.draw_rounds(&mut world.store, &mut world.objects)?;
            // `--hold` presses keys in the window too, for trying things without hands.
            for key in &args.hold {
                p.key(key, true);
            }
        }
        tell(Step::Cameras);
        let camera = start_camera(&loaded);
        let mut audio = if play.is_some() { audio.or_else(|| open_audio(game, args)) } else { None };
        let mut cd = play.is_some().then(|| cd_player(game));
        let started = Instant::now();
        // The theme waits for the briefing's end (`0x10030f10`).
        let briefing = open_briefing(game, &loaded, args, play.as_mut());
        let ambience = ambience(game, &loaded);
        let keys = play.as_ref().map(|p| p.assembly.keys.clone()).unwrap_or_default();
        if briefing.is_none() {
            theme(&mut audio, game, &loaded);
        } else {
            briefing_music(&mut cd, &mut audio, &loaded, 0.0);
        }
        Ok(App {
            briefing_alone: parkan_world::briefing::alone(&loaded.dir),
            loaded,
            world,
            play,
            view,
            camera,
            running: None,
            leave: false,
            held: HashSet::new(),
            looking: false,
            grabbed: false,
            cursor: [0.0; 2],
            cursor_in: false,
            wheel: keyboard::Wheel::default(),
            shortcut: false,
            left_down: None,
            cursor_hidden: false,
            away: None,
            view_proj: None,
            back: None,
            liquid_met: false,
            last_mode: None,
            counts: [0.0; 2],
            mouse: args.mouse,
            trace: args.trace,
            last: Instant::now(),
            owed: 0.0,
            audio,
            cd,
            ambience,
            started,
            game: game.to_path_buf(),
            keys,
            mission: mission.to_owned(),
            slots: saves::Slots::players(),
            wants: None,
            to_load: false,
            resumed: None,
            scans: HashSet::new(),
            hud: None,
            args: args.clone(),
            briefing,
            briefing_clock: None,
        })
    }

    /// A renderer with the mission's world, for a target of `format`.
    fn renderer(&self, gpu: &Gpu, format: wgpu::TextureFormat) -> Renderer {
        let mut renderer = Renderer::new(&gpu.device, format);
        renderer.set_reflections(prefs::picture(&self.game).reflections);
        let w = &self.world;
        renderer.set_world(&gpu.device, &gpu.queue, &w.store.textures, Some(&w.terrain), Some(&w.objects));
        if let Some(p) = self.play.as_ref() {
            renderer.set_sprite_looks(&gpu.device, &scene::sprite_looks(p));
        }
        if w.atmosphere.is_some() {
            renderer.set_dome(&gpu.device, &parkan_sim::sky::dome(), &parkan_sim::sky::dome_indices());
        }
        renderer
    }

    /// The fonts and the cockpit's HUD into that renderer.
    fn open_hud(&mut self, renderer: &mut Renderer, gpu: &Gpu) -> Result<()> {
        match parkan_world::text::GameFont::open(&self.game) {
            Ok(font) => renderer.set_font(&gpu.device, &gpu.queue, font),
            Err(e) => fault!("no game font: {e:#}"),
        }
        scene::panel_fonts(renderer, &gpu.device, &gpu.queue, &self.game);
        if let Some(p) = self.play.as_ref() {
            let mut hud =
                scene::hud(renderer, &gpu.device, &gpu.queue, &self.game, &self.loaded.dir, p, &self.args)
                    .context("no cockpit HUD")?;
            // A mission started fresh opens its objectives screen (`0x1005e117`).
            match self.resumed.take() {
                Some(said) => said.iter().for_each(|(from, text)| hud.cockpit.remember(*from, text)),
                None => hud.cockpit.objectives.open_at_start(),
            }
            self.hud = Some(hud);
        }
        Ok(())
    }

    /// The mission is drawn in that window, whose renderer is its own, from now on.
    fn enter(&mut self, mut running: Running) {
        running.desk.mouse.show(true);
        self.running = Some(running);
        self.last = Instant::now();
        self.title();
    }

    fn title(&self) {
        let Some(window) = self.running.as_ref().and_then(|r| r.window.as_ref()) else { return };
        let paused = if self.away.is_some() { " (paused)" } else { "" };
        window.set_title(&format!("parkan — {}{paused}", self.loaded.mission.map_name()));
    }

    /// Another window has the keyboard, or this one has it back: the mission stands still
    /// meanwhile, its clocks and its sounds with it, and goes on in whatever was under way.
    ///
    /// DEPARTURE: docs/14-controls.md#leaving-the-window-lets-every-key-up--read -- the game's
    /// goes on unseen, ten passes a second. `--run-on` has it so.
    fn stand_still(&mut self, still: bool) {
        match (still, self.away) {
            (true, None) => self.away = Some(Instant::now()),
            (false, Some(since)) => {
                self.away = None;
                let gone = since.elapsed();
                self.last = Instant::now();
                self.started += gone;
                if let Some(clock) = self.briefing_clock.as_mut() {
                    *clock += gone;
                }
                if let Some((down, _)) = self.left_down.as_mut() {
                    *down += gone;
                }
            }
            _ => return,
        }
        if let Some(audio) = self.audio.as_mut() {
            audio.pause(still);
        }
        self.title();
    }

    /// The mission again from its start, as the executable runs the game again with the same
    /// parameters on exit code 2 (docs/34, "After the outcome").
    fn restart(&mut self) -> Result<()> {
        note!("mission again from its start, {}", self.standing());
        let mut world = scene::world(&self.game, &self.loaded, &mut |_| {})?;
        let mut play = scene::play(&self.game, &self.loaded, &self.args, &mut |_| {})?
            .context("the mission has no hero")?;
        let view = scene::own_view(&mut world.objects, &mut world.store, &play)?;
        play.draw_rounds(&mut world.store, &mut world.objects)?;
        if let Some(r) = self.running.as_mut() {
            let (d, q) = (&r.gpu.device, &r.gpu.queue);
            r.renderer.set_world(d, q, &world.store.textures, Some(&world.terrain), Some(&world.objects));
            r.renderer.set_sprite_looks(d, &scene::sprite_looks(&play));
            self.hud = scene::hud(&mut r.renderer, d, q, &self.game, &self.loaded.dir, &play, &self.args)
                .map_err(|e| fault!("no cockpit HUD: {e:#}"))
                .ok();
            if let Some(hud) = self.hud.as_mut() {
                hud.cockpit.objectives.open_at_start();
            }
        }
        self.audio = open_audio(&self.game, &self.args);
        self.cd = Some(cd_player(&self.game));
        if let Some(r) = self.running.as_mut() {
            scene::clear_briefing(&mut r.renderer, &r.gpu.device, &r.gpu.queue);
        }
        self.briefing = open_briefing(&self.game, &self.loaded, &self.args, Some(&mut play));
        self.briefing_clock = None;
        self.ambience = ambience(&self.game, &self.loaded);
        if self.briefing.is_none() {
            theme(&mut self.audio, &self.game, &self.loaded);
        } else {
            let now = self.started.elapsed().as_secs_f64() * 1000.0;
            briefing_music(&mut self.cd, &mut self.audio, &self.loaded, now);
        }
        self.world = world;
        self.play = Some(play);
        self.view = Some(view);
        self.scans.clear();
        self.owed = 0.0;
        Ok(())
    }

    /// A key the system repeats while it is held. The game takes a repeat as the key going down
    /// again: nothing on a key-down's way from the window to the command handler asks the key's
    /// previous state (`iron3d.dll:0x100a0e30`, `0x10071c10`, `World3D.dll:0x10011330`), so a
    /// held `,` or `.` goes on turning the building being placed (docs/32, "Turning it"). The
    /// handler would take any command's repeat; here the two turns alone take one.
    fn repeat(&mut self, scan: &'static str) {
        use parkan_formats::controls::{CMD_JAMES_BASE_ROTLEFT, CMD_JAMES_BASE_ROTRIGHT};
        if self.briefing.is_some() {
            return;
        }
        let Some(play) = self.play.as_mut() else { return };
        if let Some(command) = self.keys.command(scan, |m| self.scans.contains(m), true)
            && matches!(command, CMD_JAMES_BASE_ROTLEFT | CMD_JAMES_BASE_ROTRIGHT)
        {
            play.command_key(command, true);
        }
    }

    /// A key or button went down or up: the hero's table takes it, and a press runs the
    /// game's command its chord binds (`ui_other.man`).
    fn scan(&mut self, scan: &'static str, pressed: bool) {
        // In a briefing, state 5, no key reaches the hero's table or the game's commands
        // (`iron3d.dll:0x100a0e58`, `0x10071c21`): Esc ends it, ahead of here, and Pause, the
        // one other key the game's listener takes, it drops (`0x1007109b`). docs/21, "When it
        // runs".
        if self.briefing.is_some() {
            return;
        }
        // The quick save and load ask neither the mode nor the game menu (`0x1007267f`,
        // `0x100726a6`).
        if pressed {
            use parkan_formats::controls::{CMD_QUICK_LOAD, CMD_QUICK_SAVE};
            let view = self.play.as_ref().is_some_and(|p| p.view_mode().commands());
            match self.keys.command(scan, |m| self.scans.contains(m), view) {
                Some(CMD_QUICK_SAVE) => return self.quick_save(),
                Some(CMD_QUICK_LOAD) => return self.quick_load(),
                _ => {}
            }
        }
        let Some(play) = self.play.as_mut() else { return };
        // A won mission takes nothing more but Esc, the quick load and the keys' ups.
        if pressed && play.over() {
            return;
        }
        // A building's screen has the hero handed away: its table takes no key
        // (`0x10074ff0` with 0, docs/36), and only the screens' commands act.
        // The player drives the hero on foot, the bot it boarded, or a tower's guns (mode 6).
        let on_foot = matches!(
            play.mode(),
            parkan_world::play::Mode::OnFoot
                | parkan_world::play::Mode::Driving(_)
                | parkan_world::play::Mode::Manual(_)
        );
        // Command mode's keys act on the way down and up (`0x10071cd0`, `0x10072740`), under
        // the game menu too, whose world stands still.
        let view = play.view_mode().commands();
        if view
            && let Some(command) = self.keys.command(scan, |m| self.scans.contains(m), true)
            && play.command_key(command, pressed)
        {
            if pressed {
                self.scans.insert(scan);
            } else {
                self.scans.remove(scan);
            }
            return;
        }
        play.input_key(scan, pressed);
        if !pressed {
            self.scans.remove(scan);
            return;
        }
        self.scans.insert(scan);
        let Some(command) = self.keys.command(scan, |m| self.scans.contains(m), view) else { return };
        let aspect = self
            .running
            .as_ref()
            .map_or(16.0 / 9.0, |r| r.config.width as f32 / r.config.height.max(1) as f32);
        // The right button picks along the unit's own camera, whichever view is drawn.
        let eye = play.own_eye();
        let view = parkan_world::play::View {
            eye: eye.position,
            look: eye.forward,
            view_proj: camera::first_person(&eye, aspect),
            shift: self.scans.contains("SCAN_LSHIFT") || self.scans.contains("SCAN_RSHIFT"),
        };
        let command = command.to_owned();
        {
            use parkan_formats::controls::*;
            use parkan_world::cockpit::commander::page_of;
            if let Some(hud) = self.hud.as_mut() {
                let now = play.hero.time_ms;
                let screens = &mut hud.cockpit;
                let menu = play.mode() == parkan_world::play::Mode::GameMenu;
                match command.as_str() {
                    // F3 opens the game menu, or closes it (`0x10072359`).
                    // Not while the help screen is up.
                    CMD_GAME_MENU if screens.help.is_up() => {}
                    CMD_GAME_MENU => {
                        play.game_menu();
                    }
                    // F1 closes the help screen, or opens it but over the game menu or while a
                    // building is placed (`0x100722dc`); a message in the box has it asked for.
                    CMD_HELP if screens.help.is_up() => {
                        play.roll_back();
                    }
                    CMD_HELP if menu => {}
                    CMD_HELP => {
                        let asked = screens.messages.on_screen(now);
                        if play.game_menu() {
                            screens.help.open(asked);
                        }
                    }
                    CMD_PAGER => screens.messages.pager(),
                    // No objectives screen while the game menu is up (`0x1007213b`).
                    CMD_JAMES_MISSION_OBJ if menu => {}
                    CMD_JAMES_MISSION_OBJ => screens.objectives.toggle(),
                    CMD_JAMES_SATELLITE_MAP => screens.map.toggle(),
                    CMD_INC_MAP_ALPHA => screens.map.step_alpha(true, now),
                    CMD_DEC_MAP_ALPHA => screens.map.step_alpha(false, now),
                    // Alt and a letter in a command view turn the commander's page and open the
                    // column at once (`WM_SYSKEYDOWN`, `0x10071710`).
                    page if page_of(page).is_some() => {
                        if let Some(page) = page_of(page).filter(|_| play.mode().commands()) {
                            screens.commander.open_page(play, page, now);
                        }
                    }
                    // `0x1007255b`: no wingman menu while the objectives are up.
                    CMD_JAMES_WINGMAN_MENU if screens.objectives.up => {}
                    _ if !on_foot => {}
                    _ => {
                        play.command(&command, &view);
                    }
                }
                return;
            }
        }
        play.command(&command, &view);
    }

    /// Whether the mission is won: one that is its briefing alone is as that ends and leaves it.
    fn won(&self) -> bool {
        let outcome = |p: &parkan_world::play::Play| p.progression.as_ref().and_then(|p| p.progress.outcome);
        self.briefing_alone && self.leave || self.play.as_ref().and_then(outcome) == Some(true)
    }

    /// Whether the mission is won and nothing to come takes the win back: without `--play-on` a
    /// win stands, and one that is left is left.
    fn won_for_good(&self) -> bool {
        self.won() && (self.leave || !self.args.play_on)
    }

    /// The sky's clock, in seconds: the play's, which runs from the mission's start and through
    /// its briefing, as `World3D.dll`'s game time does -- nothing the briefing does pauses it
    /// (docs/10-sky.md, "Where the clock starts") -- so the cockpit opens on the sky the
    /// briefing's seconds have carried on to. With no play, the window's own seconds.
    fn sky_seconds(&self) -> f64 {
        self.play.as_ref().map_or_else(|| self.started.elapsed().as_secs_f64(), |p| p.hero.time_ms / 1000.0)
    }

    /// How the mission stands and how long it has been played, for the log.
    fn standing(&self) -> String {
        let lost = |p: &scene::Play| p.progression.as_ref().and_then(|p| p.progress.outcome) == Some(false);
        let outcome = match &self.play {
            _ if self.won() => "won",
            Some(play) if lost(play) => "lost",
            _ => "neither won nor lost",
        };
        let seconds = self.play.as_ref().map_or(0.0, |p| p.hero.time_ms / 1000.0);
        format!("{outcome}, {seconds:.0} s into it")
    }

    /// The briefing is over, run out or skipped (`iron3d.dll:0x1005e7a4`): the objects go on,
    /// the theme starts, and the cockpit takes the view.
    fn end_briefing(&mut self) {
        // A mission that is its briefing alone is won and left as that ends
        // (`iron3d.dll:0x1005ea08`).
        if self.briefing_alone {
            self.leave = true;
            return;
        }
        self.briefing = None;
        self.briefing_clock = None;
        if let Some(play) = self.play.as_mut() {
            play.paused = false;
        }
        if let Some(r) = self.running.as_mut() {
            scene::clear_briefing(&mut r.renderer, &r.gpu.device, &r.gpu.queue);
        }
        theme(&mut self.audio, &self.game, &self.loaded);
    }

    /// Every key and button held comes up: the unit the player drives lets them go, and no
    /// chord or fly key stays down.
    fn release_keys(&mut self) {
        self.scans.clear();
        self.held.clear();
        self.looking = false;
        if let Some(play) = self.play.as_mut() {
            play.release_keys();
        }
    }

    fn grab(&mut self, on: bool) {
        let Some(r) = self.running.as_mut() else { return };
        let held = r.desk.mouse.hold(if on { Hold::Look } else { Hold::Free });
        r.desk.mouse.show(!on);
        self.grabbed = on && held;
    }

    /// The mouse as the mode wants it. A building's screen shows the cursor, as command mode does
    /// (docs/36, "The cursor in mode 5"): the grab is let go, and the cockpit draws the cursor.
    /// A window that keeps the mouse keeps that cursor in it, and takes the mouse for the hero
    /// where another waits for a click.
    fn hold_mouse(&mut self) {
        let Some(points) = self.play.as_ref().map(|p| p.mode().shows_cursor()) else { return };
        let Some(r) = self.running.as_mut() else { return };
        match (r.desk.keeps_mouse(), points) {
            (true, true) => {
                self.grabbed = false;
                r.desk.mouse.hold(Hold::Point);
            }
            (true, false) if !self.grabbed => self.grab(true),
            (false, true) if self.grabbed => self.grab(false),
            (false, _) if !self.grabbed => {
                r.desk.mouse.hold(Hold::Free);
            }
            _ => {}
        }
    }

    /// A mouse button in command mode (docs/42, "The mouse's way in").
    fn command_mouse(&mut self, button: MouseButton, pressed: bool) {
        use parkan_world::cockpit::commander::{Click, MAP_PANEL};
        use parkan_world::hud::Pin;
        use parkan_world::pick::{BAND_LEAST_PIXELS, BandSpace};
        let aim = self.command_aim();
        let Some(r) = self.running.as_ref() else { return };
        let space = hud_space(r.config.width, r.config.height, &self.args);
        let (w, h) = (r.config.width as f32, r.config.height as f32);
        let (left, right) =
            (space.layout(self.cursor, Pin::TOP_LEFT), space.layout(self.cursor, Pin::TOP_RIGHT));
        let cursor = self.cursor;
        let (Some(play), Some(hud)) = (self.play.as_mut(), self.hud.as_mut()) else { return };
        let now = play.hero.time_ms;
        let cockpit = &mut hud.cockpit;
        // The warbot designer, while it is up and the mission is played, takes the click
        // (`0x10055ff0`).
        if cockpit.designer.takes_input(play) {
            if pressed && button == MouseButton::Left {
                let at = parkan_world::cockpit::designer::layout_point(space, cursor);
                cockpit.designer.click(play, at, &cockpit.strings);
            }
            return;
        }
        let mut manual = false;
        match (button, pressed) {
            (MouseButton::Left, true) => {
                self.left_down = Some((Instant::now(), cursor));
                if play.commander.ghost.is_some() {
                    play.commit_placement();
                    return;
                }
                let pick = play.pick(aim);
                match cockpit.commander.click(play, &mut cockpit.map, left, right, now) {
                    Click::Factory(t, parkan_world::cockpit::factory::Click::Constructor) => {
                        // The rest of this press is the designer's. Left down, it would grow a
                        // band while the designer is up, and the band let go over the designer's
                        // exit would select across the screen and turn the factory's page to 0.
                        self.left_down = None;
                        if let Err(e) = cockpit.designer.open(play, t, &cockpit.strings) {
                            fault!("cannot open the designer: {e:#}");
                        }
                    }
                    Click::Factory(t, click) => play.factory_click(t, click),
                    Click::Pick(act) => {
                        if play.open_pick(act) && !cockpit.map.open {
                            cockpit.map.toggle();
                        }
                    }
                    Click::Taken => {}
                    Click::World => {
                        if let Some((page, always)) = play.click_world(pick)
                            && (always || cockpit.commander.page != 0)
                        {
                            cockpit.commander.turn(play, page, now);
                        }
                    }
                }
                manual = matches!(play.mode(), parkan_world::play::Mode::Manual(_));
            }
            (MouseButton::Left, false) => {
                let Some((_, anchor)) = self.left_down.take() else { return };
                if cockpit.commander.band.take().is_none() {
                    return;
                }
                let (dx, dy) = ((cursor[0] - anchor[0]).abs(), (cursor[1] - anchor[1]).abs());
                if dx < BAND_LEAST_PIXELS || dy < BAND_LEAST_PIXELS {
                    return;
                }
                let [x0, y0, x1, y1] = MAP_PANEL;
                let on_map = |p: [f32; 2]| space.layout(p, Pin::TOP_RIGHT);
                let a = on_map(anchor);
                if cockpit.map.open && (x0..=x1).contains(&a[0]) && (y0..=y1).contains(&a[1]) {
                    let l = play.ground.world_box().1.truncate().max_element();
                    let world = |p: [f32; 2]| {
                        let q = on_map(p);
                        [(q[0] - (x0 + 5.0)) * l / 256.0, ((y1 - 5.0) - q[1]) * l / 256.0]
                    };
                    play.band_select([world(anchor), world(cursor)], BandSpace::Map);
                } else {
                    let eye = play.eye();
                    let view_proj = camera::first_person(&eye, w / h.max(1.0));
                    play.band_select([anchor, cursor], BandSpace::World(view_proj, [w, h]));
                }
                cockpit.commander.page = 0;
            }
            (MouseButton::Right, true) => {
                if cockpit.commander.band.take().is_some() {
                    self.left_down = None;
                    return;
                }
                let undo = play.right_click(cockpit.commander.page, cockpit.map.open);
                if undo.page_zero {
                    cockpit.commander.page = 0;
                }
                if undo.close_map {
                    cockpit.map.toggle();
                }
            }
            _ => {}
        }
        // The Manual button took a building's turret (mode 6): the mouse turns it now, grabbed
        // as on foot, and the press that took it grows no band.
        if manual {
            self.left_down = None;
            self.grab(true);
        }
    }

    /// Where the cursor points in command mode (docs/42, "The pick under the cursor"): nothing
    /// over the panel, a world place over the open satellite map, else the command camera's
    /// ray.
    fn command_aim(&self) -> parkan_world::pick::Aim {
        use parkan_world::cockpit::commander::MAP_PANEL;
        use parkan_world::hud::Pin;
        use parkan_world::pick::Aim;
        let (Some(play), Some(r), Some(hud)) = (self.play.as_ref(), self.running.as_ref(), self.hud.as_ref())
        else {
            return Aim::Nothing;
        };
        if !self.cursor_in {
            return Aim::Nothing;
        }
        let space = hud_space(r.config.width, r.config.height, &self.args);
        let (left, right) =
            (space.layout(self.cursor, Pin::TOP_LEFT), space.layout(self.cursor, Pin::TOP_RIGHT));
        let cockpit = &hud.cockpit;
        if play.commander.ghost.is_none() && cockpit.commander.hit(play, cockpit.map.open, left, right) {
            return Aim::Nothing;
        }
        if cockpit.map.open && play.commander.ghost.is_none() {
            let [x0, y0, x1, y1] = MAP_PANEL;
            if (x0..=x1).contains(&right[0]) && (y0..=y1).contains(&right[1]) {
                let l = play.ground.world_box().1.truncate().max_element();
                let (u, v) = (right[0] - (x0 + 5.0), (y1 - 5.0) - right[1]);
                return Aim::Map([u * l / 256.0, v * l / 256.0]);
            }
        }
        let (w, h) = (r.config.width as f32, r.config.height as f32);
        let eye = play.eye();
        parkan_world::pick::ray(camera::first_person(&eye, w / h.max(1.0)), eye.position, self.cursor, [w, h])
    }

    /// The commander's cursor this frame: the ghost follows it, and the pick under it picks
    /// the cursor's state (`0x10058710`).
    fn command_cursor(&mut self) {
        // Command mode, a building's screen and the designer over either show the cursor
        // (`0x1008d51c`, `0x1008d4f1`, `0x1008d457`), and the cockpit draws it in software in
        // place of the system's (docs/42, "The cursor shows a state").
        let shown = self.play.as_ref().is_some_and(|p| p.mode().shows_cursor());
        if let Some(r) = self.running.as_mut()
            && shown != self.cursor_hidden
        {
            r.desk.mouse.show(!shown && !self.grabbed);
            self.cursor_hidden = shown;
        }
        // Over the designer the pick answers nothing, and the cursor is `ARROW` (`0x1008dae5`).
        let designer = self.hud.as_ref().is_some_and(|h| h.cockpit.designer.is_open());
        let command = !designer && self.play.as_ref().is_some_and(|p| p.mode().commands());
        if !command {
            return;
        }
        let aim = self.command_aim();
        let (Some(play), Some(hud)) = (self.play.as_mut(), self.hud.as_mut()) else { return };
        play.update_ghost(aim);
        let pick = play.pick(aim);
        // The line under the commander's map names the pick's object when the pick came from
        // the map (the cursor object's `+0x1c`, docs/35, "The commander's variant").
        hud.cockpit.map.pointed = match aim {
            parkan_world::pick::Aim::Map(_) => pick.object,
            _ => None,
        };
        let panel = &mut hud.cockpit.commander;
        // The markers are never drawn over the hero, which the pick can take (docs/42).
        panel.hovered = pick.object.filter(|&t| !play.is_hero(t));
        panel.cursor_state = if play.commander.ghost.is_some() {
            8
        } else if panel.band.is_some() {
            7
        } else {
            parkan_world::pick::cursor_state(pick.kind)
        };
    }

    fn step(&mut self) {
        let elapsed = self.last.elapsed().as_secs_f64() * 1000.0;
        self.last = Instant::now();
        if let Some(play) = self.play.as_mut() {
            self.owed = (self.owed + elapsed).min(250.0);
            while self.owed >= TICK_MS {
                let counts = [self.counts[0] + self.mouse[0], self.counts[1] + self.mouse[1]];
                play.tick(TICK_MS, counts);
                if self.trace && ((play.hero.time_ms / TICK_MS).round() as u64).is_multiple_of(60) {
                    report(play);
                }
                self.counts = [0.0; 2];
                self.owed -= TICK_MS;
            }
            return;
        }
        let dt = (elapsed as f32 / 1000.0).min(0.1);
        let fast = self.held.contains(&KeyCode::ShiftLeft) || self.held.contains(&KeyCode::ShiftRight);
        let speed = if fast { 120.0 } else { 30.0 };
        let axis = |plus, minus| {
            f32::from(u8::from(self.held.contains(&plus))) - f32::from(u8::from(self.held.contains(&minus)))
        };
        let flat_forward = self.camera.forward().with_z(0.0).normalize_or_zero();
        let motion = flat_forward * axis(KeyCode::KeyW, KeyCode::KeyS)
            + self.camera.right() * axis(KeyCode::KeyD, KeyCode::KeyA)
            + Vec3::Z * axis(KeyCode::KeyE, KeyCode::KeyQ);
        self.camera.position += motion * speed * dt;
    }

    fn redraw(&mut self) {
        self.hold_mouse();
        if let Some(left) = self.running.as_ref().map(|r| r.desk.left()) {
            // One that opens behind another window shows what it is before it waits.
            self.stand_still(left && !self.args.run_on && self.view_proj.is_some());
        }
        if self.away.is_some() {
            if let (Some(r), Some(view_proj)) = (self.running.as_mut(), self.view_proj) {
                r.show(view_proj);
            }
            return;
        }
        // Every transition into a command view clears the left button's held flag, its moved
        // flag and its stamp (`0x10063cd6`, `0x10063e0d` and nine more, docs/40): a press made
        // before it, the click that made it among them, grows no band.
        let mode = self.play.as_ref().map(|p| p.mode());
        if mode != self.last_mode {
            if mode.is_some_and(|m| m.commands()) {
                self.left_down = None;
                if let Some(hud) = self.hud.as_mut() {
                    hud.cockpit.commander.band = None;
                }
            }
            self.last_mode = mode;
        }
        // Command mode's camera runs each frame in real seconds, turned by the cursor at an
        // edge of the screen (docs/40, "The cursor at an edge turns and tilts it").
        if let (Some(play), Some(r)) = (self.play.as_mut(), self.running.as_ref()) {
            let space = hud_space(r.config.width, r.config.height, &self.args);
            let designer = self.hud.as_ref().is_some_and(|h| h.cockpit.designer.is_open());
            // Under the band, cursor state 7, the edges are not read again (`0x10037c52`).
            let band = self.hud.as_ref().is_some_and(|h| h.cockpit.commander.band.is_some());
            let edges = match (band, self.cursor_in && !designer) {
                (true, _) => play.command.held_edges(),
                (false, true) => parkan_world::command::Edges::of(
                    space.layout(self.cursor, parkan_world::hud::Pin::TOP_LEFT),
                    space.layout(self.cursor, parkan_world::hud::Pin::BOTTOM_RIGHT),
                ),
                (false, false) => parkan_world::command::Edges::default(),
            };
            play.command_frame(self.started.elapsed().as_secs_f64(), edges);
        }
        self.command_cursor();
        // The designer goes with the factory screen or command mode it was opened from.
        if let (Some(play), Some(hud)) = (self.play.as_ref(), self.hud.as_mut())
            && !play.mode().shows_cursor()
            && hud.cockpit.designer.is_open()
        {
            hud.cockpit.designer.close();
        }
        // The input update runs once a game frame, and the mission loop renders once a
        // frame with no cap (docs/24, "From input to motion").
        if let Some(play) = self.play.as_mut() {
            play.update_input();
        }
        self.step();
        // The briefing's clock starts on its first drawn frame; its voices play at once.
        if let Some(b) = self.briefing.as_mut() {
            let clock = *self.briefing_clock.get_or_insert_with(Instant::now);
            for voice in b.frame(clock.elapsed().as_secs_f64()) {
                if let Some(a) = self.audio.as_mut() {
                    a.play_now(&voice);
                }
            }
            if b.finished() {
                self.end_briefing();
            }
        }
        // A unit a factory made, or a building a builder put up, is drawn from now on, and named
        // on the HUD.
        if let (Some(play), Some(view)) = (self.play.as_mut(), self.view.as_mut()) {
            let strings = self.hud.as_ref().map(|h| &h.cockpit.strings);
            let names: Vec<String> = play
                .added
                .iter()
                .map(|&t| match strings {
                    Some(s) => parkan_world::cockpit::panels::target_name(play, t, s),
                    None => play.names[t].clone(),
                })
                .collect();
            let added = scene::add_targets(&mut self.world.objects, &mut self.world.store, view, play)
                .and_then(|added| {
                    if added {
                        play.draw_rounds(&mut self.world.store, &mut self.world.objects)?;
                    }
                    Ok(added)
                });
            // A building let into the landscape, made in play or come back with a load, cuts the
            // drawn ground under it and lays its footing there, as a placed one does.
            let laid =
                self.world.terrain.catch_up(play.ground.cuts(), &mut self.world.store).unwrap_or_else(|e| {
                    fault!("cannot let a building into the ground: {e:#}");
                    false
                });
            if laid
                && matches!(added, Ok(false))
                && let Some(r) = self.running.as_mut()
            {
                r.renderer.set_world(
                    &r.gpu.device,
                    &r.gpu.queue,
                    &self.world.store.textures,
                    Some(&self.world.terrain),
                    Some(&self.world.objects),
                );
                r.renderer.set_sprite_looks(&r.gpu.device, &scene::sprite_looks(play));
            }
            match added {
                Ok(true) => {
                    if let Some(r) = self.running.as_mut() {
                        let (d, q) = (&r.gpu.device, &r.gpu.queue);
                        r.renderer.set_world(
                            d,
                            q,
                            &self.world.store.textures,
                            Some(&self.world.terrain),
                            Some(&self.world.objects),
                        );
                        r.renderer.set_sprite_looks(d, &scene::sprite_looks(play));
                    }
                    view.take_redressed();
                    if let Some(hud) = self.hud.as_mut() {
                        hud.cockpit.panels.names.extend(names);
                    }
                }
                // A machine camouflaged, or over another ground, takes its looks again.
                Ok(false) => {
                    let models = view.take_redressed();
                    if let Some(r) = self.running.as_mut().filter(|_| !models.is_empty()) {
                        r.renderer.redress(
                            &r.gpu.device,
                            &r.gpu.queue,
                            &self.world.store.textures,
                            &self.world.objects,
                            &models,
                        );
                    }
                }
                Err(e) => fault!("cannot draw a new unit: {e:#}"),
            }
        }
        // The sounds the ticks started play now, whether or not a frame can be drawn, and are
        // let go with no device to play them.
        let cues = self.play.as_mut().map(|p| std::mem::take(&mut p.cues)).unwrap_or_default();
        if let (Some(play), Some(audio)) = (self.play.as_mut(), self.audio.as_mut()) {
            let eye = play.eye();
            // The listener's front and top are the camera's forward and up axes
            // (`Ngi32.dll:0x1000d567`); its right is the one crossed with the other.
            let right = eye.forward.cross(eye.up);
            for cue in cues {
                audio.play(&cue, eye.position, right, eye.up);
            }
            // The rain's background sound, as loud as the rain is hard (docs/10, "Rain").
            audio.rain(play.rain_sound());
        }
        // What the game says: its text on screen, its voices queued, its sounds at once.
        if let Some(play) = self.play.as_mut() {
            let now = play.hero.time_ms;
            for say in std::mem::take(&mut play.says) {
                match say {
                    parkan_world::progress::Say::Text(sender, text) => {
                        println!("{text}");
                        if let Some(hud) = self.hud.as_mut() {
                            hud.cockpit.say(sender, text, now);
                        }
                    }
                    parkan_world::progress::Say::Voice(s) => {
                        if let Some(a) = self.audio.as_mut() {
                            a.queue(&s);
                        }
                    }
                    parkan_world::progress::Say::Sound(s) => {
                        if let Some(a) = self.audio.as_mut() {
                            a.play_now(&s);
                        }
                    }
                }
            }
        }
        if let Some(a) = self.audio.as_mut() {
            a.update();
        }
        // The CD moves on to another track 2 s after one ends, but not in a briefing.
        if let Some(cd) = self.cd.as_mut() {
            let now = self.started.elapsed().as_secs_f64() * 1000.0;
            if let Some(command) = cd.frame(now, self.briefing.is_some()) {
                let length = self.audio.as_mut().and_then(|a| a.cd(&command));
                if matches!(command, parkan_world::music::Cd::Play { .. }) {
                    cd.started(now, length.unwrap_or(0.0));
                }
            }
        }
        // An ambient variation falls due every 10 to 19 s, briefing or not: the frame's
        // test stands between the pause and the state word alone (`0x1005eb49`).
        if let Some(amb) = self.ambience.as_mut() {
            let seconds = self.play.as_ref().map_or(0.0, |p| p.hero.time_ms / 1000.0);
            // The atmosphere's interface 3, slot 6: no body up, or the main light's colour not
            // over 1.1 (`Terrain.dll:0x10070710`).
            let night = self.world.atmosphere.as_ref().is_some_and(|a| parkan_sim::sky::night(a, seconds));
            let now = seconds * 1000.0;
            if let Some(sound) = amb.frame(now, night).cloned()
                && let Some(a) = self.audio.as_mut()
            {
                a.play_now(&sound);
            }
        }
        let seconds = self.sky_seconds();
        let Some(r) = self.running.as_mut() else { return };
        let aspect = r.config.width as f32 / r.config.height.max(1) as f32;
        let (eye, forward, field, far) = match &self.play {
            Some(p) => {
                let e = self.briefing.as_ref().map_or_else(|| p.eye(), |b| b.eye());
                (e.position, e.forward, e.fov_x, e.far)
            }
            None => (self.camera.position, self.camera.forward(), camera::debug_field(aspect), camera::FAR),
        };
        let infrared = self.briefing.is_none() && self.play.as_ref().is_some_and(|p| p.infrared());
        let line_clear = scene::sun_line_clear(&self.world, self.play.as_ref(), seconds, eye, far);
        r.renderer.set_field(field);
        if let Some((lighting, colours)) =
            scene::lighting(&self.world, seconds, eye, forward, field, infrared, line_clear)
        {
            r.renderer.set_lighting(lighting);
            r.renderer.set_dome_colours(colours);
            r.renderer.set_sky_layers(scene::sky_layers(&self.world, seconds));
            r.renderer.set_body_sprites(&r.gpu.device, scene::body_sprites(&self.world, seconds, infrared));
            r.renderer.set_flare(&r.gpu.device, scene::flare(&self.world, seconds, infrared, line_clear));
        }
        // The HUD's model views are cameras of their own: no infrared reaches them.
        let lighting =
            scene::lighting(&self.world, seconds, eye, forward, field, false, line_clear).map(|l| l.0);
        let view_proj = match self.play.as_mut() {
            Some(play) => {
                let briefing = self.briefing.as_ref();
                let eye = briefing.map_or_else(|| play.eye(), |b| b.eye());
                let view_proj = camera::first_person(&eye, aspect);
                let screen = hud_space(r.config.width, r.config.height, &self.args);
                let outcome = scene::draw_outcome(&mut r.renderer, &r.gpu.device, &r.gpu.queue, play, screen);
                if let Some(b) = briefing {
                    scene::draw_briefing(&mut r.renderer, &r.gpu.device, &r.gpu.queue, b, screen);
                }
                let weather = parkan_sim::weather::View::new(
                    eye.position,
                    eye.forward,
                    eye.up,
                    eye.fov_x,
                    (r.config.width as f32, r.config.height as f32),
                );
                play.lens = parkan_sim::effects::Lens::new(r.config.width as f32, eye.fov_x);
                let size = (r.config.width, r.config.height);
                // The mirror is drawn where the frame before met a liquid's face.
                let due = std::mem::replace(
                    &mut self.liquid_met,
                    scene::meets_liquid(&self.world, eye.position, view_proj, eye.fov_x),
                );
                r.renderer.set_mirror_due(due);
                let mirror = scene::mirror(
                    &self.world,
                    r.renderer.reflections() && due,
                    eye.position,
                    eye.fov_x,
                    size,
                );
                scene::sync(
                    &mut r.renderer,
                    &r.gpu.device,
                    &r.gpu.queue,
                    play,
                    &self.world.objects,
                    view_proj,
                    eye.position,
                    (!play.in_a_room(eye.position)).then_some(&weather),
                    self.view.as_ref(),
                    mirror.as_ref(),
                );
                if let Some(v) = &self.view {
                    let outside = briefing.is_some() || play.view_mode().shows_cursor() || play.outer_shows();
                    let cells =
                        Some((eye.position, eye.fov_x, briefing.is_none() && play.camera_on_a_unit()));
                    scene::place_own_view(&mut r.renderer, &r.gpu.queue, v, play, outside, cells);
                    if let Some(hud) = self.hud.as_mut() {
                        hud.clock_ms = self.started.elapsed().as_secs_f64() * 1000.0;
                        hud.cockpit.clock_ms = hud.clock_ms;
                        let (voices, sounds) = scene::draw_hud(
                            &mut r.renderer,
                            &r.gpu.device,
                            &r.gpu.queue,
                            hud,
                            play,
                            v,
                            (r.config.width, r.config.height),
                            view_proj,
                            lighting,
                            !outcome && briefing.is_none(),
                        );
                        if let (Some(audio), Some(progression)) =
                            (self.audio.as_mut(), play.progression.as_ref())
                        {
                            for sound in voices.into_iter().filter_map(|n| progression.sound(n)) {
                                audio.queue(&sound);
                            }
                            for sound in sounds.into_iter().filter_map(|n| progression.sound(n)) {
                                audio.play_now(&sound);
                            }
                        }
                    }
                }
                view_proj
            }
            None => self.camera.view_proj(aspect),
        };
        self.view_proj = Some(view_proj);
        r.show(view_proj);
    }

    fn window_event(&mut self, event: WindowEvent) {
        match event {
            WindowEvent::Resized(size) => {
                if let Some(r) = self.running.as_mut() {
                    r.resize(size);
                }
            }
            // `WM_ACTIVATEAPP` (`iron3d.dll:0x100a0e20`): leaving the window lets every key and
            // button up (docs/14, "Leaving the window lets every key up").
            WindowEvent::Focused(focused) => {
                if self.trace {
                    eprintln!("window: focused {focused}");
                }
                // `--hold`'s keys are nobody's to let go.
                if !focused && self.running.as_ref().is_none_or(|r| r.desk.attended()) {
                    self.grab(false);
                    self.release_keys();
                }
                self.back = focused.then(Instant::now);
                self.shortcut = false;
            }
            // winit brings its modifiers up to date from every key, click and mouse movement, so
            // a Shift let go while the system had the keyboard comes up at the next of them.
            WindowEvent::ModifiersChanged(modifiers) => {
                let state = modifiers.state();
                if self.trace {
                    eprintln!("window: modifiers {state:?}");
                }
                let up = [
                    (!state.shift_key(), &["SCAN_LSHIFT", "SCAN_RSHIFT"][..]),
                    (!state.control_key(), &["SCAN_LCTRL", "SCAN_RCTRL"][..]),
                    (!state.alt_key(), &[parkan_world::keys::ALT][..]),
                ];
                for scan in up.iter().filter(|(up, _)| *up).flat_map(|(_, scans)| *scans) {
                    if self.scans.contains(scan) {
                        self.scan(scan, false);
                    }
                }
                if !state.super_key() {
                    self.shortcut = false;
                }
            }
            WindowEvent::KeyboardInput { event, .. } => {
                let PhysicalKey::Code(code) = event.physical_key else { return };
                if self.trace {
                    eprintln!(
                        "window: {code:?} {:?}{}",
                        event.state,
                        if event.repeat { " repeat" } else { "" }
                    );
                }
                // Cmd starts a system shortcut, and on macOS the system takes the keyboard and
                // the mouse without the window losing focus: under Cmd-Shift-4's screenshot the
                // keys' ups never arrive and a grabbed cursor cannot move. On the game's own
                // system the shortcut leaves the window, which lets every key up; Cmd going down
                // does that here, and frees the cursor. The keys pressed with it are the
                // shortcut's.
                if matches!(code, KeyCode::SuperLeft | KeyCode::SuperRight) {
                    let pressed = event.state == ElementState::Pressed;
                    if pressed && !self.shortcut {
                        self.grab(false);
                        self.release_keys();
                    }
                    self.shortcut = pressed;
                    return;
                }
                if self.shortcut && event.state == ElementState::Pressed {
                    return;
                }
                let outcome =
                    self.play.as_ref().and_then(|p| p.progression.as_ref()).and_then(|p| p.progress.outcome);
                // `0x10070e75`: Esc in a briefing skips the rest of it.
                if code == KeyCode::Escape && event.state == ElementState::Pressed && self.briefing.is_some()
                {
                    if let Some(b) = self.briefing.as_mut() {
                        b.flythrough.skip();
                    }
                    return;
                }
                // While save's name field is up the designer takes the characters (`0x10055fa0`):
                // the printable ones, backspace and Enter.
                if event.state == ElementState::Pressed
                    && let Some(hud) = self.hud.as_mut()
                    && hud.cockpit.designer.session.as_ref().is_some_and(|s| s.field.is_some())
                    && code != KeyCode::Escape
                {
                    let typed: Vec<char> = match code {
                        KeyCode::Backspace => vec!['\u{8}'],
                        KeyCode::Enter | KeyCode::NumpadEnter => vec!['\r'],
                        _ => event.text.as_ref().map(|t| t.chars().collect()).unwrap_or_default(),
                    };
                    for c in typed {
                        hud.cockpit.designer.key(c, &hud.font);
                    }
                    return;
                }
                // The save page takes every key-down while it is up (`0x10065be0`), so no key closes
                // the menu under it and none a name is typed with is a command. Esc it has in its
                // place in `Cockpit::escape`.
                if event.state == ElementState::Pressed
                    && code != KeyCode::Escape
                    && let Some(page) = self.hud.as_mut().and_then(|h| h.cockpit.saves.as_mut())
                {
                    let asked = match code {
                        KeyCode::Backspace => page.key('\u{8}'),
                        KeyCode::Enter | KeyCode::NumpadEnter => page.key('\r'),
                        _ => event.text.iter().flat_map(|t| t.chars()).find_map(|c| page.key(c)),
                    };
                    if let Some(asked) = asked {
                        self.saves_asked(asked);
                    }
                    return;
                }
                // Esc goes to the warbot designer first while the mission is played
                // (`0x10055e80`): its load list or name field, else the designer itself.
                if code == KeyCode::Escape
                    && event.state == ElementState::Pressed
                    && let (Some(hud), Some(play)) = (self.hud.as_mut(), self.play.as_ref())
                    && hud.cockpit.designer.takes_input(play)
                {
                    hud.cockpit.designer.escape();
                    return;
                }
                // Esc's key-down meets the game's listener before its binding (`0x100a0eb8`,
                // `0x10070db0`): an objectives screen, a placement, a message box, the wingman
                // menu, and in the commander's view an open map and a page other than 0 are put
                // away first, one a press, and only then does 735 roll the mode back.
                // With the game menu at the front the key-down handler passes over them all
                // (the `0x10044190` tests), and 735 closes the menu.
                if code == KeyCode::Escape
                    && event.state == ElementState::Pressed
                    && outcome.is_none()
                    && let (Some(play), Some(hud)) = (self.play.as_mut(), self.hud.as_mut())
                    && hud.cockpit.escape(play)
                {
                    return;
                }
                // `CMD_ROLLBACK_STATE` (735, Esc): a building's screen gives the hero back (docs/36).
                if code == KeyCode::Escape
                    && event.state == ElementState::Pressed
                    && outcome.is_none()
                    && let Some(play) = self.play.as_mut()
                    && play.mode() != parkan_world::play::Mode::OnFoot
                {
                    play.roll_back();
                    return;
                }
                if code == KeyCode::Escape && event.state == ElementState::Pressed {
                    // On foot while the mission is played, the key-down handler opens the game
                    // menu (748, `0x10070dea`), which shows the cursor.
                    if outcome.is_none()
                        && let Some(play) = self.play.as_mut()
                    {
                        play.game_menu();
                        return;
                    }
                    // `iron3d.dll:0x10070e2c`: once the outcome is recorded Esc leaves the mission.
                    if self.grabbed && outcome.is_none() {
                        self.grab(false)
                    } else {
                        self.leave = true;
                    }
                    return;
                }
                // `0x100711f0`: after a loss L opens the load-game screen, and R restarts the mission.
                if code == KeyCode::KeyL && event.state == ElementState::Pressed && outcome == Some(false) {
                    return self.leave_to_load();
                }
                if code == KeyCode::KeyR && event.state == ElementState::Pressed && outcome == Some(false) {
                    if let Err(e) = self.restart() {
                        notice::no_mission("the mission again", &e);
                        self.leave = true;
                    }
                    return;
                }
                let pressed = event.state == ElementState::Pressed;
                // Tab and the arrows work the help screen (`0x10067950`), a held one on and on.
                if pressed && let Some(hud) = self.hud.as_mut().filter(|h| h.cockpit.help.is_up()) {
                    let help = &mut hud.cockpit.help;
                    match code {
                        KeyCode::Tab | KeyCode::ArrowRight => return help.next(false),
                        KeyCode::ArrowLeft => return help.next(true),
                        KeyCode::ArrowUp => return help.scroll(-1),
                        KeyCode::ArrowDown => return help.scroll(1),
                        _ => {}
                    }
                }
                if self.play.is_some() {
                    match keyboard::scan_name(code) {
                        Some(scan) if !event.repeat => self.scan(scan, pressed),
                        Some(scan) if pressed => self.repeat(scan),
                        _ => {}
                    }
                } else if pressed {
                    self.held.insert(code);
                } else {
                    self.held.remove(&code);
                }
            }
            WindowEvent::CursorMoved { position, .. } => {
                self.cursor = [position.x as f32, position.y as f32];
                self.cursor_in = true;
                if let (Some(r), Some(hud)) = (self.running.as_ref(), self.hud.as_mut()) {
                    let space = hud_space(r.config.width, r.config.height, &self.args);
                    let at = space.layout(self.cursor, parkan_world::hud::Pin::TOP_LEFT);
                    let panel = &mut hud.cockpit.commander;
                    panel.cursor = Some(at);
                    // A drag held 0.35 s becomes a band, outside a route and a placement
                    // (`0x10071410`).
                    let route = self.play.as_ref().is_some_and(|p| {
                        p.commander.ghost.is_some()
                            || p.commander.pick_mode == parkan_world::pick::PickMode::Route
                    });
                    if let Some((since, anchor)) = self.left_down
                        && !route
                        && (panel.band.is_some()
                            || since.elapsed().as_secs_f64() > parkan_world::pick::BAND_HOLD_S)
                    {
                        panel.band = Some([space.layout(anchor, parkan_world::hud::Pin::TOP_LEFT), at]);
                    }
                }
            }
            // The game's cursor cannot leave its full screen; a window's can, and away from
            // the window it is against no edge.
            WindowEvent::CursorLeft { .. } => {
                self.cursor_in = false;
                if let Some(hud) = self.hud.as_mut() {
                    hud.cockpit.commander.cursor = None;
                }
            }
            WindowEvent::CursorEntered { .. } => self.cursor_in = true,
            WindowEvent::MouseInput { state, button, .. } => {
                let pressed = state == ElementState::Pressed;
                // No mouse button acts while a briefing plays (docs/21, "When it runs"): the left
                // press goes to the interface's handler, which swallows it while the objectives
                // screen is up, as it is throughout every briefing (`iron3d.dll:0x1008d6ef`); the
                // right press finds no band, pick mode, selection or open map to act on
                // (`0x1008fb00`); the right release and the wheel answer 0.
                if self.briefing.is_some() {
                    return;
                }
                // The click that brought the window back is no order and no shot. On foot it
                // takes the mouse, as any does there.
                if pressed && self.back.take().is_some_and(|back| back.elapsed() < CLICK_BACK) {
                    if !self.grabbed && self.play.as_ref().is_some_and(|p| !p.mode().shows_cursor()) {
                        self.grab(true);
                    }
                    return;
                }
                if let Some(play) = self.play.as_mut()
                    && let parkan_world::play::Mode::Factory(t) = play.mode()
                {
                    if pressed
                        && button == MouseButton::Left
                        && let Some(r) = self.running.as_ref()
                    {
                        let space = hud_space(r.config.width, r.config.height, &self.args);
                        let at = space.layout(self.cursor, parkan_world::hud::Pin::TOP_LEFT);
                        use parkan_world::cockpit::{designer, factory};
                        match self.hud.as_mut().map(|h| &mut h.cockpit) {
                            // A research centre's screen is the research panel (`0x10089ce0`).
                            Some(cockpit)
                                if play.units.get(t).is_some_and(|u| {
                                    u.type_word == parkan_world::selection::RESEARCH_CENTRE
                                }) =>
                            {
                                let click = cockpit.commander.research.click(play, at);
                                if click == parkan_world::cockpit::research::Click::Exit {
                                    play.roll_back();
                                }
                            }
                            // The designer, while it is up, takes the click (`0x10055ff0`).
                            Some(cockpit) if cockpit.designer.is_open() => {
                                let at = designer::layout_point(space, self.cursor);
                                cockpit.designer.click(play, at, &cockpit.strings);
                            }
                            cockpit => {
                                if let Some(click) = factory::click(play, t, at) {
                                    match (click, cockpit) {
                                        (factory::Click::Constructor, Some(cockpit)) => {
                                            if let Err(e) = cockpit.designer.open(play, t, &cockpit.strings) {
                                                fault!("cannot open the designer: {e:#}");
                                            }
                                        }
                                        _ => play.factory_click(t, click),
                                    }
                                }
                            }
                        }
                    }
                    return;
                }
                // The help screen takes the left button, in the game menu's place.
                if let (Some(play), Some(r), Some(hud)) =
                    (self.play.as_mut(), self.running.as_ref(), self.hud.as_mut())
                    && hud.cockpit.help.is_up()
                {
                    use parkan_world::cockpit::help::Click;
                    let space = hud_space(r.config.width, r.config.height, &self.args);
                    let at = space.layout(self.cursor, parkan_world::hud::Pin::CENTRE);
                    let help = &mut hud.cockpit.help;
                    match (button, pressed) {
                        (MouseButton::Left, false) => help.release(),
                        (MouseButton::Left, true) if help.click(at) == Click::Close => {
                            play.roll_back();
                        }
                        _ => {}
                    }
                    return;
                }
                // The game menu takes a left press on its buttons (its listener's slot 4,
                // `0x10065d00`, `0x10065a40`): Resume game closes it, Quit game leaves the mission.
                if let Some(play) = self.play.as_mut()
                    && play.mode() == parkan_world::play::Mode::GameMenu
                {
                    use parkan_world::cockpit::game_menu::{self, Button};
                    if pressed
                        && button == MouseButton::Left
                        && let Some(r) = self.running.as_ref()
                    {
                        let space = hud_space(r.config.width, r.config.height, &self.args);
                        let at = space.layout(self.cursor, parkan_world::hud::Pin::CENTRE);
                        if let Some(page) = self.hud.as_mut().and_then(|h| h.cockpit.saves.as_mut()) {
                            if let Some(asked) = page.click(at) {
                                self.saves_asked(asked);
                            }
                            return;
                        }
                        match game_menu::click(play, at) {
                            Some(Button::Resume) => {
                                play.roll_back();
                            }
                            Some(Button::Save) => return self.open_saves(),
                            Some(Button::Load) => return self.leave_to_load(),
                            Some(Button::Quit) => self.leave = true,
                            None => {}
                        }
                    }
                    // The right button's handler asks only the view state (`0x100716b0`), which
                    // the menu over a command view leaves at 2: it undoes what is open there.
                    if pressed
                        && button == MouseButton::Right
                        && play.view_mode().commands()
                        && let Some(hud) = self.hud.as_mut()
                    {
                        let cockpit = &mut hud.cockpit;
                        let undo = play.right_click(cockpit.commander.page, cockpit.map.open);
                        if undo.page_zero {
                            cockpit.commander.page = 0;
                        }
                        if undo.close_map {
                            cockpit.map.toggle();
                        }
                    }
                    return;
                }
                // Command mode keeps the cursor free. A press goes to the ghost while one is up,
                // else to the commander panel first (`0x1008d690`), then the world; a band is let
                // go on the way up; the right button undoes what is open (docs/42).
                if self.play.as_ref().is_some_and(|p| p.mode().commands()) {
                    self.command_mouse(button, pressed);
                    return;
                }
                if self.play.is_some() && pressed && !self.grabbed {
                    self.grab(true);
                    return;
                }
                if self.play.is_some() {
                    if let Some(scan) = keyboard::button_name(button) {
                        self.scan(scan, pressed);
                    }
                } else if button == MouseButton::Right {
                    self.looking = pressed;
                }
            }
            WindowEvent::MouseWheel { delta, .. } => {
                if let Some(hud) = self.hud.as_mut().filter(|h| h.cockpit.help.is_up()) {
                    let steps = self.wheel.turned(delta);
                    hud.cockpit.help.wheel(steps);
                }
            }
            WindowEvent::RedrawRequested => self.redraw(),
            _ => {}
        }
    }

    fn device_event(&mut self, event: DeviceEvent) {
        let DeviceEvent::MouseMotion { delta: (dx, dy) } = event else { return };
        if self.play.is_some() {
            if self.grabbed && self.briefing.is_none() {
                self.counts[0] += dx as f32;
                self.counts[1] += dy as f32;
            }
        } else if self.looking {
            self.camera.turn(dx as f32 * 0.004, dy as f32 * 0.004);
        }
    }
}

/// What a mission is, on the terminal.
fn describe(mission: &str, loaded: &scene::Loaded) {
    println!(
        "{mission}: map {}, {} objects, {} clans{}",
        loaded.mission.map_name(),
        loaded.mission.objects.len(),
        loaded.mission.clans.len(),
        loaded.hero.map_or(String::new(), |(p, r)| format!(
            ", hero at ({:.1}, {:.1}, {:.1}) facing {r:.3}",
            p.x, p.y, p.z
        )),
    );
}

fn main() -> ExitCode {
    let done = std::panic::catch_unwind(run);
    // Whatever went down, the window has gone with it by now.
    crash::tell();
    match done {
        Ok(_) if crash::over() => ExitCode::from(101),
        Err(_) => ExitCode::from(101),
        Ok(Ok(())) => {
            note!("closed");
            ExitCode::SUCCESS
        }
        Ok(Err(e)) => {
            fault!("Error: {e:?}");
            if crash::player() {
                dialog::report(&e);
            }
            ExitCode::FAILURE
        }
    }
}

fn run() -> Result<()> {
    if std::env::args().skip(1).any(|arg| arg == "--version") {
        println!("openparkan {VERSION}");
        return Ok(());
    }
    let mut args = args(std::env::args().skip(1))?;
    // A run with no window is a script's, and what it says is on its terminal: the log may be that
    // of a game being played beside it.
    if !args.headless && args.screenshot.is_none() && args.frames.is_none() {
        about::open_log();
        crash::watch(args.hands_off());
    }
    crash::on_purpose(&mut args.panic, true);
    let found = if args.choose_game { None } else { gamedir::find(args.game.as_deref()) };
    let Some(game) = found else {
        if let Some(dir) = &args.game {
            bail!("no Parkan install in {}", dir.display());
        }
        // Hands-off runs have nobody to ask.
        if !args.choose_game && (!args.opens_menus() || !args.keys.is_empty()) {
            bail!("no Parkan install found: pass --game DIR or set PARKAN_DIR");
        }
        let mut locating = locate::Locating::new(args);
        event_loop()?.run_app(&mut crash::Guarded(&mut locating))?;
        return locating.outcome();
    };
    if let (Some(out), true) = (&args.screenshot, args.menu.is_some()) {
        return menu_screenshot(&game, &args, out);
    }
    if let Some(seconds) = args.frames {
        return frames::measure(&game, &args, seconds);
    }
    if args.headless || args.screenshot.is_some() {
        return off_screen(&game, &args);
    }
    let mut program = program::Program::new(game, args)?;
    event_loop()?.run_app(&mut crash::Guarded(&mut program))?;
    program.outcome()
}

/// A run with no window: the mission played for `--ticks` and a `--screenshot` drawn off screen,
/// or with `--headless` and no screenshot, where it got to printed. A screenshot is drawn
/// whether or not `--headless` is given with it; with it the run's lines are printed as it
/// plays.
fn off_screen(game: &Path, args: &Args) -> Result<()> {
    let save = args.load.map(|slot| saves::Slots::players().numbered(slot)).transpose()?;
    let mission = save.as_ref().map_or(args.mission(), |save| &save.head.mission);
    let loaded = scene::load(game, mission)?;
    describe(mission, &loaded);
    if let Some(out) = &args.screenshot {
        return screenshot(&loaded, game, args, save.as_ref(), out);
    }
    let mut play =
        saves::open(game, &loaded, args, save.as_ref())?.context("the mission has no hero to play")?;
    rehearse(&mut play, &loaded, args);
    report(&play);
    Ok(())
}

fn event_loop() -> Result<EventLoop<()>> {
    let event_loop = EventLoop::new().context("openparkan found no screen to open its window on.")?;
    event_loop.set_control_flow(ControlFlow::Poll);
    Ok(event_loop)
}

#[cfg(test)]
mod tests {
    use super::*;

    const AWAY: std::time::Duration = std::time::Duration::from_millis(300);

    /// A mission with no window and no sound, a frame into it.
    fn opened(flags: &str) -> App {
        let game = gamedir::find(None).expect("a Parkan install: set PARKAN_DIR");
        let args = args(flags.split(' ').map(str::to_owned)).unwrap();
        let mut app = App::load(&game, &args, args.mission(), None, &mut |_| {}).unwrap();
        app.last = Instant::now();
        app.window_event(WindowEvent::RedrawRequested);
        app
    }

    fn played(app: &App) -> f64 {
        app.play.as_ref().unwrap().hero.time_ms
    }

    #[test]
    #[ignore = "needs the game install"]
    fn a_mission_whose_window_is_left_stands_still_and_goes_on_from_there() {
        let mut app = opened("--silent --skip-briefing --hold SCAN_W");
        app.stand_still(true);
        let before = played(&app);
        std::thread::sleep(AWAY);
        app.window_event(WindowEvent::RedrawRequested);
        assert_eq!(played(&app), before, "no tick of it was played");
        // Nor are the ticks that were not played owed.
        let (clock, owed) = (app.started.elapsed(), app.owed);
        app.stand_still(false);
        assert!(clock - app.started.elapsed() > AWAY - std::time::Duration::from_millis(20));
        app.window_event(WindowEvent::RedrawRequested);
        assert!(played(&app) - before < AWAY.as_secs_f64() * 1000.0 / 2.0 + owed);
        std::thread::sleep(std::time::Duration::from_millis(50));
        app.window_event(WindowEvent::RedrawRequested);
        assert!(played(&app) > before, "and it goes on");
    }

    /// Alt+Enter and Alt+Tab: their Alt's up may come to another window, and held on it would make
    /// the next W the page of warbots.
    #[test]
    #[ignore = "needs the game install"]
    fn the_alt_that_switched_the_window_or_left_it_holds_no_chord() {
        use parkan_world::keys::ALT;
        let mut app = opened("--silent --skip-briefing");
        app.scan(ALT, true);
        assert!(app.scans.contains(ALT));
        app.release_keys();
        assert!(app.scans.is_empty(), "as the window is switched");
        app.scan(ALT, true);
        app.window_event(WindowEvent::Focused(false));
        assert!(app.scans.is_empty(), "as it is left");
    }

    /// The picture `--screenshot` writes with `flags`: its width and its RGBA bytes.
    fn screenshot_of(name: &str, flags: &str) -> (usize, Vec<u8>) {
        let game = gamedir::find(None).expect("a Parkan install: set PARKAN_DIR");
        let out = std::env::temp_dir().join(format!("openparkan-{name}-{}.png", std::process::id()));
        let mut args = args(flags.split(' ').map(str::to_owned)).unwrap();
        args.screenshot = Some(out.clone());
        let loaded = scene::load(&game, args.mission()).unwrap();
        screenshot(&loaded, &game, &args, None, &out).unwrap();
        let mut reader = png::Decoder::new(std::io::BufReader::new(std::fs::File::open(&out).unwrap()))
            .read_info()
            .unwrap();
        let mut pixels = vec![0; reader.output_buffer_size().unwrap()];
        let frame = reader.next_frame(&mut pixels).unwrap();
        std::fs::remove_file(&out).unwrap();
        assert_eq!(frame.color_type, png::ColorType::Rgba);
        (frame.width as usize, pixels)
    }

    /// `--headless` with `--screenshot` writes the picture too, drawn off screen. It wrote none
    /// before, so a run of `--headless --tap 2:SCAN_H --outer 1` left whatever picture was
    /// already at that path, a cockpit's. With the sight level the outer camera has the hero in
    /// its frame, from behind and beside it, and camouflage changes its skin to the ground's:
    /// 43,648 of the left half's 345,600 pixels differ by more than 30 between the two
    /// (docs/07-objects.md, "What a camouflaged machine wears").
    #[test]
    #[ignore = "needs the game install"]
    fn a_headless_run_writes_its_screenshot_and_the_outer_camera_shows_the_camouflaged_hero() {
        let game = gamedir::find(None).expect("a Parkan install: set PARKAN_DIR");
        let picture = |camouflage: &str| {
            let out = std::env::temp_dir().join(format!(
                "openparkan-outer{}-{}.png",
                camouflage.len(),
                std::process::id()
            ));
            let flags = format!(
                "--mission MISSIONS/CAMPAIGN/CAMPAIGN.00/Mission.01 --skip-briefing --silent --headless \
                 --sight-level --ticks 60 --outer 1 --size 960x720{camouflage}"
            );
            let mut args = args(flags.split_whitespace().map(str::to_owned)).unwrap();
            args.screenshot = Some(out.clone());
            off_screen(&game, &args).unwrap();
            let mut reader = png::Decoder::new(std::io::BufReader::new(std::fs::File::open(&out).unwrap()))
                .read_info()
                .unwrap();
            let mut pixels = vec![0; reader.output_buffer_size().unwrap()];
            reader.next_frame(&mut pixels).unwrap();
            std::fs::remove_file(&out).unwrap();
            pixels
        };
        let (worn, own) = (picture(" --tap 2:SCAN_H"), picture(""));
        let differ = (0..720usize)
            .flat_map(|y| (0..480usize).map(move |x| (y * 960 + x) * 4))
            .filter(|&i| (0..3).any(|c| worn[i + c].abs_diff(own[i + c]) > 30))
            .count();
        assert!(differ > 40_000, "the hero's skin changes in the frame: {differ}");
    }

    /// C02 M03's briefing at 10 s looks 486 m across at the plant `s_tree_06` placed at
    /// (1042.1, 1043.9) at scale 4, past the fog's end of 465: its leaf is the fog colour but for
    /// a few units, as the recording's is ("Part 4", Qqs8_i9IeUU, 0:42), and a screenshot shows
    /// it so. It used to keep the frame's alpha, the leaf's texels', and a viewer laid it over
    /// white (docs/10-sky.md, "Fog").
    #[test]
    #[ignore = "needs the game install"]
    fn c02_m03s_briefing_plant_is_fogged_into_the_sky_in_a_screenshot_too() {
        let flags = "--mission MISSIONS/CAMPAIGN/CAMPAIGN.02/Mission.03 --briefing-at 10 --size 1024x768";
        let (width, pixels) = screenshot_of("plant", flags);
        assert!(
            pixels.as_chunks::<4>().0.iter().all(|p| p[3] == u8::MAX),
            "the window's picture has no alpha"
        );
        let mean = |x0: usize, y0: usize, x1: usize, y1: usize| {
            let mut sum = [0.0f32; 3];
            for (x, y) in (y0..y1).flat_map(|y| (x0..x1).map(move |x| (x, y))) {
                let at = (y * width + x) * 4;
                (0..3).for_each(|c| sum[c] += f32::from(pixels[at + c]));
            }
            sum.map(|s| s / ((x1 - x0) * (y1 - y0)) as f32)
        };
        // The leaf, and the fog beside it: the recording's are (106, 146, 36) and (108, 152, 38).
        let (leaf, fog) = (mean(462, 255, 508, 305), mean(560, 255, 620, 305));
        for c in 0..3 {
            assert!(leaf[c] <= fog[c] && fog[c] - leaf[c] < 10.0, "{leaf:?} against {fog:?}");
        }
        assert!(fog[1] - leaf[1] > 2.0, "the leaf shows, faintly: {leaf:?} against {fog:?}");
    }

    /// C01 M01's briefing at 73.5 s looks south over the stacks, where the sky is `NEBULA_1.0`
    /// alone. The sky's update slides its coordinates by (*t* mod 300 s) ÷ 300 along both axes
    /// (docs/10-sky.md, "The layers drift"), and three boxes of that sky come within 12 levels
    /// of the recording's at 77.5 s ("tricky tellus prologue and mission 1", GOg6Dy_K-F8),
    /// (168, 84, 171), (132, 46, 135) and (93, 7, 61), where the unslid cap put (141, 62, 147),
    /// (101, 10, 66) and (119, 32, 92).
    #[test]
    #[ignore = "needs the game install"]
    fn the_prologues_nebula_has_slid_a_quarter_of_its_tile_by_73_s() {
        let flags = "--mission MISSIONS/CAMPAIGN/CAMPAIGN.01/Mission.01 --briefing-at 73.5 --size 960x720";
        let (width, pixels) = screenshot_of("nebula", flags);
        let mean = |x0: usize, y0: usize, x1: usize, y1: usize| {
            let mut sum = [0.0f32; 3];
            for (x, y) in (y0..y1).flat_map(|y| (x0..x1).map(move |x| (x, y))) {
                let at = (y * width + x) * 4;
                (0..3).for_each(|c| sum[c] += f32::from(pixels[at + c]));
            }
            sum.map(|s| s / ((x1 - x0) * (y1 - y0)) as f32)
        };
        let boxes = [
            ((260, 118, 360, 132), [168.0, 84.0, 171.0]),
            ((600, 118, 760, 140), [132.0, 46.0, 135.0]),
            ((780, 118, 950, 140), [93.0, 7.0, 61.0]),
        ];
        for ((x0, y0, x1, y1), seen) in boxes {
            let drawn = mean(x0, y0, x1, y1);
            assert!(
                (0..3).all(|c| (drawn[c] - seen[c]).abs() < 12.0),
                "{drawn:?} against the recording's {seen:?}"
            );
        }
    }

    /// Mission 04's hero on its Teleport's pod room floor: camouflaged, it wears the floor's
    /// `B_COMP_4G`, whose diffuse is black, and its own panel's figure is its green, 127, held up
    /// to the scene colour and nothing more -- flat, as the recording's is at 409 s ("training
    /// mission 4 teleport", xoPlGMdKVSY), its camouflage lamp lit. In its own skin it is lit
    /// (docs/10-sky.md, "The scene colour is a floor under every lit vertex").
    #[test]
    #[ignore = "needs the game install"]
    fn a_camouflaged_hero_on_the_pod_rooms_glowing_floor_is_a_flat_figure_on_its_panel() {
        let flags = "--mission MISSIONS/CAMPAIGN/CAMPAIGN.00/Mission.04 --skip-briefing \
                     --at 1178.3,1238.9,0.74,104 --ticks 20 --size 640x480";
        let figure = |camouflage: &str| {
            let (width, pixels) = screenshot_of("pod", &format!("{flags}{camouflage}"));
            // The figure's pixels in the own panel, (503, 315)-(631, 443), apart from the dial's.
            let mut channels = [Vec::new(), Vec::new(), Vec::new()];
            for (x, y) in (330..440).flat_map(|y| (520..615).map(move |x| (x, y))) {
                let p = &pixels[(y * width + x) * 4..][..3];
                if p[0] > 70 && p[1] > 100 {
                    (0..3).for_each(|c| channels[c].push(p[c]));
                }
            }
            channels.map(|mut v| {
                v.sort_unstable();
                [v[v.len() / 2], v[v.len() * 95 / 100]]
            })
        };
        let [r, g, b] = figure(" --tap 2:SCAN_H");
        // At the clock's start, 01:30, the scene colour is (104, 57, 86).
        assert!(g[0].abs_diff(127) <= 2 && g[1].abs_diff(127) <= 3, "flat green: {g:?}");
        assert!(r[0].abs_diff(104) <= 2 && b[0].abs_diff(86) <= 3, "the scene's red and blue: {r:?} {b:?}");
        let [_, g, _] = figure("");
        assert!(g[0] > 150, "in its own skin its lights reach it: {g:?}");
    }

    /// Five seconds of Mission 01's briefing, then Esc: the cockpit's sky stands five seconds on,
    /// as the game's does, whose clock is `World3D.dll`'s game time and which nothing in the
    /// briefing pauses (docs/10-sky.md, "Where the clock starts"). The recording's prologue
    /// puts its sky 3.5 to 4.0 s past the briefing's camera, its loading counted.
    #[test]
    #[ignore = "needs the game install"]
    fn the_cockpit_opens_on_the_sky_the_briefing_has_carried_on_to() {
        let mut app = opened("--silent --mission MISSIONS/CAMPAIGN/CAMPAIGN.00/Mission.01");
        let frame = std::time::Duration::from_millis(200);
        for _ in 0..25 {
            app.last -= frame;
            if let Some(clock) = app.briefing_clock.as_mut() {
                *clock -= frame;
            }
            app.window_event(WindowEvent::RedrawRequested);
        }
        assert!(app.briefing.is_some(), "its 98 s are not over");
        app.briefing.as_mut().unwrap().flythrough.skip();
        app.window_event(WindowEvent::RedrawRequested);
        assert!(app.briefing.is_none(), "Esc ends it");
        let seconds = app.sky_seconds();
        assert!((seconds - 5.0).abs() < 0.3, "the sky's clock at {seconds} s");
    }

    #[test]
    #[ignore = "needs the game install"]
    fn a_briefing_whose_window_is_left_says_none_of_it_to_nobody() {
        let mut app = opened("--silent --mission MISSIONS/CAMPAIGN/CAMPAIGN.00/Mission.01");
        let told = |app: &App| app.briefing_clock.expect("a briefing runs").elapsed();
        app.stand_still(true);
        let before = told(&app);
        std::thread::sleep(AWAY);
        app.stand_still(false);
        assert!(told(&app).abs_diff(before) < AWAY / 2);
        // Standing still twice, or going on twice, is once.
        app.stand_still(false);
        assert!(app.away.is_none() && told(&app).abs_diff(before) < AWAY / 2);
    }
}
