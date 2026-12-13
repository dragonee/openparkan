//! The program in its window: the menus, the loading screen, and the mission between them, as
//! the game's executable runs its shell and its game by turns (`iron_3d.exe:0x401190`, docs/34,
//! "After the outcome").

use std::path::PathBuf;
use std::time::{Duration, Instant};

use anyhow::{Context, Error, Result};
use parkan_formats::note;
use parkan_world::shell::loading::{Loading, Step};
use parkan_world::shell::missions::Wins;
use parkan_world::shell::{Event, Key, Picture, Played, Video};
use winit::application::ApplicationHandler;
use winit::event::{DeviceEvent, DeviceId, ElementState, MouseButton, WindowEvent};
use winit::event_loop::{ActiveEventLoop, ControlFlow};
use winit::keyboard::{KeyCode, PhysicalKey};
use winit::window::WindowId;

use crate::frames::Meter;
use crate::menu::{self, Menu, Pressed};
use crate::mouse::Hold;
use crate::window::{Heard, Opening};
use crate::{App, Args, Running, crash, health, notice, prefs};

const TITLE: &str = "parkan";

/// What the window shows.
enum Stage {
    /// The menus, which have the window; none until it is open.
    Menus(Option<Box<(Menu, Running)>>),
    /// A mission, which has the window once there is one, and its path.
    Mission(Box<App>, String),
    /// Nothing more: the program is closing.
    Over,
}

pub struct Program {
    game: PathBuf,
    args: Args,
    stage: Stage,
    /// Missions are started from the menus, and come back to them.
    menus: bool,
    /// The missions won, kept or not, and the file they are kept in.
    wins: Wins,
    wins_file: Option<PathBuf>,
    /// The win of the mission being played has been kept.
    win_kept: bool,
    /// When the window opened, which `--keys` count from, and what `--trace` last said it shows.
    opened: Option<Instant>,
    shown: String,
    meter: Meter,
    /// `--keys` work the menus, and the mouse does not.
    hands_off: bool,
    /// What closed the program, if it was not the player.
    failed: Option<Error>,
}

/// The loading screen between a menu and a mission: each step done is drawn and shown.
struct Loader<'a> {
    menu: &'a mut Menu,
    running: &'a mut Running,
    at: Loading,
    /// When the last line was shown.
    shown: Instant,
}

/// The least a line is up before the next. The whole load takes this engine a fifth of a second,
/// too short to see; the recording's fifteen lines come in 0.43 s.
const LINE: Duration = Duration::from_millis(29);

impl Loader<'_> {
    fn show(&mut self) {
        let size = self.running.size();
        self.menu.draw_loading(&mut self.running.renderer, &self.running.gpu, size, &self.at);
        self.running.show(glam::Mat4::IDENTITY);
    }

    fn done(&mut self, step: Step) {
        std::thread::sleep(LINE.saturating_sub(self.shown.elapsed()));
        self.at.done(step, self.menu.shell.strings());
        self.show();
        self.shown = Instant::now();
    }
}

impl Program {
    /// The menus, or the mission the command line names, loaded before the window opens.
    pub fn new(game: PathBuf, args: Args) -> Result<Program> {
        note!("game: {}", game.display());
        notice::look_over(&game);
        let menus = args.opens_menus();
        if let Some(name) = &args.menu {
            menu::screen(name).with_context(|| format!("--menu: no screen {name}"))?;
        }
        let stage = if menus {
            Stage::Menus(None)
        } else {
            let mission = args.mission().to_owned();
            let app = App::load(&game, &args, &mission, None, &mut |_| {});
            Stage::Mission(Box::new(app.with_context(|| notice::damaged(&game))?), mission)
        };
        let hands_off = !args.keys.is_empty();
        let wins_file = prefs::dispatcher(&game, args.save_to_game);
        let mut wins = prefs::wins(wins_file.as_deref());
        wins.all |= args.all_missions;
        let (opened, shown, meter, failed) = (None, String::new(), Meter::default(), None);
        let win_kept = false;
        Ok(Program {
            game,
            args,
            stage,
            menus,
            wins,
            wins_file,
            win_kept,
            opened,
            shown,
            meter,
            hands_off,
            failed,
        })
    }

    /// The window and what draws in it, once it is open.
    fn running(&self) -> Option<&Running> {
        match &self.stage {
            Stage::Menus(shown) => shown.as_ref().map(|shown| &shown.1),
            Stage::Mission(app, _) => app.running.as_ref(),
            Stage::Over => None,
        }
    }

    /// How it went, once the event loop is over.
    pub fn outcome(self) -> Result<()> {
        self.failed.map_or(Ok(()), Err)
    }

    /// The window opens on what is to be shown.
    fn open(&mut self, event_loop: &ActiveEventLoop) -> Result<()> {
        // The first time, before the player has said, it is a window.
        let (fullscreen, size) = prefs::window();
        let fullscreen = self.args.fullscreen.or(fullscreen).unwrap_or(false);
        let opening = Opening { fullscreen, size, attended: !self.args.unattended() };
        let running = Running::open(event_loop, TITLE, &opening).context(health::NEEDS)?;
        if running.gpu.adapter.get_info().device_type == wgpu::DeviceType::Cpu {
            notice::post(health::NO_CARD.to_owned());
        }
        self.opened = Some(Instant::now());
        match &mut self.stage {
            Stage::Menus(shown @ None) => {
                *shown = Some(menus(&self.game, &self.args, running, &self.wins, None)?);
            }
            Stage::Mission(app, _) if app.running.is_none() => {
                enter(app, running).with_context(|| notice::damaged(&self.game))?;
            }
            _ => {}
        }
        Ok(())
    }

    fn running_mut(&mut self) -> Option<&mut Running> {
        match &mut self.stage {
            Stage::Menus(Some(shown)) => Some(&mut shown.1),
            Stage::Mission(app, _) => app.running.as_mut(),
            _ => None,
        }
    }

    /// Between a window and fullscreen, which is kept.
    fn switch_fullscreen(&mut self) {
        let Some(running) = self.running_mut() else { return };
        let on = running.desk.switch();
        if self.args.trace {
            eprintln!("window: fullscreen {on}");
        }
        if let Err(e) = prefs::keep_window(Some(on), None) {
            notice::not_kept("whether the window is fullscreen", &e);
        }
        match &mut self.stage {
            // The ups of what is held can be lost while the system has the window.
            Stage::Mission(app, _) => app.release_keys(),
            Stage::Menus(Some(shown)) => shown.0.shell.fullscreen(on),
            _ => {}
        }
    }

    /// The window is about to go: what the player made of it is kept.
    fn keep_window(&mut self) {
        let Some(running) = self.running() else { return };
        let (fullscreen, size) = running.desk.changed();
        if let Err(e) = prefs::keep_window(fullscreen, size) {
            notice::not_kept("the window's size", &e);
        }
    }

    /// The screen is black: the mission at `mission` is loaded under the loading screen and
    /// takes the window. One that will not load goes back to the menus.
    fn start(&mut self, mission: String) -> Result<()> {
        let Stage::Menus(shown) = &mut self.stage else { return Ok(()) };
        let Some((mut menu, mut running)) = shown.take().map(|shown| *shown) else { return Ok(()) };
        notice::clear();
        // `--level` is where the menu starts; what the player picks there holds from then on.
        self.args.level = Some(menu.shell.settings().level);
        let args = self.args.clone();
        let audio = menu.take_audio();
        let at = Loading::new(menu.shell.strings());
        let mut loader = Loader { menu: &mut menu, running: &mut running, at, shown: Instant::now() };
        loader.show();
        let loaded = crash::contained(|| {
            let mut app = App::load(&self.game, &args, &mission, audio, &mut |step| loader.done(step))?;
            // The loading screen keeps the menus' renderer until the mission's is ready.
            let mut renderer = app.renderer(&loader.running.gpu, loader.running.config.format);
            loader.done(Step::Upload);
            app.open_hud(&mut renderer, &loader.running.gpu)?;
            loader.done(Step::Gui);
            loader.done(Step::Done);
            Ok((app, renderer))
        });
        match loaded {
            Ok((mut app, renderer)) => {
                running.renderer = renderer;
                app.enter(running);
                self.win_kept = false;
                self.stage = Stage::Mission(Box::new(app), mission);
            }
            Err(e) => {
                notice::no_mission(&mission, &e);
                let played = Some(Played { path: &mission, onward: false });
                self.stage = Stage::Menus(Some(menus(&self.game, &self.args, running, &self.wins, played)?));
            }
        }
        Ok(())
    }

    /// What the window hands the mission being played, its win kept as it comes.
    fn mission_event(&mut self, event: WindowEvent) {
        let Stage::Mission(app, _) = &mut self.stage else { return };
        app.window_event(event);
        if app.won_for_good() {
            self.keep_win();
        }
    }

    /// The program closes, whichever way: by its window's button, by the system, or with nothing
    /// more to show. A win a failure could still have replaced is kept now.
    fn close(&mut self) {
        if matches!(&self.stage, Stage::Mission(app, _) if app.won()) {
            self.keep_win();
        }
    }

    /// The mission being played is won: that is kept, once.
    fn keep_win(&mut self) {
        let Stage::Mission(_, mission) = &self.stage else { return };
        if std::mem::replace(&mut self.win_kept, true) {
            return;
        }
        self.wins.add(mission);
        if let Err(e) = prefs::keep_win(self.wins_file.as_deref(), mission) {
            notice::not_kept("the win", &e);
        }
    }

    /// The mission has been left: it is back to the menus it was started from, on its row or the
    /// next one's, or out.
    fn leave(&mut self, event_loop: &ActiveEventLoop) -> Result<()> {
        if !self.menus {
            self.keep_window();
        }
        let Stage::Mission(app, mission) = &mut self.stage else { return Ok(()) };
        let won = app.won();
        note!("mission left, {}", app.standing());
        let (Some(mut running), true) = (app.running.take(), self.menus) else {
            self.stage = Stage::Over;
            event_loop.exit();
            return Ok(());
        };
        let mission = std::mem::take(mission);
        // Everything of the mission's goes first, its sounds with it.
        self.stage = Stage::Menus(None);
        running.desk.mouse.hold(Hold::Free);
        let played = Some(Played { path: &mission, onward: won && !self.args.same_row });
        self.stage = Stage::Menus(Some(menus(&self.game, &self.args, running, &self.wins, played)?));
        Ok(())
    }

    /// `--keys` that are due, and `--trace` of what the window shows.
    fn rehearse(&mut self) {
        if self.args.panic.take_if(|here| here == "device").is_some()
            && let Some(running) = self.running()
        {
            running.gpu.device.destroy();
        }
        crash::on_purpose(&mut self.args.panic, false);
        let Some(opened) = self.opened else { return };
        let now = opened.elapsed().as_secs_f64() * 1000.0;
        while let Some(&(at, key)) = self.args.keys.first()
            && at <= now
        {
            self.args.keys.remove(0);
            let Pressed::Key(key) = key else {
                self.switch_fullscreen();
                continue;
            };
            match &mut self.stage {
                Stage::Menus(Some(shown)) => shown.0.key(key),
                Stage::Mission(app, _) if key == Key::Escape => match app.briefing.as_mut() {
                    Some(briefing) => briefing.flythrough.skip(),
                    None => app.leave = true,
                },
                _ => {}
            }
        }
        if self.args.trace {
            let shown = match &self.stage {
                Stage::Menus(Some(shown)) => {
                    let shell = &shown.0.shell;
                    let leaving = if shell.leaving() { ", going black" } else { "" };
                    format!("menus {:?}, on {:?}{leaving}", shell.screen(), shell.focus())
                }
                Stage::Mission(app, path) => {
                    format!("{path}, {}", if app.briefing.is_some() { "its briefing" } else { "its play" })
                }
                _ => "nothing".to_owned(),
            };
            if shown != self.shown {
                eprintln!("{now:7.0} ms: {shown}");
                self.shown = shown;
            }
        }
    }

    /// What the menus or the mission make of an event.
    fn tell(&mut self, event_loop: &ActiveEventLoop, event: WindowEvent) {
        let done = match &mut self.stage {
            Stage::Menus(_) => self.menu_event(event_loop, event),
            Stage::Mission(..) => {
                self.mission_event(event);
                match &self.stage {
                    Stage::Mission(app, _) if app.leave => self.leave(event_loop),
                    _ => Ok(()),
                }
            }
            Stage::Over => Ok(()),
        };
        if let Err(e) = done {
            self.failed = Some(e);
            event_loop.exit();
        }
    }

    /// The window's own cursor has moved, which the system says nothing of.
    fn point(&mut self, event_loop: &ActiveEventLoop) {
        if let Some(position) = self.running_mut().and_then(|r| r.desk.mouse.news()) {
            self.tell(event_loop, WindowEvent::CursorMoved { device_id: DeviceId::dummy(), position });
        }
    }

    fn menu_event(&mut self, event_loop: &ActiveEventLoop, event: WindowEvent) -> Result<()> {
        let Stage::Menus(Some(shown)) = &mut self.stage else { return Ok(()) };
        let (menu, running) = &mut **shown;
        if !self.hands_off && menu.controls_event(&event) {
            return Ok(());
        }
        match event {
            WindowEvent::Resized(size) => {
                running.resize(size);
                menu.shell.window(running.desk.size());
            }
            // It may be another monitor it is on now.
            WindowEvent::Moved(_) => menu.shell.video.sizes = running.desk.sizes(),
            WindowEvent::CursorMoved { .. } | WindowEvent::MouseInput { .. } if self.hands_off => {}
            WindowEvent::CursorMoved { position, .. } => {
                menu.moved([position.x as f32, position.y as f32], running.size());
            }
            WindowEvent::CursorLeft { .. } => menu.cursor = None,
            WindowEvent::MouseInput { state, button: MouseButton::Left, .. } => {
                menu.button(state == ElementState::Pressed, running.size());
            }
            WindowEvent::KeyboardInput { event, .. } if event.state == ElementState::Pressed => {
                let PhysicalKey::Code(code) = event.physical_key else { return Ok(()) };
                let key = match code {
                    KeyCode::ArrowUp => Some(Key::Up),
                    KeyCode::ArrowDown => Some(Key::Down),
                    KeyCode::ArrowLeft => Some(Key::Left),
                    KeyCode::ArrowRight => Some(Key::Right),
                    _ if event.repeat => None,
                    KeyCode::Enter | KeyCode::NumpadEnter | KeyCode::Space => Some(Key::Enter),
                    KeyCode::Escape => Some(Key::Escape),
                    _ => None,
                };
                if let Some(key) = key {
                    menu.key(key);
                }
            }
            WindowEvent::RedrawRequested => {
                running.desk.mouse.hold(if running.desk.keeps_mouse() { Hold::Point } else { Hold::Free });
                let size = running.size();
                menu.draw(&mut running.renderer, &running.gpu, size);
                running.show(glam::Mat4::IDENTITY);
                for event in menu.frame() {
                    match event {
                        Event::Start(mission) => return self.start(mission),
                        Event::See(picture) => running.desk.be(picture.fullscreen, picture.window),
                        Event::KeepPicture(picture) => {
                            running.desk.be(picture.fullscreen, picture.window);
                            if let Err(e) = prefs::keep_picture(&picture) {
                                notice::not_kept("the picture's settings", &e);
                            }
                        }
                        Event::Quit => {
                            self.keep_window();
                            self.stage = Stage::Over;
                            event_loop.exit();
                            return Ok(());
                        }
                        _ => {}
                    }
                }
            }
            _ => {}
        }
        Ok(())
    }
}

/// The menus in that window, open as far as `wins` go: from the start on the screen `--menu`
/// names, after the mission `played` on the row it leads to.
fn menus(
    game: &std::path::Path,
    args: &Args,
    mut running: Running,
    wins: &Wins,
    played: Option<Played>,
) -> Result<Box<(Menu, Running)>> {
    let mut settings = prefs::load(game);
    settings.level = args.level.map_or(settings.level, |l| l.min(2));
    let video = Video {
        adapter: running.gpu.adapter.get_info().name,
        size: running.size(),
        sizes: running.desk.sizes(),
        picture: Picture {
            fullscreen: running.desk.fullscreen(),
            window: running.desk.size(),
            ..prefs::picture(game)
        },
    };
    // `rand()`'s low three bits (`iron3d.dll:0x1005c1b1`).
    let pick = crate::clock_seed() as usize % 8;
    let mut menu =
        Menu::open(game, settings, video, wins.clone(), played, args.stretch_hud, pick, !args.silent)
            .with_context(|| notice::damaged(game))?;
    if !args.game_keys {
        menu.open_controls();
    }
    if let (Some((screen, _)), None) = (args.menu.as_deref().and_then(menu::screen), played) {
        menu.shell.go(screen);
    }
    running.renderer = menu.renderer(&running.gpu, running.config.format);
    if let Some(window) = &running.window {
        window.set_title(TITLE);
    }
    // The menus draw their own cursor.
    running.desk.mouse.show(false);
    Ok(Box::new((menu, running)))
}

/// `app` takes the window, its world and its HUD uploaded.
pub fn enter(app: &mut App, mut running: Running) -> Result<()> {
    let mut renderer = app.renderer(&running.gpu, running.config.format);
    app.open_hud(&mut renderer, &running.gpu)?;
    running.renderer = renderer;
    app.enter(running);
    Ok(())
}

impl ApplicationHandler for Program {
    fn resumed(&mut self, event_loop: &ActiveEventLoop) {
        let opened = match &self.stage {
            Stage::Menus(shown) => shown.is_some(),
            Stage::Mission(app, _) => app.running.is_some(),
            Stage::Over => true,
        };
        if !opened && let Err(e) = self.open(event_loop) {
            self.failed = Some(e);
            event_loop.exit();
        }
    }

    fn window_event(&mut self, event_loop: &ActiveEventLoop, _id: WindowId, event: WindowEvent) {
        if matches!(event, WindowEvent::CloseRequested) {
            return event_loop.exit();
        }
        if self.args.trace
            && let WindowEvent::Resized(size) = event
            && let Some(running) = self.running()
        {
            let mode = if running.desk.fullscreen() { "fullscreen" } else { "a window" };
            eprintln!("window: {}x{}, {mode}", size.width, size.height);
        }
        match self.running_mut().and_then(|r| r.desk.hear(&event)) {
            Some(Heard::Switch) => return self.switch_fullscreen(),
            Some(Heard::Taken) => return,
            None => {}
        }
        if matches!(event, WindowEvent::RedrawRequested) {
            let began = Instant::now();
            self.rehearse();
            self.point(event_loop);
            self.tell(event_loop, event);
            if self.args.trace
                && let Some(waited) = self.running_mut().map(|r| std::mem::take(&mut r.waited))
                && let Some(second) = self.meter.frame(began, waited)
            {
                eprintln!("{second}");
            }
            return;
        }
        self.tell(event_loop, event);
    }

    fn device_event(&mut self, event_loop: &ActiveEventLoop, _id: DeviceId, event: DeviceEvent) {
        if let DeviceEvent::MouseMotion { delta } = event
            && let Some(running) = self.running_mut()
            && !running.desk.mouse.moved(delta)
        {
            return;
        }
        self.point(event_loop);
        if let Stage::Mission(app, _) = &mut self.stage {
            app.device_event(event);
        }
    }

    fn about_to_wait(&mut self, event_loop: &ActiveEventLoop) {
        if crash::due() {
            // A dialog wants the mouse, and takes the keys.
            if let Stage::Mission(app, _) = &mut self.stage {
                app.grab(false);
                app.release_keys();
            }
            match self.running_mut().filter(|_| crash::player()) {
                Some(running) => running.desk.aside(crash::tell),
                None => crash::tell(),
            }
        }
        let Some(running) = self.running_mut() else { return };
        running.desk.settle();
        if let Some(e) = running.health.over() {
            self.failed = Some(e);
            return event_loop.exit();
        }
        match running.desk.due() {
            Some(due) if due > Instant::now() => event_loop.set_control_flow(ControlFlow::WaitUntil(due)),
            _ => {
                if let Some(window) = &running.window {
                    window.request_redraw();
                }
                event_loop.set_control_flow(ControlFlow::Poll);
            }
        }
    }

    /// The last the program hears: after `exit`, and on macOS after *Quit* and Cmd-Q too, which go
    /// past the window.
    ///
    /// The window goes while the loop is there to see it off. On X11 it would stay up, holding the
    /// mouse, under a dialog that says why the program ended.
    fn exiting(&mut self, _event_loop: &ActiveEventLoop) {
        self.close();
        self.keep_window();
        if let Stage::Mission(app, _) = &self.stage {
            note!("mission closed with the window, {}", app.standing());
        }
        self.stage = Stage::Over;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The program with a mission on its command line, its window not open, and the file it
    /// keeps wins in.
    fn playing(name: &str, flags: &str) -> (Program, PathBuf) {
        let game = parkan_formats::gamedir::find(None).expect("a Parkan install: set PARKAN_DIR");
        let file = std::env::temp_dir().join(format!("openparkan-{name}-{}.ini", std::process::id()));
        let _ = std::fs::remove_file(&file);
        let args = crate::args(flags.split(' ').map(str::to_owned)).unwrap();
        let mut program = Program::new(game, args).unwrap();
        program.wins_file = Some(file.clone());
        (program, file)
    }

    fn frame(program: &mut Program) {
        program.mission_event(WindowEvent::RedrawRequested);
    }

    fn outcome(program: &mut Program, outcome: Option<bool>) {
        let Stage::Mission(app, _) = &mut program.stage else { panic!("a mission is played") };
        app.play.as_mut().unwrap().progression.as_mut().unwrap().progress.outcome = outcome;
    }

    const SINGLE: &str = "--mission MISSIONS/Single.01 --skip-briefing --silent";

    /// A win was kept only as Esc left the mission, so closing its window lost it.
    #[test]
    #[ignore = "needs the game install"]
    fn a_win_is_kept_as_the_mission_is_won_not_as_it_is_left() {
        let (mut program, file) = playing("won", SINGLE);
        frame(&mut program);
        assert!(!file.exists(), "not won yet");
        outcome(&mut program, Some(true));
        frame(&mut program);
        let won = prefs::wins(Some(&file));
        assert_eq!(won, program.wins);
        assert_ne!(won, Wins::default(), "kept, the mission still on the screen");
        // Taken back by a quick load, it has been won all the same.
        outcome(&mut program, None);
        frame(&mut program);
        program.close();
        assert_eq!(prefs::wins(Some(&file)), won);
        std::fs::remove_file(&file).unwrap();
    }

    /// With `--play-on` a failure after the win replaces it, as the game's clears its won flag
    /// (`iron3d.dll:0x10060e38`): the win waits for the program to close, whichever way it does.
    #[test]
    #[ignore = "needs the game install"]
    fn a_win_that_can_still_be_lost_is_kept_as_the_program_closes() {
        let (mut program, file) = playing("play-on", &format!("{SINGLE} --play-on"));
        outcome(&mut program, Some(true));
        frame(&mut program);
        outcome(&mut program, Some(false));
        frame(&mut program);
        program.close();
        assert!(!file.exists(), "lost after all");
        outcome(&mut program, Some(true));
        frame(&mut program);
        assert!(!file.exists(), "won, and still in play");
        program.close();
        assert_ne!(prefs::wins(Some(&file)), Wins::default());
        std::fs::remove_file(&file).unwrap();
    }

    /// A mission that is its briefing alone is won as that ends, and not by closing its window.
    #[test]
    #[ignore = "needs the game install"]
    fn a_briefing_alone_is_won_at_its_end() {
        let flags = "--mission MISSIONS/CAMPAIGN/CAMPAIGN.01/Mission.01 --silent";
        let (mut program, file) = playing("briefing", flags);
        frame(&mut program);
        program.close();
        assert!(!file.exists(), "its briefing is on");
        let Stage::Mission(app, _) = &mut program.stage else { panic!("a mission is played") };
        assert!(app.briefing_alone);
        app.briefing.as_mut().unwrap().flythrough.skip();
        for _ in 0..3 {
            frame(&mut program);
        }
        assert_ne!(prefs::wins(Some(&file)), Wins::default());
        std::fs::remove_file(&file).unwrap();
    }
}
