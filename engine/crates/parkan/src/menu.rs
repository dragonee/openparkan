//! The menus in the window: [`parkan_world::shell`]'s drawn, heard and worked by the mouse and
//! the keys, and the loading screen drawn in their place.

use std::path::{Path, PathBuf};
use std::time::Instant;

use anyhow::Result;
use parkan_formats::fault;
use parkan_render::{Gpu, Renderer};
use parkan_world::hud::Page;
use parkan_world::keys::ALT;
use parkan_world::music::{Cd, CdPlayer};
use parkan_world::resources::Sounds;
use parkan_world::shell::draw::{Art, Drawn, FONT_SCREENS, Fit, corner, loading, notice, shell};
use parkan_world::shell::loading::Loading;
use parkan_world::shell::missions::{Missions, Wins};
use parkan_world::shell::{Event, Key, Played, RESOURCES, Screen, Settings, Shell, Video};
use parkan_world::text::GameFont;

use winit::event::{ElementState, WindowEvent};
use winit::keyboard::{KeyCode, PhysicalKey};

use crate::audio::Audio;
use crate::keyboard::{Wheel, button_name, scan_name};

/// The font slots the words draw in.
const MENU: usize = 0;
const GAME: usize = 1;

pub struct Menu {
    pub shell: Shell,
    game: PathBuf,
    art: Art,
    pages: Vec<Page>,
    stretch: bool,
    /// The size of the fonts in their slots.
    fonts: Option<(u32, u32)>,
    started: Instant,
    /// The cursor, in pixels, while it is over the window.
    pub cursor: Option<[f32; 2]>,
    /// Alt is down, which a command's new key can have with it.
    alt: bool,
    wheel: Wheel,
    sounds: Option<Sounds>,
    audio: Option<Audio>,
    cd: CdPlayer,
}

impl Menu {
    /// The menus of the install at `game`, open as far as `wins` go, on the row the mission
    /// `played` leads to if one has just been left, opening by the `pick`th wipe; with `sound`,
    /// heard.
    #[allow(clippy::too_many_arguments)]
    pub fn open(
        game: &Path,
        settings: Settings,
        video: Video,
        wins: Wins,
        played: Option<Played>,
        stretch: bool,
        pick: usize,
        sound: bool,
    ) -> Result<Menu> {
        let (art, pages) = Art::open(game)?;
        // Without it there is not a word in them, and no way to tell the player so.
        GameFont::ui_at(game, "MENU_FONT", FONT_SCREENS[0])?;
        let strings = parkan_world::resources::game_strings(game)?;
        let missions = Missions::open(game, wins);
        let mut shell = Shell::new(strings, missions, settings, video, played, pick, 0.0);
        let credits = parkan_formats::gamedir::resolve(game, parkan_world::shell::credits::TEXT);
        if let Some(bytes) = credits.and_then(|p| std::fs::read(p).ok()) {
            shell.set_credits(parkan_world::text::windows_1251(&bytes));
        }
        let mut menu = Menu {
            shell,
            game: game.to_path_buf(),
            art,
            pages,
            stretch,
            fonts: None,
            started: Instant::now(),
            cursor: None,
            alt: false,
            wheel: Wheel::default(),
            sounds: Sounds::of(game, RESOURCES).map_err(|e| fault!("no menu sounds: {e:#}")).ok(),
            audio: if sound { Audio::open(game) } else { None },
            cd: crate::cd_player(game),
        };
        // `main_menu_track` is −1, "play random track" (`ui/shell_ctrls.cfg`).
        let track = menu.cd.random(false);
        menu.play(track);
        Ok(menu)
    }

    /// A renderer with the menus' art.
    pub fn renderer(&mut self, gpu: &Gpu, format: wgpu::TextureFormat) -> Renderer {
        let mut renderer = Renderer::new(&gpu.device, format);
        renderer.set_smooth(true);
        renderer.set_ui_pages(&gpu.device, &gpu.queue, &self.pages);
        self.fonts = None;
        renderer
    }

    fn now(&self) -> f64 {
        self.started.elapsed().as_secs_f64() * 1000.0
    }

    fn play(&mut self, command: Option<Cd>) {
        let Some(command) = command else { return };
        let length = self.audio.as_mut().and_then(|a| a.cd(&command));
        if matches!(command, Cd::Play { .. }) {
            let now = self.now();
            self.cd.started(now, length.unwrap_or(0.0));
        }
    }

    /// One frame: the sounds and the settings asked for since the last are seen to, and what is
    /// left is the program's.
    pub fn frame(&mut self) -> Vec<Event> {
        let now = self.now();
        let mut left = Vec::new();
        for event in self.shell.frame(now) {
            match event {
                Event::Sound(name) => {
                    if let (Some(audio), Some(sound)) =
                        (self.audio.as_mut(), self.sounds.as_ref().and_then(|s| s.get(name)))
                    {
                        audio.play_now(&sound);
                    }
                }
                Event::Hear(settings) => self.hear(&settings),
                Event::Keep(settings) => {
                    self.hear(&settings);
                    if let Err(e) = crate::prefs::keep(&settings) {
                        crate::notice::not_kept("the settings", &e);
                    }
                }
                Event::KeepKeys(keys) => {
                    if let Err(e) = crate::keyboard::keep(&keys) {
                        fault!("cannot keep the keys: {e:#}");
                    }
                }
                other => left.push(other),
            }
        }
        // Another track once one has ended, as in a mission.
        let next = self.cd.frame(now, false);
        self.play(next);
        left
    }

    fn hear(&mut self, settings: &Settings) {
        if let Some(audio) = self.audio.as_mut() {
            audio.set_volumes(settings);
        }
        let music = self.cd.enable(settings.play_music);
        self.play(music);
    }

    /// The sounds, to a mission that starts: what is playing plays on.
    pub fn take_audio(&mut self) -> Option<Audio> {
        self.audio.take()
    }

    pub fn fit(&self, (width, height): (u32, u32)) -> Fit {
        Fit::new(width as f32, height as f32, self.stretch)
    }

    pub fn moved(&mut self, at: [f32; 2], size: (u32, u32)) {
        self.cursor = Some(at);
        let at = self.fit(size).layout(at);
        self.shell.cursor(at);
    }

    pub fn button(&mut self, down: bool, size: (u32, u32)) {
        if let Some(at) = self.cursor {
            let at = self.fit(size).layout(at);
            self.shell.button(at, down);
        }
    }

    pub fn key(&mut self, key: Key) {
        self.shell.key(key);
    }

    /// The *Customize controls* can be gone to, with the keys a mission would be played with.
    pub fn open_controls(&mut self) {
        let words = parkan_world::keys::words::Words::open(&self.game);
        self.shell.set_controls(crate::keyboard::keys(&self.game, false), words);
    }

    /// Whether `event` is the *Customize controls*'s and no other page's: the key or the button
    /// that a command waits for, and the wheel over the list.
    pub fn controls_event(&mut self, event: &WindowEvent) -> bool {
        match event {
            WindowEvent::ModifiersChanged(modifiers) => {
                self.alt = modifiers.state().alt_key();
                false
            }
            WindowEvent::MouseWheel { delta, .. } => {
                self.shell.wheel(self.wheel.turned(*delta) as i32);
                true
            }
            _ if !self.shell.asks_for_a_key() => false,
            WindowEvent::MouseInput { state: ElementState::Pressed, button, .. } => {
                if let Some(button) = button_name(*button) {
                    self.shell.bind(button, None);
                }
                true
            }
            WindowEvent::KeyboardInput { event, .. } => {
                let PhysicalKey::Code(code) = event.physical_key else { return true };
                if event.state != ElementState::Pressed || event.repeat {
                    return true;
                }
                if code == KeyCode::Escape {
                    self.shell.key(Key::Escape);
                } else if let Some(key) = scan_name(code).filter(|&k| k != ALT) {
                    self.shell.bind(key, self.alt.then_some(ALT));
                }
                true
            }
            _ => false,
        }
    }

    /// The fonts for a screen of that size into their slots.
    fn fit_fonts(&mut self, renderer: &mut Renderer, gpu: &Gpu, fit: Fit) {
        let (size, _) = fit.font();
        if self.fonts == Some(size) {
            return;
        }
        for (slot, name) in [(MENU, "MENU_FONT"), (GAME, "GAME_FONT")] {
            match GameFont::ui_at(&self.game, name, size) {
                Ok(font) => renderer.set_font_slot(&gpu.device, &gpu.queue, slot, font),
                Err(e) => fault!("no {name}: {e:#}"),
            }
        }
        self.fonts = Some(size);
    }

    fn put(&self, renderer: &mut Renderer, gpu: &Gpu, size: (u32, u32), drawn: &Drawn) {
        renderer.set_ui(&gpu.device, &gpu.queue, size, &drawn.batches);
        renderer.set_text_slot(&gpu.device, &gpu.queue, MENU, &drawn.menu);
        renderer.set_text_slot(&gpu.device, &gpu.queue, GAME, &drawn.game);
    }

    /// The menu into `renderer`, made by [`Menu::renderer`], for a screen of that size.
    pub fn draw(&mut self, renderer: &mut Renderer, gpu: &Gpu, size: (u32, u32)) {
        self.shell.video.size = size;
        let fit = self.fit(size);
        self.fit_fonts(renderer, gpu, fit);
        let cursor = self.cursor.map(|at| fit.layout(at));
        let Some(font) = renderer.font_slot(MENU) else { return };
        self.shell.lay_credits(font, fit);
        let mut drawn = shell(&self.shell, &self.art, font, fit, cursor);
        if self.shell.screen() == Screen::Main {
            drawn.game.push(corner(&format!("openparkan {}", crate::VERSION), fit));
        }
        if let (Some(text), Some(game)) = (crate::notice::posted(), renderer.font_slot(GAME)) {
            let said = notice(&text, &self.shell.page(), game, fit);
            drawn.batches.extend(said.batches);
            drawn.game.extend(said.game);
        }
        self.put(renderer, gpu, size, &drawn);
    }

    /// The loading screen in the menu's place.
    pub fn draw_loading(&mut self, renderer: &mut Renderer, gpu: &Gpu, size: (u32, u32), at: &Loading) {
        let fit = self.fit(size);
        self.fit_fonts(renderer, gpu, fit);
        let (Some(menu), Some(game)) = (renderer.font_slot(MENU), renderer.font_slot(GAME)) else { return };
        let drawn = loading(at, menu, game, fit);
        self.put(renderer, gpu, size, &drawn);
    }
}

/// What `--keys` presses: a key the menus take, one of the game's own by its scan name, for a
/// mission, or the switch to fullscreen and back.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Pressed {
    Key(Key),
    Scan(&'static str),
    Fullscreen,
}

/// The key `--keys` names.
pub fn key(name: &str) -> Option<Pressed> {
    if name.starts_with("SCAN_") {
        // There are as many as the command line has.
        return Some(Pressed::Scan(Box::leak(name.to_owned().into_boxed_str())));
    }
    Some(Pressed::Key(match name {
        "fullscreen" => return Some(Pressed::Fullscreen),
        "up" => Key::Up,
        "down" => Key::Down,
        "left" => Key::Left,
        "right" => Key::Right,
        "enter" => Key::Enter,
        "escape" => Key::Escape,
        _ => return None,
    }))
}

/// The screen `--menu` names, and whether the loading screen is asked for instead.
pub fn screen(name: &str) -> Option<(Screen, bool)> {
    let number = |s: &str| s.parse::<usize>().ok();
    let screen = match name.to_ascii_lowercase().as_str() {
        "main" => Screen::Main,
        "loading" => return Some((Screen::Main, true)),
        "start" => Screen::Start,
        "campaigns" => Screen::Campaigns,
        "singles" => Screen::Singles,
        "load" => Screen::Load,
        "options" => Screen::Options,
        "video" => Screen::Video,
        "audio" => Screen::Audio,
        "controls" => Screen::Controls,
        "credits" => Screen::Credits,
        "quit" => Screen::Quit,
        other => Screen::Missions(number(other.strip_prefix("missions=")?)?),
    };
    Some((screen, false))
}
