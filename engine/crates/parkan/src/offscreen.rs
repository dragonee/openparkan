//! The program worked as its window works it, with no window: for the tests of its own path.

use std::path::PathBuf;
use std::time::{Duration, Instant};

use parkan_formats::gamedir;
use winit::event::WindowEvent;

use crate::program::Program;
use crate::saves::Slots;
use crate::{App, Running, TICK_MS};

const SIZE: (u32, u32) = (640, 480);

/// A folder of the test's own, empty.
pub fn folder(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("openparkan-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    dir
}

/// The program with `flags` on its command line, without sound and opened, and the folder in
/// place of the player's that it keeps its wins and its saves in.
pub fn program(name: &str, flags: &str) -> (Program, PathBuf) {
    let game = gamedir::find(None).expect("a Parkan install: set PARKAN_DIR");
    let own = folder(name);
    let args = flags.split(' ').chain(["--silent"]).filter(|f| !f.is_empty()).map(str::to_owned);
    let mut program = Program::new(game, crate::args(args).unwrap()).unwrap();
    program.keep_in(own.join("wins.ini"), Slots::at(own.clone()));
    program.show(Running::unseen(SIZE).unwrap()).unwrap();
    (program, own)
}

/// One frame of the mission's window, `ticks` of play in it and no more, whatever the clock says.
pub fn frame(program: &mut Program, ticks: usize) {
    let app = program.app();
    app.last = Instant::now() + Duration::from_secs(3600);
    app.owed = TICK_MS * (ticks as f64 + 0.5);
    program.mission_event(WindowEvent::RedrawRequested).unwrap();
}

/// So many seconds of play, fifteen frames to each.
pub fn play_for(program: &mut Program, seconds: usize) {
    for _ in 0..seconds * 15 {
        frame(program, 4);
    }
}

/// The last frame's picture; and all of its world from far above, its sprites standing as that
/// frame's eye has them.
pub fn pictures(app: &mut App) -> [Vec<u8>; 2] {
    let above = crate::top_down(&app.world.terrain, SIZE.0 as f32 / SIZE.1 as f32);
    let through = app.view_proj.expect("a frame was drawn");
    let r = app.running.as_mut().expect("entered");
    [through, above].map(|through| parkan_render::capture(&r.gpu, &mut r.renderer, SIZE, through).unwrap())
}

/// What `--screenshot` draws with `flags` beside it, [`SIZE`] in RGBA.
pub fn screenshot(name: &str, flags: &str) -> Vec<u8> {
    let game = gamedir::find(None).expect("a Parkan install: set PARKAN_DIR");
    let own = folder(name);
    std::fs::create_dir_all(&own).unwrap();
    let args = crate::args(format!("{flags} --size {}x{}", SIZE.0, SIZE.1).split(' ').map(str::to_owned));
    let args = args.unwrap();
    let loaded = crate::scene::load(&game, args.mission()).unwrap();
    let out = own.join("picture.png");
    crate::screenshot(&loaded, &game, &args, None, &out).unwrap();
    let file = std::io::BufReader::new(std::fs::File::open(&out).unwrap());
    let mut reader = png::Decoder::new(file).read_info().unwrap();
    let mut pixels = vec![0; reader.output_buffer_size().unwrap()];
    reader.next_frame(&mut pixels).unwrap();
    std::fs::remove_dir_all(&own).unwrap();
    pixels
}

/// How many of the two pictures' pixels differ.
pub fn differing(a: &[u8], b: &[u8]) -> usize {
    assert_eq!(a.len(), b.len());
    a.chunks(4).zip(b.chunks(4)).filter(|(a, b)| a != b).count()
}
