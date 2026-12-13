//! A mission worked as its window works it, with no window: for the tests of [`App`]'s own path.

use std::time::{Duration, Instant};

use parkan_formats::gamedir;
use winit::event::WindowEvent;

use crate::{App, Running, TICK_MS};

const SIZE: (u32, u32) = (640, 480);

/// The mission `flags` name, entered.
pub fn app(flags: &str) -> App {
    let game = gamedir::find(None).expect("a Parkan install: set PARKAN_DIR");
    let args = crate::args(flags.split(' ').chain(["--silent"]).map(str::to_owned)).unwrap();
    let mission = args.mission().to_owned();
    let mut app = App::load(&game, &args, &mission, None, &mut |_| {}).unwrap();
    crate::program::enter(&mut app, Running::unseen(SIZE).unwrap()).unwrap();
    app
}

/// One frame of the window, `ticks` of play in it and no more, whatever the clock says.
pub fn frame(app: &mut App, ticks: usize) {
    app.last = Instant::now() + Duration::from_secs(3600);
    app.owed = TICK_MS * (ticks as f64 + 0.5);
    app.window_event(WindowEvent::RedrawRequested);
}

/// So many seconds of play, fifteen frames to each.
pub fn play_for(app: &mut App, seconds: usize) {
    for _ in 0..seconds * 15 {
        frame(app, 4);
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

/// How many of the two pictures' pixels differ.
pub fn differing(a: &[u8], b: &[u8]) -> usize {
    assert_eq!(a.len(), b.len());
    a.chunks(4).zip(b.chunks(4)).filter(|(a, b)| a != b).count()
}
