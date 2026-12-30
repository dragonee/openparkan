//! A mission as the engine plays it: its map's ground, its placed objects and
//! its hero.

use std::path::{Path, PathBuf};

use anyhow::{Context, Result};
use glam::Vec3;
use parkan_formats::{fault, gamedir, mission, sky};
use parkan_render::terrain::Reflections;
use parkan_world::assembly::Assembly;
use parkan_world::fx::Owner;
use parkan_world::hero;
use parkan_world::models::{self, Objects};
use parkan_world::robot::ByTarget;
use parkan_world::shell::loading::Step;
use parkan_world::terrain::{self, Terrain};
use parkan_world::textures::TextureStore;

/// A loaded mission and where its hero stands.
pub struct Loaded {
    pub dir: PathBuf,
    pub mission: mission::Mission,
    /// The player's hero: position and heading, radians about z.
    pub hero: Option<(Vec3, f32)>,
}

pub fn mission_dir(game: &Path, relative: &str) -> Result<PathBuf> {
    gamedir::resolve(game, relative)
        .with_context(|| format!("no mission {relative} under {}", game.display()))
}

pub fn load(game: &Path, relative: &str) -> Result<Loaded> {
    let dir = mission_dir(game, relative)?;
    let tma = gamedir::resolve(&dir, "data.tma").context("the mission has no data.tma")?;
    let data = std::fs::read(&tma)?;
    let mission = mission::parse(&data, &tma.display().to_string())?;

    let hero = mission
        .objects
        .iter()
        .find(|o| hero::is_hero(&o.path))
        .map(|o| (Vec3::from_array(o.position), o.rotation));
    Ok(Loaded { dir, mission, hero })
}

/// The world a mission is drawn in: its textures, its map's ground, its objects.
pub struct World {
    pub store: TextureStore,
    pub terrain: Terrain,
    pub objects: Objects,
    pub atmosphere: Option<sky::Atmosphere>,
    /// The sun's and the moon's own textures, resolved as the world loads so the store
    /// uploads them with the rest; `None` where the mission names no `sky.wea` slot.
    pub body_textures: [Option<usize>; 2],
    /// Each body's cell in that texture, `(u0, v0, du, dv)`.
    pub body_cells: [[f32; 4]; 2],
    /// The nebula's and the clouds' textures, `sky.wea` slots 0 and 2, resolved with the
    /// bodies'. Both materials take the whole texture on all 29 shipped missions.
    pub sky_layers: parkan_render::dome::Layers,
    /// The two lens-flare slots, 5 and 6: `SUN.0` cells 1 and 3 on all 29.
    pub flare_looks: [parkan_render::flare::Look; 2],
}

/// [`World`]'s parts, each told to the loading screen as it is done.
pub fn world(game: &Path, loaded: &Loaded, tell: &mut dyn FnMut(Step)) -> Result<World> {
    let mut store = TextureStore::open(game)?;
    tell(Step::Textures);
    let mut terrain = terrain::build(&terrain::map_dir(game, &loaded.mission.map_path)?, &mut store)?;
    let mut assembly = Assembly::new(game)?;
    let footings = parkan_world::basement::footings(&mut assembly, &loaded.mission, &terrain.land);
    terrain.place_buildings(&footings, &mut store)?;
    tell(Step::Landscape);
    let objects = models::build(&mut assembly, &mut store, &loaded.mission)?;
    tell(Step::Models);
    // The sibling `sky.wea` names the nine slots' materials, the body sprites' among them
    // (docs/10-sky/, "The sibling `sky.wea`"); it is a separate file, so `parse` never
    // holds it and a mission without one simply draws no sun.
    let atmosphere = gamedir::resolve(&loaded.dir, "sky.ske")
        .and_then(|p| std::fs::read(&p).ok().map(|b| (b, p)))
        .and_then(|(b, p)| sky::parse(&b, &p.display().to_string()).ok())
        .map(|mut a| {
            a.textures = gamedir::resolve(&loaded.dir, "sky.wea")
                .and_then(|p| std::fs::read(&p).ok())
                .map(|b| parkan_formats::wea::parse(&b).materials)
                .unwrap_or_default();
            a
        });
    // Resolved here rather than at draw time: a texture index means nothing until the
    // store has uploaded it, and the upload takes the store whole.
    let looks = [parkan_sim::sky::Body::Sun, parkan_sim::sky::Body::Moon].map(|body| {
        atmosphere
            .as_ref()
            .and_then(|a| parkan_sim::sky::body_texture(a, body))
            .map(str::to_owned)
            .and_then(|name| store.look(&name).ok())
    });
    let body_textures = looks.each_ref().map(|l| l.as_ref().and_then(|l| l.still.texture));
    let body_cells = looks.each_ref().map(|l| l.as_ref().map_or([0.0, 0.0, 1.0, 1.0], |l| l.still.cell));
    // The rest of the sky's own slots, resolved the same way and at the same moment. The
    // stars, slot 1, ride the nebula's draw as its second texture (`docs/10-sky/`, "The stars
    // ride the nebula's draw").
    let mut role = |role: &str| {
        atmosphere
            .as_ref()
            .and_then(|a| parkan_sim::sky::role_texture(a, role))
            .map(str::to_owned)
            .and_then(|name| store.look(&name).ok())
    };
    let sky_layers = parkan_render::dome::Layers {
        nebula: role("nebula").and_then(|l| l.still.texture),
        clouds: role("clouds").and_then(|l| l.still.texture),
        stars: role("stars").and_then(|l| l.still.texture),
        cloud_colour: [1.0; 3],
        nebula_drift: 0.0,
        stars_drift: 0.0,
        cloud_drift: 0.0,
    };
    let flare_looks = ["flare", "flare2"].map(|r| {
        role(r).map_or_else(Default::default, |l| parkan_render::flare::Look {
            texture: l.still.texture,
            cell: l.still.cell,
        })
    });
    tell(Step::Atmosphere);
    Ok(World { store, terrain, objects, atmosphere, body_textures, body_cells, sky_layers, flare_looks })
}

/// The bodies to draw this frame: each one up, along its own arc, with its slot's texture. The
/// sprite's colour is slot 17's, alpha and all (`Terrain.dll:0x1007cd98`), which the render phase
/// multiplies into the texture's colour and the texture's alpha (docs/10-sky/, "The sun and the
/// moon are drawn"); with the camera's `infrared` on it goes through the shader component's
/// filter and comes out green (`0x1007d945`-`0x1007d968`).
pub fn body_sprites(world: &World, seconds: f64, infrared: bool) -> Vec<parkan_render::body::Sprite> {
    let Some(a) = world.atmosphere.as_ref() else {
        return Vec::new();
    };
    let sky = parkan_sim::sky::at(a, parkan_sim::sky::position(a, seconds));
    let tint = sky.as_ref().map_or([1.0; 4], |s| parkan_sim::sky::body_colour(s, infrared));
    parkan_sim::sky::bodies_aloft(a, seconds)
        .into_iter()
        .map(|(body, progress)| parkan_render::body::Sprite {
            toward: body.direction(progress),
            extent: sky.as_ref().map_or([1.0, 1.0], |s| s.body_extent),
            texture: world.body_textures[body.slot() - parkan_sim::sky::Body::Sun.slot()],
            cell: world.body_cells[body.slot() - parkan_sim::sky::Body::Sun.slot()],
            tint,
        })
        .collect()
}

pub use parkan_world::play::Play;

/// Whether the eye sees the body up: the sun's draw asks the world for the first face on the
/// sun's ray ([`parkan_sim::sky::sun_ray`], `Terrain.dll:0x1007e4c2`), half a metre out of the
/// eye to half the camera's far plane `far` along the body's way, with a request of its own
/// that shuts out no triangle flag (docs/07, "Who fills a face query's filter"), the effects'
/// view test's. A face there takes the flare and its lift of the light away. With no world to
/// ask, the line is clear.
pub fn sun_line_clear(world: &World, play: Option<&Play>, seconds: f64, eye: Vec3, far: f32) -> bool {
    use parkan_sim::sky as atm;
    let (Some(a), Some(play)) = (world.atmosphere.as_ref(), play) else {
        return true;
    };
    let Some(&(body, progress)) = atm::bodies_aloft(a, seconds).first() else {
        return true;
    };
    let (from, to) = atm::sun_ray(eye, body.direction(progress).normalize_or_zero(), far);
    play.battle.combat.clear_line(&play.ground, from, to)
}

/// The lights, fog and dome colours at `seconds` into the mission, seen from `eye`
/// looking along `forward` with a field of view `field` radians across; `None` without an
/// atmosphere.
///
/// The clock starts at the file's closing time and plays the sections in turn; the sun
/// object's two lights shine while a body is up, the first along the body's travel and the
/// second against it (docs/10-sky/).
///
/// With the camera's `infrared` on (docs/10, "The colour filter is the camera's infrared"):
/// the fog colour and every colour of the dome go through the shader component's slot 5 and
/// come out green (`Terrain.dll:0x10079b05`, `0x10079b4f`-`0x10079bb6`); the sun's draw skips
/// its flare and the flare's lift of the main light with it (`0x1007e7ee`-`0x1007e7f9`), so
/// the light takes its plain colour (`0x1007eba3`); and the frame carries the flag for the
/// shade, which greens every lit item's material and the scene colour.
pub fn lighting(
    world: &World,
    seconds: f64,
    eye: Vec3,
    forward: Vec3,
    field: f32,
    infrared: bool,
    line_clear: bool,
) -> Option<(parkan_render::frame::Lighting, Vec<[f32; 4]>)> {
    use parkan_render::frame::Light;
    use parkan_sim::sky as atm;
    let a = world.atmosphere.as_ref()?;
    let now = atm::position(a, seconds);
    let sky = atm::at(a, now)?;
    // The heading is the compass heading of the camera matrix's first column, 0 along +y
    // turning towards +x (Terrain.dll:0x100850f0); that column is the view direction --
    // Ngi32.dll's view builder makes it the view's depth axis (0x10009450).
    let heading = forward.x.atan2(forward.y);
    // No shipped section has the sun and the moon up at once; where two bodies are up,
    // the first started lights the scene.
    let toward = atm::bodies_aloft(a, seconds).first().map(|&(body, progress)| body.direction(progress));
    let seen = sky.seen_along(heading, toward, forward, infrared, line_clear);
    let lights = match toward {
        // CSun sets both directions every takt (Terrain.dll:0x1007ed40): the first light
        // travels the way the body's light does, the second the opposite way.
        Some(toward) => {
            let [main, second] = seen.lights;
            [Light { direction: -toward, colour: main }, Light { direction: toward, colour: second }]
        }
        None => [Light::OFF; 2],
    };
    let lighting = parkan_render::frame::Lighting {
        lights,
        scene_colour: sky.scene_colour,
        fog_colour: seen.fog,
        fog_start: sky.fog_start,
        fog_end: sky.fog_end,
        eye,
        field,
        clock_ms: seconds * 1000.0,
        // The effects' point lights follow, once the battle is synced ([`sync`]).
        points: Default::default(),
        infrared,
    };
    // The dome's colours go to its vertices as the file gives them: the frame holds stored
    // values (docs/10, "The frame holds what the files hold").
    Some((lighting, seen.dome))
}

/// The sky's textured layers this frame: the mission's own nebula and clouds, the clouds'
/// material wearing slot 18 as its diffuse colour (`docs/10-sky/`, "The clouds are lit, and
/// fogged on a range of their own"); the slot's alpha is not read.
/// The stars ride the nebula's draw.
pub fn sky_layers(world: &World, seconds: f64) -> parkan_render::dome::Layers {
    let mut layers = world.sky_layers;
    // The layers slide by the time since the sky's `+8` (docs/10-sky/, "The layers drift").
    // STAND-IN: docs/10-sky/evidence/dome.md#the-layers-drift -- the game's time is
    // `timeGetTime` less the pauses and the field is never written, so its phase is the
    // machine's; here the slide starts at the sky's clock's 0.
    let clock_ms = seconds * 1000.0;
    layers.nebula_drift = parkan_sim::sky::layer_drift(clock_ms, parkan_sim::sky::NEBULA_DRIFT_MS);
    layers.stars_drift = parkan_sim::sky::layer_drift(clock_ms, parkan_sim::sky::STARS_DRIFT_MS);
    layers.cloud_drift = parkan_sim::sky::layer_drift(clock_ms, parkan_sim::sky::CLOUD_DRIFT_MS);
    layers.cloud_colour = world
        .atmosphere
        .as_ref()
        .and_then(|a| parkan_sim::sky::at(a, parkan_sim::sky::position(a, seconds)))
        .map_or([1.0; 3], |s| {
            let [r, g, b, _] = s.cloud_colour;
            [r, g, b]
        });
    layers
}

/// This frame's lens flare, or `None` where no body is up -- or while the camera's
/// `infrared` is on, when the sun's draw passes over the whole of it
/// (`Terrain.dll:0x1007e7ee`-`0x1007e7f9`), or where a face stands on the sun's ray
/// (`0x1007e7d4`, [`sun_line_clear`]).
///
/// The second of its two gates is here, on how high the body stands (`docs/10-sky/`,
/// "The lens flare"); the first is on the view, so the renderer takes it from the camera
/// the frame is actually drawn with.
pub fn flare(
    world: &World,
    seconds: f64,
    infrared: bool,
    line_clear: bool,
) -> Option<parkan_render::flare::Flare> {
    use parkan_sim::sky as atm;
    if infrared || !line_clear {
        return None;
    }
    let a = world.atmosphere.as_ref()?;
    let &(body, progress) = atm::bodies_aloft(a, seconds).first()?;
    let toward = body.direction(progress);
    let height_gate = atm::flare_height_gate(toward.z);
    Some(parkan_render::flare::Flare { toward, height_gate, looks: world.flare_looks })
}

/// A captured bot standing by unless `--capture-idle`, a building holding its fire below its turret's reach unless `--fire-below`, a
/// win final unless `--play-on`, the machine on for `--uptime`, and `--god-mode`.
pub fn set_up(play: &mut Play, args: &crate::Args) {
    if let Some(hours) = args.uptime {
        play.fx.uptime_ms = (hours * 3_600_000.0).round();
    }
    play.capture_standby = !args.capture_idle;
    play.building_fire_floor = !args.fire_below;
    if let Some(p) = play.progression.as_mut() {
        p.progress.win_is_final = !args.play_on;
    }
    if args.god_mode && !play.god {
        play.god_mode();
    }
}

/// The mission's play as [`set_up`] has it, at `--level`'s game level where one is given, and its
/// progression when its script and messages load.
pub fn play(
    game: &Path,
    loaded: &Loaded,
    args: &crate::Args,
    tell: &mut dyn FnMut(Step),
) -> Result<Option<Play>> {
    let mut play = Play::load_telling(game, &loaded.mission, args.level, tell)?;
    if let Some(p) = play.as_mut() {
        p.set_keys(crate::keyboard::keys(game, args.game_keys))?;
        // Without its script and its messages a mission has neither an aim nor an end.
        p.load_progression(game, &loaded.dir, &loaded.mission).context("no mission progression")?;
        set_up(p, args);
        if let Some(p) = p.progression.as_mut() {
            // A screenshot's is given once it has played.
            p.progress.outcome = args.outcome.filter(|_| args.screenshot.is_none());
        }
        p.load_weather(&loaded.dir);
        tell(Step::Ai);
    }
    Ok(play)
}

/// The outcome panel's font slots: its title's `MENU_FONT` and its lines' `GAME_FONT`.
pub const PANEL_TITLE_SLOT: usize = 0;
pub const PANEL_LINES_SLOT: usize = 1;

/// The outcome panel on `space` (`iron3d.dll:0x1009f8b0`, docs/34, "After the outcome"), in
/// place of the HUD: a black box at 60% and, centred on x 320 of the 640 × 480 layout, pinned
/// to the screen's top middle, the title in `menu` at y 50, green won and red lost, and the
/// lines in `game`, grey, from y 75 one font height + 2 apart. The box runs from (x₀, 35) to
/// (640 − x₀, the pen after the last line + 15), x₀ being the leftmost text's x less 30.
/// Returns the box, the title's run and the lines' runs. On the recording of Mission 01's win
/// the box runs 225 to 415 by 35 to about 98.
pub fn outcome_panel(
    panel: &parkan_world::progress::OutcomePanel,
    menu: &parkan_world::text::GameFont,
    game: &parkan_world::text::GameFont,
    space: parkan_world::hud::Space,
) -> (Vec<parkan_render::hud::Rect>, Vec<parkan_world::text::TextRun>, Vec<parkan_world::text::TextRun>) {
    use parkan_world::text::{Align, TextRun};
    let s = space.scale();
    let at = |x: f32, y: f32| space.ndc([x, y], parkan_world::hud::Pin::TOP);
    let rgb = |r: u8, g: u8, b: u8| [r, g, b].map(|c| f32::from(c) / 255.0);
    let [tr, tg, tb] = if panel.won { rgb(0x64, 0xff, 0x64) } else { rgb(0xff, 0x64, 0x64) };
    let [lr, lg, lb] = rgb(0xf0, 0xf0, 0xf0);
    let run = |text: &str, y: f32, colour: [f32; 4]| TextRun {
        colour,
        scale: s,
        align: Align::Centre,
        ..TextRun::new(text, at(320.0, y))
    };
    let title = run(&panel.title, 50.0, [tr, tg, tb, 1.0]);
    let mut left = 320.0 - menu.advance(&panel.title) / 2.0;
    let mut y = 75.0;
    let mut lines = Vec::new();
    for line in panel.lines.iter().filter(|l| !l.is_empty()) {
        lines.push(run(line, y, [lr, lg, lb, 1.0]));
        left = left.min(320.0 - game.advance(line) / 2.0);
        // The font's height and 2 (`0x1009fab7`).
        y += game.height() + 2.0;
    }
    let x0 = (left - 30.0).max(0.0);
    let [x_min, y_max] = at(x0, 35.0);
    let [x_max, y_min] = at(640.0 - x0, y + 15.0);
    let bx =
        parkan_render::hud::Rect { min: [x_min, y_min], max: [x_max, y_max], colour: [0.0, 0.0, 0.0, 0.6] };
    (vec![bx], vec![title], lines)
}

/// Load the outcome panel's two fonts into their slots, or say why not.
pub fn panel_fonts(
    renderer: &mut parkan_render::Renderer,
    device: &wgpu::Device,
    queue: &wgpu::Queue,
    game: &Path,
) {
    use parkan_world::text::GameFont;
    for (slot, name) in [(PANEL_TITLE_SLOT, "MENU_FONT"), (PANEL_LINES_SLOT, "GAME_FONT")] {
        match GameFont::ui(game, name) {
            Ok(font) => renderer.set_font_slot(device, queue, slot, font),
            Err(e) => fault!("no {name}: {e:#}"),
        }
    }
}

/// Draw the outcome panel in the HUD's place once `play`'s outcome is recorded, or clear its
/// text; whether it is drawn.
pub fn draw_outcome(
    renderer: &mut parkan_render::Renderer,
    device: &wgpu::Device,
    queue: &wgpu::Queue,
    play: &Play,
    screen: parkan_world::hud::Space,
) -> bool {
    let panel = play.progression.as_ref().and_then(|p| p.panel());
    let laid = match (&panel, renderer.font_slot(PANEL_TITLE_SLOT), renderer.font_slot(PANEL_LINES_SLOT)) {
        (Some(panel), Some(menu), Some(game)) => Some(outcome_panel(panel, menu, game, screen)),
        _ => None,
    };
    let Some((rects, title, lines)) = laid else {
        renderer.set_text_slot(device, queue, PANEL_TITLE_SLOT, &[]);
        renderer.set_text_slot(device, queue, PANEL_LINES_SLOT, &[]);
        return false;
    };
    renderer.set_hud(device, queue, &rects);
    renderer.set_text_slot(device, queue, PANEL_TITLE_SLOT, &title);
    renderer.set_text_slot(device, queue, PANEL_LINES_SLOT, &lines);
    true
}

/// Draw the briefing's screen over the flythrough (docs/21-briefing/, "The screen"): the
/// fade and the bars, the title in `MENU_FONT` and the subtitle in `GAME_FONT`.
pub fn draw_briefing(
    renderer: &mut parkan_render::Renderer,
    device: &wgpu::Device,
    queue: &wgpu::Queue,
    briefing: &parkan_world::briefing::Briefing,
    screen: parkan_world::hud::Space,
) {
    let Some(laid) = renderer.font_slot(PANEL_LINES_SLOT).map(|game| briefing.screen(screen, game)) else {
        return;
    };
    let rects: Vec<parkan_render::hud::Rect> = laid
        .fills
        .iter()
        .map(|f| parkan_render::hud::Rect { min: f.min, max: f.max, colour: f.colour })
        .collect();
    renderer.set_hud(device, queue, &rects);
    renderer.set_text_slot(device, queue, PANEL_TITLE_SLOT, &laid.title);
    renderer.set_text_slot(device, queue, PANEL_LINES_SLOT, &laid.lines);
}

/// Take the briefing's screen away.
pub fn clear_briefing(renderer: &mut parkan_render::Renderer, device: &wgpu::Device, queue: &wgpu::Queue) {
    renderer.set_hud(device, queue, &[]);
    renderer.set_text_slot(device, queue, PANEL_TITLE_SLOT, &[]);
    renderer.set_text_slot(device, queue, PANEL_LINES_SLOT, &[]);
}

/// The font slots the cockpit's text is drawn in: `GAME_FONT`'s, and `MENU_FONT`'s over it,
/// each under the satellite map and over it ([`parkan_world::cockpit::Drawn::under`]).
pub const HUD_TEXT_SLOTS: [usize; 2] = [2, parkan_render::OVER_WORDS_SLOT];
pub const HUD_MENU_SLOTS: [usize; 2] = [3, parkan_render::OVER_WORDS_SLOT + 1];
/// The slot the tooltip's text draws in, `TOOL_FONT`, over its box (docs/37, "A tooltip").
pub const HUD_TIP_SLOT: usize = parkan_render::TIP_TEXT_SLOT;

/// The cockpit HUD (docs/35-hud/): its state, and `GAME_FONT` and `MENU_FONT` to lay its text
/// out in.
pub struct Hud {
    pub cockpit: parkan_world::cockpit::Cockpit,
    pub font: parkan_world::text::GameFont,
    pub menu: parkan_world::text::GameFont,
    /// `--stretch-hud`: the layout stretches to the screen as the game's does.
    pub stretch: bool,
    /// The textures the previews' models draw with, and what the previews show now.
    pub preview_store: Option<TextureStore>,
    pub preview_keys: Vec<parkan_world::cockpit::designer::PreviewKey>,
    /// `TOOL_FONT`, the game's `+0x18`, which a tooltip is drawn in, and the real time in ms
    /// the tooltip's timer reads, as the game's reads `timeGetTime`.
    pub tool: parkan_world::text::GameFont,
    pub clock_ms: f64,
}

/// The cockpit for `play` in `mission_dir`: the interface's pages and the mission's minimap
/// into `renderer`, `GAME_FONT` and `MENU_FONT` into their slots.
pub fn hud(
    renderer: &mut parkan_render::Renderer,
    device: &wgpu::Device,
    queue: &wgpu::Queue,
    game: &Path,
    mission_dir: &Path,
    play: &Play,
    args: &crate::Args,
) -> Result<Hud> {
    use parkan_world::text::GameFont;
    let mut pages = parkan_world::hud::Pages::open(game)?;
    if let Err(e) = pages.add_minimap(game, mission_dir) {
        fault!("no minimap: {e:#}");
    }
    renderer.set_ui_pages(device, queue, &pages.pages);
    for (slots, name) in [(HUD_TEXT_SLOTS, "GAME_FONT"), (HUD_MENU_SLOTS, "MENU_FONT")] {
        for slot in slots {
            renderer.set_font_slot(device, queue, slot, GameFont::ui(game, name)?);
        }
    }
    renderer.set_font_slot(device, queue, HUD_TIP_SLOT, GameFont::ui(game, "TOOL_FONT")?);
    let mut cockpit = parkan_world::cockpit::Cockpit::open(game, &pages, play)?;
    cockpit.help.set_mission(mission_dir);
    // The designer loads from the game's `units/` (docs/37, "The buttons") and saves to the
    // player's own folder, or with `--save-to-game` to `units/` as the game does.
    use parkan_formats::userdir;
    let units =
        parkan_formats::gamedir::resolve(game, userdir::UNITS).unwrap_or_else(|| game.join(userdir::UNITS));
    cockpit.designer.saves =
        if args.save_to_game { Some(units.clone()) } else { userdir::resolve(userdir::UNITS) };
    cockpit.designer.units = Some(units);
    Ok(Hud {
        cockpit,
        font: GameFont::ui(game, "GAME_FONT")?,
        menu: GameFont::ui(game, "MENU_FONT")?,
        stretch: args.stretch_hud,
        preview_store: None,
        preview_keys: Vec::new(),
        tool: GameFont::ui(game, "TOOL_FONT")?,
        clock_ms: 0.0,
    })
}

/// This frame's cockpit, or none while `shown` is false: its art, its text and the views of
/// the units its panels hold. Returns what it asks to be heard.
#[allow(clippy::too_many_arguments)]
pub fn draw_hud(
    renderer: &mut parkan_render::Renderer,
    device: &wgpu::Device,
    queue: &wgpu::Queue,
    hud: &mut Hud,
    play: &mut Play,
    view: &OwnView,
    (width, height): (u32, u32),
    view_proj: glam::Mat4,
    lighting: Option<parkan_render::frame::Lighting>,
    shown: bool,
) -> (Vec<&'static str>, Vec<&'static str>) {
    if !shown {
        renderer.set_ui(device, queue, (width, height), &[]);
        for slot in HUD_TEXT_SLOTS.into_iter().chain(HUD_MENU_SLOTS).chain([HUD_TIP_SLOT]) {
            renderer.set_text_slot(device, queue, slot, &[]);
        }
        renderer.set_views(device, Vec::new());
        return (Vec::new(), Vec::new());
    }
    let space = parkan_world::hud::Space {
        stretch: hud.stretch,
        ..parkan_world::hud::Space::new(width as f32, height as f32)
    };
    hud.cockpit.update(play, play.hero.time_ms);
    let mut drawn = hud.cockpit.draw(play, space, &hud.font, &hud.menu, view_proj);
    let (tip, tip_text) = hud.cockpit.tooltip(space, &hud.tool, hud.clock_ms);
    drawn.batches.extend(tip);
    renderer.set_ui(device, queue, (width, height), &drawn.batches);
    for (slots, runs, under) in
        [(HUD_TEXT_SLOTS, &drawn.text, drawn.under[0]), (HUD_MENU_SLOTS, &drawn.menu_text, drawn.under[1])]
    {
        let (below, above) = runs.split_at(under);
        renderer.set_text_slot(device, queue, slots[0], below);
        renderer.set_text_slot(device, queue, slots[1], above);
    }
    renderer.set_text_slot(device, queue, HUD_TIP_SLOT, &tip_text);
    let views = drawn
        .views
        .iter()
        .map(|v| {
            // The view has no fog: it stands a unit's width from what it shows. Its draw
            // gathers the unit's own two lights and no other, not the sun's and no point light
            // (docs/35, "The unit in the middle"); the shade takes a light's direction as it
            // is stored, not normalised, so its length goes with the colour here.
            let lights = v.lights.map(|l| parkan_render::frame::Light {
                direction: l.travel,
                colour: [l.colour * l.travel.length(); 3],
            });
            let lighting = parkan_render::frame::Lighting {
                lights,
                points: parkan_render::frame::Points::default(),
                fog_end: f32::MAX,
                fog_start: f32::MAX,
                eye: v.eye,
                ..lighting.clone().unwrap_or_default()
            };
            let (instances, paints) = unit_instances(renderer, queue, view, play, v.unit);
            parkan_render::ModelView {
                viewport: v.viewport,
                view_proj: v.view_proj(),
                lighting,
                instances,
                paints: Some(paints),
                previews: false,
                under_hud: false,
            }
        })
        .collect();
    let mut views: Vec<parkan_render::ModelView> = views;
    views.extend(previews(renderer, device, queue, hud, play, &drawn.previews, lighting));
    renderer.set_views(device, views);
    (drawn.voices, drawn.sounds)
}

/// The designer's and the factory screen's model views: each shown model built once while
/// it stays on screen, into objects of their own, lit from the two sides the constructor
/// lights them from (docs/37, "The previews").
fn previews(
    renderer: &mut parkan_render::Renderer,
    device: &wgpu::Device,
    queue: &wgpu::Queue,
    hud: &mut Hud,
    play: &mut Play,
    shown: &[parkan_world::cockpit::designer::Preview],
    world: Option<parkan_render::frame::Lighting>,
) -> Vec<parkan_render::ModelView> {
    let scene_colour = world.as_ref().map(|l| l.scene_colour);
    let keys: Vec<_> = shown.iter().map(|p| p.key.clone()).collect();
    if keys != hud.preview_keys {
        hud.preview_keys = keys.clone();
        if hud.preview_store.is_none() {
            hud.preview_store =
                TextureStore::open(&play.assembly.game).map_err(|e| fault!("no previews: {e:#}")).ok();
        }
        let Some(store) = hud.preview_store.as_mut() else { return Vec::new() };
        let mut objects = Objects { models: Vec::new(), instances: Vec::new(), placed: Vec::new() };
        for key in &keys {
            let built = if key.placing {
                play.placement_shape(store, &key.path)
            } else {
                models::build_model(&mut play.assembly, store, key.kind, &key.path)
            };
            let model = built
                .map_err(|e| fault!("no preview of {}: {e:#}", key.path))
                .ok()
                .flatten()
                .unwrap_or_default();
            objects.models.push(model);
            objects.instances.push(models::Instance {
                model: objects.models.len() - 1,
                position: [0.0; 3],
                rotation: 0.0,
                scale: 1.0,
                hidden: false,
                in_mirror: false,
                own_view: false,
            });
            objects.placed.push(usize::MAX);
        }
        renderer.set_previews(device, queue, &store.textures, &objects);
    }
    shown
        .iter()
        .enumerate()
        .map(|(i, p)| {
            renderer.set_preview_instance(queue, i, p.model, true);
            // The two lights stand still in the view while the model turns, one from behind it
            // and one from the camera's side, and are (2, 2, 2) each (docs/37, "The previews").
            let [a, b] = p.lights.map(|d| d.normalize_or(glam::Vec3::NEG_Z));
            // A building being placed takes no directional light: the recordings show it one
            // flat colour, and its draw's gather passes over the lights of a manager whose
            // owner is of kind 7, which the sky's is (docs/35, "The sky is the one object of
            // kind 7"). What reaches it is a point light that lights everything in its range,
            // an explosion's or a gun's flash (docs/32, "How it is drawn").
            let (colour, points) = match p.paint {
                Some(_) => ([0.0; 3], world.as_ref().map(|l| l.points.clone()).unwrap_or_default()),
                None => ([parkan_world::cockpit::designer::PREVIEW_LIGHT_COLOUR; 3], Default::default()),
            };
            let light = |direction| parkan_render::frame::Light { direction, colour };
            parkan_render::ModelView {
                viewport: p.viewport,
                view_proj: p.view_proj,
                lighting: parkan_render::frame::Lighting {
                    lights: [light(a), light(b)],
                    // The scene colour is one for the whole game, the shader singleton's, which
                    // the sky's takt sends every takt whether or not the world is drawn, and
                    // which the model view's draw copies as the world's does (docs/37, "The
                    // previews"): the world's this frame, or the shader's own 0.2 before any.
                    scene_colour: scene_colour.unwrap_or(parkan_render::frame::SHADER_SCENE_COLOUR),
                    points,
                    fog_start: f32::MAX,
                    fog_end: f32::MAX,
                    eye: glam::Vec3::ZERO,
                    ..Default::default()
                },
                instances: vec![i],
                paints: p.paint.map(|c| vec![c]),
                previews: true,
                // A building being placed shows over the world and under the HUD (docs/32).
                under_hud: p.paint.is_some(),
            }
        })
        .collect()
}

/// The instances that draw `unit` (a battle target, or the hero with none) as its nodes stand
/// now, each with its node's colour by its life (docs/35-hud/, "The unit in the middle").
fn unit_instances(
    renderer: &parkan_render::Renderer,
    queue: &wgpu::Queue,
    view: &OwnView,
    play: &Play,
    unit: Option<usize>,
) -> (Vec<usize>, Vec<[f32; 3]>) {
    use parkan_world::cockpit::panels::node_colour;
    let colour = |life: Option<&parkan_sim::damage::NodeLife>| {
        node_colour(life.map_or(1.0, |l| if l.max > 0.0 { l.life / l.max } else { 1.0 }))
    };
    let mut instances = Vec::new();
    let mut paints = Vec::new();
    match unit {
        None => {
            let hero = &play.hero;
            let (position, _) = hero.walker.drawn(hero.time_ms);
            let placed = glam::Mat4::from_translation(position)
                * glam::Mat4::from_quat(hero.walker.drawn_turn(hero.time_ms));
            let mount = hero.mount();
            for &(instance, part, node, variant) in &view.outside {
                let index = match part {
                    Mount::Chassis => hero.chassis_part,
                    Mount::Turret => hero.turret_part,
                };
                let life = play.battle.combat.hero_life(index).and_then(|l| l.nodes.get(node));
                let shown = life.map_or(variant == 0, |l| !l.hidden() && l.block() == variant);
                let Some(&figure) = view.figures.get(&instance).filter(|_| shown) else { continue };
                let pose = match part {
                    Mount::Chassis => hero.chassis_pose(node),
                    Mount::Turret => hero.turret_node(&mount, node),
                };
                renderer.move_instance(queue, figure, placed * models::pose_matrix(&pose));
                instances.push(figure);
                paints.push(colour(life));
            }
        }
        Some(t) => {
            let Some(target) = play.battle.combat.targets.get(t) else { return (instances, paints) };
            let noded: Vec<_> = view.targets.iter().filter(|e| e.1 == t).collect();
            if noded.is_empty() {
                let object = play.battle.placed[t].object;
                if let Some(i) = renderer_placed(view, object) {
                    instances.push(i);
                    paints.push(colour(None));
                }
            }
            for &&(instance, _, p, node, variant) in &noded {
                let Some(part) = target.parts.get(p) else { continue };
                // A node with no slot at the panels' level draws nothing (`AniMesh.dll:0x100124d0`):
                // a building's rooms, the Teleport's chamber under the ground among them.
                let Some(&figure) = view.figures.get(&instance) else { continue };
                let life = part.life.as_ref().and_then(|l| l.nodes.get(node));
                if life.map_or(variant == 0, |l| !l.hidden() && l.block() == variant) {
                    // The scene leaves a node it does not draw where it last drew it: every one of
                    // a bot seen from its own cockpit.
                    renderer.move_instance(queue, figure, node_matrix(part, node));
                    instances.push(figure);
                    paints.push(colour(life));
                }
            }
        }
    }
    (instances, paints)
}

/// Where a target's part has its node `node` now, in the world.
fn node_matrix(part: &parkan_sim::combat::Part, node: usize) -> glam::Mat4 {
    models::pose_matrix(&part.nodes[node]) * glam::Mat4::from_scale(Vec3::splat(part.scale))
}

/// Whether target `t`'s nodes are drawn by the water's mirror: a building's and a tree's or a
/// stone's are, a unit's is not (`models::in_mirror`).
fn target_in_mirror(play: &Play, t: usize) -> bool {
    play.battle.placed.get(t).is_none_or(|p| models::in_mirror(p.kind))
}

/// The instance a whole placed object draws with, if it has one.
fn renderer_placed(view: &OwnView, object: usize) -> Option<usize> {
    view.placed.iter().position(|&p| p == object)
}

/// The looks the effects draw with, for the renderer.
pub fn sprite_looks(play: &Play) -> Vec<parkan_render::sprites::SpriteLook> {
    play.fx
        .looks
        .iter()
        .map(|l| parkan_render::sprites::SpriteLook {
            texture: l.texture,
            blend_mode: l.blend_mode,
            ambient: l.ambient,
            cell: l.cell,
        })
        .collect()
}

/// The owner an instance carries for the point lights that light their owner alone
/// (`Terrain.dll:0x10047a52`): the hero's, and a battle target's.
const HERO_OWNER: u32 = 1;
fn target_owner(target: usize) -> u32 {
    target as u32 + 2
}

/// How a unit's instances are lit apart from the rest of the world: whose they are, for the
/// lights that light their owner alone, and what standing in a building does to them -- no
/// sunlight in its interior (docs/11, "What a light does to a surface"), and what its rooms
/// shine on them (docs/24, "A building's rooms light whoever stands in them").
#[derive(Clone, Copy)]
struct UnitLight {
    owner: u32,
    sunless: bool,
    room: Option<parkan_world::play::RoomLight>,
}

impl UnitLight {
    /// Target `t`'s, or the hero's for `None`.
    fn of(play: &Play, t: Option<usize>) -> UnitLight {
        UnitLight {
            owner: t.map_or(HERO_OWNER, target_owner),
            sunless: play.sunless(t),
            room: play.room_light(t),
        }
    }

    fn put(&self, renderer: &parkan_render::Renderer, queue: &wgpu::Queue, instance: usize) {
        renderer.set_instance_owner(queue, instance, self.owner);
        renderer.set_instance_sunless(queue, instance, self.sunless);
        renderer.set_instance_room_light(queue, instance, self.room);
    }
}

/// Whose draw a lump is drawn inside, for the list it is lit with (docs/11, "Type 10 is a lump of
/// geometry"): its explosion's object's, by the owner its owner-only lights carry
/// ([`point_lights`]), and whether that object stands in a building's interior, where the shade
/// passes over the sky's light manager and its sun's two (`Play::sunless`).
#[derive(Clone, Copy, Debug, PartialEq)]
struct LumpOwner {
    owner: u32,
    sunless: bool,
}

impl LumpOwner {
    /// An explosion with no object the engine follows: a round's, whose owner-only lights light
    /// nothing here, and the world's.
    const WORLD: LumpOwner = LumpOwner { owner: 0, sunless: false };

    /// The lights that light everything, and its object's own.
    fn points(&self, all: &[parkan_render::frame::PointLight]) -> Vec<parkan_render::frame::PointLight> {
        all.iter().filter(|p| p.owner == 0 || (self.owner != 0 && p.owner == self.owner)).copied().collect()
    }

    /// The frame's lighting, without the sun's two inside an interior.
    fn lighting(&self, frame: &parkan_render::frame::Lighting) -> parkan_render::frame::Lighting {
        let mut lit = frame.clone();
        if self.sunless {
            for l in &mut lit.lights {
                l.colour = [0.0; 3];
            }
        }
        lit
    }
}

/// This frame's point lights for the renderer: the effects', each with the owner it lights
/// alone or 0 (docs/11, "What a light does to a surface").
/// A lump's corners, facet by facet, as its first draw lit them: kept from the first time it is
/// drawn, as the game keeps what the shade's lighter answers then (`Effect.dll:0x1000be08`–
/// `0x1000bead`; docs/11, "Type 10 is a lump of geometry"). Each corner is lit at its own place
/// by the normal its table gives it ([`parkan_sim::effects::Facet::normals`]) and its look's
/// colours, through [`parkan_render::frame::lit_vertex`].
///
/// The game lights a lump with the list its owner's draw gathered: the sun's two unless the owner
/// hangs on a building's interior node, the owner's own owner-only lights, and every other light
/// whose reach meets the owner's sphere; the caller hands it those ([`LumpOwner`]).
///
/// STAND-IN: docs/11-effects/evidence/particles.md#type-10-is-a-lump-of-geometry -- a light
/// that lights everything is taken by its reach at each corner, where the game's gather takes
/// one whose sphere meets its owner's; and a round's lumps take none of the round's own
/// owner-only lights.
fn lump_colours(
    s: &parkan_sim::effects::Sprite,
    look: Option<&parkan_world::fx::Look>,
    lighting: &parkan_render::frame::Lighting,
    points: &[parkan_render::frame::PointLight],
    kept: &mut std::collections::HashMap<(u64, u32), Vec<[parkan_world::fx::LitCorner; 3]>>,
) -> Vec<[parkan_world::fx::LitCorner; 3]> {
    use parkan_world::fx::LitCorner;
    let light = || {
        let colours = look.map_or(
            parkan_render::frame::Colours {
                diffuse: [1.0; 3],
                ambient: [0.0; 3],
                specular: [0.0; 3],
                power: 0,
            },
            |l| parkan_render::frame::Colours {
                diffuse: l.diffuse,
                ambient: l.ambient,
                specular: l.specular,
                power: l.power,
            },
        );
        s.facets
            .iter()
            .map(|f| {
                std::array::from_fn(|i| {
                    let c = parkan_render::frame::lit_vertex(
                        lighting,
                        points,
                        f.corners[i],
                        f.normals[i],
                        &colours,
                    );
                    LitCorner { diffuse: c.diffuse, specular: c.specular }
                })
            })
            .collect::<Vec<_>>()
    };
    match s.lump {
        Some(key) => kept.entry(key).or_insert_with(light).clone(),
        None => light(),
    }
}

fn point_lights(play: &Play) -> Vec<parkan_render::frame::PointLight> {
    use parkan_world::play::Lit;
    play.vertex_lights()
        .into_iter()
        .map(|d| parkan_render::frame::PointLight {
            position: d.light.position,
            range: d.light.range,
            colour: d.light.colour.to_array(),
            attenuation: d.light.attenuation,
            owner: match d.lit {
                Lit::Everything => 0,
                Lit::Hero => HERO_OWNER,
                Lit::Target(t) => target_owner(t),
            },
        })
        .collect()
}

/// The water's mirror in a frame the renderer draws one, which under `REFLECTION_SHIFTED` is
/// the frame's first camera (docs/03-terrain/, "When it draws"): the eye mirrored in the
/// water plane, the pyramid from it through the water box, and its texture's square over the
/// scene camera's `field`. Under `REFLECTION` it is the scene's camera, `scene`, reflected in the
/// plane, at the picture's own size.
pub fn mirror(
    world: &World,
    reflections: Reflections,
    scene: glam::Mat4,
    eye: Vec3,
    field: f32,
    (width, height): (u32, u32),
) -> Option<parkan_world::fx::Mirror> {
    use parkan_render::terrain::{mirrored_view_proj, reflection_size, reflection_view_proj};
    let water = world.terrain.water.filter(|_| reflections != Reflections::Off)?;
    let shifted = reflection_view_proj(eye, &water)?;
    let in_frame = reflections == Reflections::InFrame;
    let (view_proj, across) = if in_frame {
        (mirrored_view_proj(scene, water.level), width)
    } else {
        (shifted, reflection_size(width, height))
    };
    Some(parkan_world::fx::Mirror {
        eye: Vec3::new(eye.x, eye.y, 2.0 * water.level - eye.z),
        view_proj,
        planes: parkan_world::fx::Planes::of(view_proj),
        lens: parkan_sim::effects::Lens::new(across as f32, field),
        floor: water.level - parkan_render::terrain::CLIP_BELOW_WATER,
        in_frame,
    })
}

/// Whether a frame drawn from `eye` through `view_proj`, of field of view `field`, meets a
/// liquid's face, which is what lets the next frame draw the water's mirror: the scene camera's
/// cell draw marks the shade as it meets one (`Terrain.dll:0x10044488`), the frame's end keeps the
/// mark for the next (`0x10046b40`), and the reflection draw does nothing without it
/// (`0x10042910`, docs/03-terrain/, "When it draws"). Each square is asked at the level it is
/// drawn at. Only a map with water can.
pub fn meets_liquid(world: &World, eye: Vec3, view_proj: glam::Mat4, field: f32) -> bool {
    let (land, levels) = (&world.terrain.land, &world.terrain.levels);
    let chosen = if levels.runs.is_empty() { Vec::new() } else { levels.choose([eye.x, eye.y], field) };
    world.terrain.water.is_some()
        && parkan_world::fx::Sight::through(parkan_world::fx::Grid::of(land), eye, view_proj)
            .meets_liquid(land, &chosen)
}

/// Whether the water's `mirror` draws `owner`'s effect manager before the scene does. Under
/// `REFLECTION_SHIFTED` its object mask takes classes 1, 3, 7 and 10 (`Terrain.dll:0x10081544`),
/// so the landscape's manager, which its draw hands no class (`0x1001c921`), the atmosphere's,
/// class 7, which the sky's `0x800` pass draws (`0x10070cd5`), and a building's, a tree's or a
/// stone's, and no unit's or round's. Under `REFLECTION` it takes every class, and only the
/// atmosphere's has been drawn already, in the scene's own `0x800` pass.
fn owner_in_mirror(play: &Play, mirror: Option<&parkan_world::fx::Mirror>, owner: Owner) -> bool {
    if mirror.is_some_and(|m| m.in_frame) {
        return owner != Owner::Lightning;
    }
    match owner {
        Owner::World | Owner::Lightning => true,
        Owner::Turret(_) | Owner::Chassis(_) | Owner::Round(..) | Owner::Lode(_) => false,
        Owner::Building(t, _) | Owner::Gun(t, _, _) | Owner::Shot(t, _) | Owner::Shield(t, _) => {
            target_in_mirror(play, t)
        }
    }
}

/// What a frame's effect sprites are lit with where they are lit at all: a lump's corners at its
/// first draw, and a light's disc on the ground.
struct EffectLight {
    frame: parkan_render::frame::Lighting,
    points: Vec<parkan_render::frame::PointLight>,
    /// Whose own lights each exploding instance's lumps take.
    owners: std::collections::HashMap<u64, LumpOwner>,
}

/// `sprites` as quads turned to `eye`, in the order they were filed.
fn effect_quads(
    play: &mut Play,
    sprites: Vec<(usize, parkan_sim::effects::Sprite)>,
    eye: Vec3,
    light: &EffectLight,
) -> Vec<parkan_render::sprites::Quad> {
    let (looks, lumps) = (&play.fx.looks, &mut play.fx.lumps);
    sprites
        .into_iter()
        .flat_map(|(look, s)| {
            use parkan_render::sprites::{
                EFFECTS_LAYER, PLAIN_TINT, Quad, UNFOGGED_TINT, billboard, dome, framed, lengthwise, turned,
            };
            // The look's ambient times the sprite's colour: white, or the ambient its material's
            // track has glided to between two keys (docs/11, "How an effect sprite is coloured").
            let [cr, cg, cb] = s.colour;
            let tint = if s.unfogged { UNFOGGED_TINT } else { PLAIN_TINT };
            let tint = [tint[0] * cr, tint[1] * cg, tint[2] * cb, tint[3]];
            // A type-10 block's lump is triangles: each goes in as a quad folded on its last
            // corner, as a light's disc does (docs/11, "Type 10 is a lump of geometry"). Its
            // corners are lit once, at its first draw, and keep those colours.
            if !s.facets.is_empty() {
                let by =
                    s.lump.and_then(|(id, _)| light.owners.get(&id)).copied().unwrap_or(LumpOwner::WORLD);
                let lit = lump_colours(
                    &s,
                    looks.get(look),
                    &by.lighting(&light.frame),
                    &by.points(&light.points),
                    lumps,
                );
                return s
                    .facets
                    .iter()
                    .zip(lit)
                    .map(|(f, [ca, cb, cc])| {
                        let [a, b, c] = f.corners;
                        let [ua, ub, uc] = f.uv;
                        let shaded = |c: parkan_world::fx::LitCorner| parkan_render::shade::Shaded {
                            diffuse: c.diffuse,
                            specular: c.specular,
                        };
                        Quad {
                            look,
                            corners: [a, b, c, c],
                            alpha: s.alpha,
                            overlay: s.overlay,
                            uv: Some([ua, ub, uc, uc]),
                            depth: a.distance(eye),
                            layer: EFFECTS_LAYER,
                            tint,
                            one_fog: false,
                            shaded: Some([shaded(ca), shaded(cb), shaded(cc), shaded(cc)]),
                        }
                    })
                    .collect::<Vec<_>>();
            }
            // A type-3, 4 or 9 sprite is drawn with its own matrix: a quad across its x and y,
            // or a type-9 block's hemisphere with its pole on its z (docs/11, "A sprite's mode").
            if let Some(m) = s.matrix {
                let pieces = match s.dome {
                    Some(d) => dome(s.centre, m, d.segments, d.rings, d.projected),
                    None => vec![turned(s.centre, m)],
                };
                // Each piece is an item of its own, filed by its own first vertex: a dome's far
                // side goes under its near one (`Terrain.dll:0x10028c64`, `0x10028d88`).
                return pieces
                    .into_iter()
                    .map(|(corners, uv)| Quad {
                        look,
                        corners,
                        alpha: s.alpha,
                        overlay: s.overlay,
                        uv: Some(uv),
                        depth: corners[0].distance(eye),
                        layer: EFFECTS_LAYER,
                        tint,
                        one_fog: true,
                        shaded: None,
                    })
                    .collect::<Vec<_>>();
            }
            let corners = match s.frame {
                Some(axes) => framed(s.centre, axes, eye),
                None => billboard(s.centre, s.along, s.width, s.height, eye),
            };
            let corners = if s.lengthwise { lengthwise(corners) } else { corners };
            let [from, times] = s.repeat;
            let uv = [[from, 1.0], [from + times, 1.0], [from + times, 0.0], [from, 0.0]];
            vec![Quad {
                look,
                corners,
                alpha: s.alpha,
                overlay: s.overlay,
                uv: s.lengthwise.then_some(uv),
                depth: corners[0].distance(eye),
                layer: EFFECTS_LAYER,
                tint,
                one_fog: true,
                shaded: None,
            }]
        })
        .collect()
}

/// The effects' point lights on the landscape as `eye` sees them through `view_proj`, each disc a
/// fan from its first corner (`Terrain.dll:0x1002afc3`), filed before the sprites. `land` is the
/// landscape's squares and the camera's field of view, which pick the faces they fall on: the
/// mirror's eye stands under the scene's, so both draw every square at one level.
fn disc_quads(
    play: &Play,
    eye: Vec3,
    view_proj: glam::Mat4,
    lighting: &parkan_render::frame::Lighting,
    land: (&parkan_world::terrain::Levels, f32),
) -> Vec<parkan_render::sprites::Quad> {
    let mut quads = Vec::new();
    for disc in play.light_discs(eye, view_proj, land.0, land.1) {
        use parkan_render::sprites::{LIGHTS_LAYER, PLAIN_TINT, Quad};
        let colour = parkan_render::frame::light_disc(lighting, disc.tint);
        let first = disc.polygon[0];
        for pair in disc.polygon[1..].windows(2) {
            let (b1, c1) = (pair[0], pair[1]);
            quads.push(Quad {
                look: disc.look,
                corners: [first.0, b1.0, c1.0, c1.0],
                alpha: disc.alpha,
                overlay: false,
                uv: Some([first.1, b1.1, c1.1, c1.1]),
                depth: first.0.distance(eye),
                layer: LIGHTS_LAYER,
                tint: PLAIN_TINT,
                one_fog: false,
                shaded: Some([colour; 4]),
            });
        }
    }
    quads
}

/// Bring the drawing up to date with the battle: hide what died, place the rounds, and
/// hand over this frame's effect sprites and point lights as seen from `eye`, or for the
/// instances the water's `mirror` draws first, as it answered them.
///
/// `view_proj` places what is drawn, and `seen` says what is ([`Frame::seen_through`]).
///
/// `weather` is the camera the rain and the snow are kept about and drawn through, where the
/// frame is drawn through one the game's weather would draw in. `view`, the hero's and the
/// robots' instances node by node, gives each robot the body its shadow is cast from
/// ([`robot_shadows`]). `land` is what [`disc_quads`] takes.
#[allow(clippy::too_many_arguments)]
pub fn sync(
    renderer: &mut parkan_render::Renderer,
    device: &wgpu::Device,
    queue: &wgpu::Queue,
    play: &mut Play,
    objects: &Objects,
    view_proj: glam::Mat4,
    seen: glam::Mat4,
    eye: Vec3,
    weather: Option<&parkan_sim::weather::View>,
    view: Option<&OwnView>,
    mirror: Option<&parkan_world::fx::Mirror>,
    land: (&parkan_world::terrain::Levels, f32),
) {
    let shadows = match view {
        Some(v) => robot_shadows(renderer, queue, play, objects, v, seen, eye),
        None => Vec::new(),
    };
    // The draws step the bursts' fall and turn the lumps (docs/11, "Type 10 is a lump of
    // geometry"): the mirror's, where it draws an instance, and the scene's.
    let mirrors = |play: &Play, owner: Owner| owner_in_mirror(play, mirror, owner);
    let drawn = play.effects_drawn(eye, seen, mirror, |owner| mirrors(play, owner));
    play.fx.drawn(play.hero.time_ms, &drawn);
    let sprites = play.sprites_after_mirror(eye, seen, mirror, |owner| mirrors(play, owner));
    // What a lump's first draw lights it with: the frame's own lighting, and the effects' point
    // lights that light everything, and where it is a node's explosion, the exploding object's
    // own -- its owner-only lights, and none of the sun's two where it stands in an interior.
    let lighting = renderer.lighting().clone();
    let points = point_lights(play);
    let lit_as: std::collections::HashMap<u64, LumpOwner> = play
        .fx
        .exploded
        .iter()
        .map(|(&id, &by)| {
            use parkan_world::fx::Exploded;
            let owner = match by {
                Exploded::Hero => LumpOwner { owner: HERO_OWNER, sunless: play.sunless(None) },
                Exploded::Target(t) => LumpOwner { owner: target_owner(t), sunless: play.sunless(Some(t)) },
                Exploded::Round => LumpOwner::WORLD,
            };
            (id, owner)
        })
        .collect();
    let light = EffectLight { frame: lighting, points, owners: lit_as };
    // The mirror drawn into the frame holds the sprites too, turned to its own eye, and the discs,
    // but no shadow and no weather (docs/03-terrain/, "What the mirror draws"). It draws first.
    if let Some(m) = mirror.filter(|m| m.in_frame) {
        let mirrored = play.sprites_after_mirror(m.eye, m.view_proj, mirror, |owner| mirrors(play, owner));
        let mut quads = effect_quads(play, mirrored, m.eye, &light);
        quads.extend(disc_quads(play, m.eye, m.view_proj, &light.frame, land));
        renderer.set_mirrored_sprites(device, queue, (m.view_proj, m.eye, m.floor), &quads);
    }
    let mut quads = effect_quads(play, sprites, eye, &light);
    quads.extend(shadows);
    quads.extend(disc_quads(play, eye, seen, &light.frame, land));
    // The rain and the snow over everything in the world, the depth test off: screen-space
    // quads filed in group 1, layer 8, in the pass the world's draw ends with
    // (`Terrain.dll:0x100754dc`, docs/10, "The weather"). Each corner is the world point drawn
    // that many pixels from its particle.
    if let Some(view) = weather {
        use parkan_render::sprites::{Quad, WEATHER_LAYER};
        for d in play.weather_specks(view) {
            let [r, g, b, alpha] = d.colour;
            quads.push(Quad {
                look: d.look,
                corners: std::array::from_fn(|i| view.nudged(d.speck.anchors[i], d.speck.offsets[i])),
                alpha,
                overlay: true,
                uv: Some(d.speck.uv),
                depth: 0.0,
                layer: WEATHER_LAYER,
                tint: [r, g, b, 2.0],
                one_fog: false,
                shaded: None,
            });
        }
    }
    renderer.set_sprites(device, queue, view_proj, &quads);
    // The same lights as the shade's lighter takes them, and whose each whole placed object is.
    renderer.set_point_lights(&point_lights(play), eye);
    let target_of: std::collections::HashMap<usize, usize> =
        play.battle.placed.iter().enumerate().map(|(t, p)| (p.object, t)).collect();
    for (i, object) in objects.placed.iter().enumerate() {
        if let Some(&t) = target_of.get(object) {
            UnitLight::of(play, Some(t)).put(renderer, queue, i);
        }
    }
    // A dead unit is deleted its controller's +92 ms after it dies (docs/26); a building is
    // never killed. An object drawn node by node has hidden its nodes before.
    for object in std::mem::take(&mut play.killed) {
        if let Some(i) = objects.placed.iter().position(|&p| p == object) {
            renderer.set_instance(queue, i, glam::Mat4::IDENTITY, false);
        }
    }
    for (i, matrix, visible) in play.battle.round_instances() {
        renderer.set_instance(queue, i, matrix, visible);
    }
}

/// Every robot's shadow this frame as quads in group 1's layer 4 (docs/07-objects/, "A robot
/// casts a shadow on the ground under it"), each cell of the shadows' page that is due drawn
/// again on the way. A robot is a unit drawn node by node and the hero on foot; a building
/// casts none, `BldShadowsOn` being 0 (docs/10, "The render settings").
///
/// Each takes the sun's main light ([`parkan_sim::shadow::sun_way`]), and with a cell for it
/// ([`parkan_sim::shadow::Cells::take`]) and its sphere in the camera's six planes with 100 to
/// spare (`Terrain.dll:0x10050f10`) its silhouette is drawn into the cell when due, and the
/// square laid on the landscape ([`parkan_sim::shadow::lay`]); every corner moved toward the
/// eye by 16/65535 of the pass's depth ([`parkan_world::play::pass_nudge`]), and the pieces
/// fanned from their first corner as the item's indices are (`0x10054309`–`0x10054334`).
///
/// A robot's sphere is the agent's, its parts' header spheres joined, which `BeginDraw` asks
/// of the interface `0x18` the mesh's draw hands it (`0x100516a7`, `AniMesh.dll:0x1001506c`,
/// `0x10014580`): [`parkan_world::robot::Robot::collision`] about where the robot is drawn. A
/// building's guns are its own, class 3, and cast nothing (`0x10051609`).
///
/// STAND-IN: docs/07-objects/evidence/shadows.md#a-robot-casts-a-shadow-on-the-ground-under-it
/// -- the twenty a frame are the nearest, where the game's are the first its landscape draws,
/// in the order of their interface `0x18`'s address in memory (`Terrain.dll:0x1001c593`,
/// `0x10024660`, `0x1001c7d2`), which the allocator sets; and the point lights a robot's way
/// and weight take in beside the sun (`0x1005111c`–`0x1005155e`) are left out, so a lamp
/// pushes no shadow.
fn robot_shadows(
    renderer: &mut parkan_render::Renderer,
    queue: &wgpu::Queue,
    play: &mut Play,
    objects: &Objects,
    view: &OwnView,
    view_proj: glam::Mat4,
    eye: Vec3,
) -> Vec<parkan_render::sprites::Quad> {
    use parkan_render::sprites::{PLAIN_TINT, Quad, SHADOWS_LAYER};
    const WHITE: parkan_render::shade::Shaded =
        parkan_render::shade::Shaded { diffuse: [1.0; 3], specular: [0.0; 3] };
    use parkan_sim::shadow;
    let mut quads = Vec::new();
    let Some(look) = renderer.shadow_look() else { return quads };
    let main = renderer.lighting().lights[0];
    let Some((way, weight)) = shadow::sun_way(main.direction, Vec3::from_array(main.colour)) else {
        play.shadow_cells.end_frame();
        return quads;
    };
    let planes = parkan_world::fx::Planes::of(view_proj);
    let mut bodies = robot_bodies(play, objects, view);
    let mut order: Vec<usize> = (0..bodies.len()).collect();
    order.sort_by(|&a, &b| bodies[a].3.0.distance(eye).total_cmp(&bodies[b].3.0.distance(eye)));
    for i in order {
        let (key, tris, axes, (centre, r)) = std::mem::take(&mut bodies[i]);
        if tris.is_empty() || r <= 0.0 || !planes.hold(centre, r + 100.0) {
            continue;
        }
        let size = parkan_sim::effects::seen_size(play.lens, eye, (centre, r));
        let Some(large) = shadow::large_cell(size) else { continue };
        let Some(taken) = play.shadow_cells.take(key, large) else { continue };
        let kept = play.shadow_cells.square(taken.cell);
        let square = match kept {
            Some(sq) if !taken.refresh => sq,
            _ => {
                let Some(sq) = shadow::Square::new(centre, r, way, axes) else { continue };
                let (x, y, cell) = shadow::cell_rect(taken.cell);
                let mut alpha = shadow::silhouette(&tris, &sq, cell);
                shadow::smooth(&mut alpha, cell);
                renderer.write_shadow_cell(queue, x, y, cell, &alpha);
                play.shadow_cells.keep(taken.cell, sq);
                sq
            }
        };
        for piece in shadow::lay(&play.ground, &square, r, weight) {
            let corners: Vec<(Vec3, [f32; 2])> = piece
                .polygon
                .iter()
                .map(|&(q, uv)| {
                    let w = (view_proj * q.extend(1.0)).w;
                    (parkan_world::play::pass_nudge(eye, q, w, 16.0), shadow::page_uv(taken.cell, uv))
                })
                .collect();
            let first = corners[0];
            for pair in corners[1..].windows(2) {
                let (b, c) = (pair[0], pair[1]);
                quads.push(Quad {
                    look,
                    corners: [first.0, b.0, c.0, c.0],
                    alpha: piece.alpha,
                    overlay: false,
                    uv: Some([first.1, b.1, c.1, c.1]),
                    depth: first.0.distance(eye),
                    layer: SHADOWS_LAYER,
                    tint: PLAIN_TINT,
                    one_fog: false,
                    // Its self-light is (1, 1, 1), white whatever the scene colour under it: the
                    // colour is the texel's, black.
                    shaded: Some([WHITE; 4]),
                });
            }
        }
    }
    play.shadow_cells.end_frame();
    quads
}

/// What a robot's shadow is drawn from: its key in the shadows' cells, its triangles in the
/// world, its own three axes and its sphere in the world.
type Body = (u64, Vec<[Vec3; 3]>, [Vec3; 3], (Vec3, f32));

/// Each robot as it is drawn this frame: the hero on foot, out of the world aboard a bot, by
/// its nodes' level-0 slots; every living unit that is a robot by its instances node by node,
/// and no building's guns. Each with its agent's sphere ([`robot_shadows`]).
fn robot_bodies(play: &Play, objects: &Objects, view: &OwnView) -> Vec<Body> {
    use glam::{Mat3, Mat4};
    let triangles = |instance: usize, matrix: Mat4, out: &mut Vec<[Vec3; 3]>| {
        let Some(model) = objects.instances.get(instance).and_then(|i| objects.models.get(i.model)) else {
            return;
        };
        let at = |i: u32| matrix.transform_point3(Vec3::from_array(model.vertices[i as usize].position));
        out.extend(model.indices.as_chunks::<3>().0.iter().map(|t| [at(t[0]), at(t[1]), at(t[2])]));
    };
    let mut bodies: Vec<Body> = Vec::new();
    if !play.hero_away() && play.driving.is_none() {
        let hero = &play.hero;
        let t = hero.time_ms;
        let (position, _) = hero.walker.drawn(t);
        let turn = hero.walker.drawn_turn(t);
        let unit = Mat4::from_translation(position) * Mat4::from_quat(turn);
        let mount = hero.mount();
        let mut tris = Vec::new();
        for &(instance, part, node, variant) in &view.outside {
            let index = match part {
                Mount::Chassis => hero.chassis_part,
                Mount::Turret => hero.turret_part,
            };
            let life = play.battle.combat.hero_life(index).and_then(|l| l.nodes.get(node));
            if !life.map_or(variant == 0, |l| !l.hidden() && l.block() == variant) {
                continue;
            }
            let pose = match part {
                Mount::Chassis => hero.chassis_pose(node),
                Mount::Turret => hero.turret_node(&mount, node),
            };
            triangles(instance, unit * models::pose_matrix(&pose), &mut tris);
        }
        let m = Mat3::from_quat(turn);
        let sphere = (hero.robot.collision_centre(), hero.robot.collision.1);
        bodies.push((u64::MAX, tris, [m.x_axis, m.y_axis, m.z_axis], sphere));
    }
    let mut by_target: std::collections::BTreeMap<usize, Vec<[Vec3; 3]>> = std::collections::BTreeMap::new();
    let robot = |t: usize| play.robots.of(t);
    for &(instance, t, p, node, variant) in &view.targets {
        if robot(t).is_none() || play.deleted(t) || !play.shown(t) {
            continue;
        }
        let Some(part) = play.battle.combat.targets.get(t).and_then(|target| target.parts.get(p)) else {
            continue;
        };
        let shown = match part.life.as_ref().and_then(|l| l.nodes.get(node)) {
            Some(life) => !life.hidden() && life.block() == variant,
            None => variant == 0,
        };
        if !shown {
            continue;
        }
        let matrix = models::pose_matrix(&part.nodes[node]) * Mat4::from_scale(Vec3::splat(part.scale));
        triangles(instance, matrix, by_target.entry(t).or_default());
    }
    for (t, tris) in by_target {
        let Some(robot) = robot(t) else { continue };
        let q = robot.placement().rotation;
        let turn = glam::Quat::from_xyzw(q[1] as f32, q[2] as f32, q[3] as f32, q[0] as f32);
        let m = Mat3::from_quat(turn.normalize());
        let sphere = (robot.collision_centre(), robot.collision.1);
        bodies.push((t as u64, tris, [m.x_axis, m.y_axis, m.z_axis], sphere));
    }
    bodies
}

/// Which of the hero's meshes a node of its own view belongs to.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Mount {
    Chassis,
    Turret,
}

/// The player's unit as its own view draws it: an instance for each node with a fifth
/// slot, following that node's pose.
#[derive(Clone)]
pub struct OwnView {
    nodes: Vec<(usize, Mount, usize)>,
    /// The hero from outside, for its own panel: an instance for each level-0 slot of each
    /// variant its nodes' stages draw, hidden from the scene.
    outside: Vec<(usize, Mount, usize, usize)>,
    /// Which object each instance places, `usize::MAX` for a node's.
    placed: Vec<usize>,
    /// Every target with node life drawn node by node: an instance, the target, its part,
    /// the node and the variant that instance draws.
    targets: Vec<(usize, usize, usize, usize, usize)>,
    /// The instance the unit panels draw in place of one of `outside`'s or `targets`': the same
    /// node's shape at [`models::PANEL_LEVEL`], hidden from the scene, or that very instance
    /// where the two levels are one slot. A node with no slot at that level has none.
    figures: std::collections::HashMap<usize, usize>,
    /// A boarded bot's own view: an instance for each node's fifth slot, with the target, its
    /// part and the node (docs/39, "The view and the HUD").
    cockpits: Vec<(usize, usize, usize, usize)>,
    /// The ground material each machine's nodes are drawn in while its camouflage is on: a
    /// target's, or the hero's for `None`.
    camouflage: std::collections::HashMap<Option<usize>, String>,
    /// The models whose looks that changed since the renderer was last told
    /// ([`OwnView::take_redressed`]).
    redressed: Vec<usize>,
}

impl OwnView {
    /// The models a camouflage has dressed or undressed since the last call, for the renderer
    /// to take their looks again.
    pub fn take_redressed(&mut self) -> Vec<usize> {
        std::mem::take(&mut self.redressed)
    }

    /// `instance`, and the one a panel draws in its place where that is another.
    fn with_figure(&self, instance: usize) -> impl Iterator<Item = usize> + use<> {
        let figure = self.figures.get(&instance).copied().filter(|&f| f != instance);
        std::iter::once(instance).chain(figure)
    }
}

/// Add an instance, hidden, for `node`'s level-0 shape of `variant`, and with it the one the
/// unit panels draw ([`OwnView::figures`]); the first, or `None` where the node draws nothing.
fn add_node(
    objects: &mut Objects,
    figures: &mut std::collections::HashMap<usize, usize>,
    loaded: &parkan_world::assembly::LoadedMesh,
    (node, variant): (usize, usize),
    in_mirror: bool,
    skins: &mut impl models::Skins,
) -> Result<Option<usize>> {
    let mut add = |level: usize, in_mirror: bool| -> Result<Option<usize>> {
        let Some(model) = models::build_node(loaded, node, level, variant, skins)? else { return Ok(None) };
        objects.models.push(model);
        objects.instances.push(models::Instance {
            model: objects.models.len() - 1,
            position: [0.0; 3],
            rotation: 0.0,
            scale: 1.0,
            hidden: true,
            in_mirror,
            own_view: false,
        });
        objects.placed.push(usize::MAX);
        Ok(Some(objects.instances.len() - 1))
    };
    let Some(instance) = add(0, in_mirror)? else { return Ok(None) };
    let slot = |level| loaded.mesh.nodes[node].slot_for_lod(level, variant);
    let figure = match slot(models::PANEL_LEVEL) {
        same if same == slot(0) => Some(instance),
        Some(_) => add(models::PANEL_LEVEL, false)?,
        None => None,
    };
    if let Some(figure) = figure {
        figures.insert(instance, figure);
    }
    Ok(Some(instance))
}

/// Draw the hero from now on as its own view does (docs/07-objects/, "The fifth slot is
/// what the unit's own view draws"): every node's slot `variant × 5 + 4`, the cockpit and
/// whatever of the hull and guns has one, and nothing of a node without. The hero's
/// placement, its level 0, leaves `objects`. The chassis and the turret are the meshes
/// the hero poses; Mission 01's hero has no other part.
///
/// They go in a pass of their own after the scene and its effects, near 0.05 and far 10
/// ([`parkan_render::frame::PassPlanes::OWN_VIEW`]), so a cockpit is neither cut by the world's
/// near plane nor hidden by anything in the world.
///
/// STAND-IN: docs/07-objects/evidence/meshes.md#a-layer-is-a-pass-and-the-cockpits-two-are-a-frustum-of-their-own
/// -- the effects of the unit the camera rides go between the two in the game: its mesh's draw
/// files its own manager's sprites in layer 7, with a near plane of 0.2 and the depth test off,
/// after every sprite of the world and before the cockpit (`AniMesh.dll:0x100151ac`,
/// `Terrain.dll:0x10042930`; docs/11, "Which draw reaches a unit's own manager"). Here they are
/// filed with the world's, depth-tested and cut at 0.5.
pub fn own_view(objects: &mut Objects, store: &mut TextureStore, play: &Play) -> Result<OwnView> {
    // Every whole model drawn node by node leaves first: removing one shifts the instances
    // after it, so no node's instance may be counted before the last removal.
    let noded: Vec<usize> =
        (0..play.battle.combat.targets.len()).filter(|&t| play.drawn_by_node(t)).collect();
    let leaving: Vec<usize> = std::iter::once(play.hero.object)
        .chain(noded.iter().map(|&t| play.battle.placed[t].object))
        .collect();
    for object in leaving {
        if let Some(i) = objects.placed.iter().position(|&p| p == object) {
            objects.placed.remove(i);
            objects.instances.remove(i);
        }
    }
    // The hero's record writes its clan's sign as every unit's does (docs/07, "Who picks an
    // object mesh's material track"). No hero mesh carries a material with a second track.
    let hero_track = usize::try_from(play.player_clan).unwrap_or(0);
    let mut nodes = Vec::new();
    for (mount, loaded) in [(Mount::Chassis, &play.hero.chassis), (Mount::Turret, &play.hero.turret)] {
        for node in 0..loaded.mesh.nodes.len() {
            let skins = &mut models::OnTrack { skins: &mut *store, track: hero_track };
            let Some(model) = models::build_view_node(loaded, node, 0, skins)? else {
                continue;
            };
            objects.models.push(model);
            objects.instances.push(models::Instance {
                model: objects.models.len() - 1,
                position: [0.0; 3],
                rotation: 0.0,
                scale: 1.0,
                hidden: true,
                in_mirror: false,
                own_view: true,
            });
            objects.placed.push(usize::MAX);
            nodes.push((objects.instances.len() - 1, mount, node));
        }
    }
    let mut outside = Vec::new();
    let mut figures = std::collections::HashMap::new();
    for (mount, loaded, part) in [
        (Mount::Chassis, &play.hero.chassis, play.hero.chassis_part),
        (Mount::Turret, &play.hero.turret, play.hero.turret_part),
    ] {
        let life = play.battle.combat.hero_life(part);
        for node in 0..loaded.mesh.nodes.len() {
            let stages = life.and_then(|l| l.nodes.get(node)).map_or(1, |l| l.stages);
            for variant in 0..usize::from(stages) {
                let skins = &mut models::OnTrack { skins: &mut *store, track: hero_track };
                // The hero is a robot, class 4, which the mirror's mask leaves out.
                if let Some(i) = add_node(objects, &mut figures, loaded, (node, variant), false, skins)? {
                    outside.push((i, mount, node, variant));
                }
            }
        }
    }
    // A unit or building that takes damage is drawn from its nodes, each at its own pose,
    // in place of the model built whole at rest: every level-0 slot of each variant its
    // stages draw, one shown at a time (docs/26, "What a damaged node, a destroyed part and
    // a dead unit draw"). A robot's nodes move with it, and a knocked-off part flies.
    let mut targets = Vec::new();
    for t in noded {
        let target = &play.battle.combat.targets[t];
        for (p, part) in target.parts.iter().enumerate() {
            let Some(loaded) = play.battle.placed.get(t).and_then(|x| x.meshes.get(p)) else { continue };
            for node in 0..part.mesh.nodes.len() {
                let stages = part.life.as_ref().and_then(|l| l.nodes.get(node)).map_or(1, |l| l.stages);
                for variant in 0..usize::from(stages) {
                    let skins = &mut models::OnTrack { skins: &mut *store, track: play.insignia(t) };
                    let mirrored = target_in_mirror(play, t);
                    let at = (node, variant);
                    if let Some(i) = add_node(objects, &mut figures, loaded, at, mirrored, skins)? {
                        targets.push((i, t, p, node, variant));
                    }
                }
            }
        }
    }
    Ok(OwnView {
        nodes,
        outside,
        placed: objects.placed.clone(),
        targets,
        figures,
        cockpits: Vec::new(),
        camouflage: std::collections::HashMap::new(),
        redressed: Vec::new(),
    })
}

/// Every machine's nodes in the material of the ground under it while its camouflage is on, and
/// in their own again when it goes off or the machine leaves the ground: every batch, of a
/// view's own geometry and of the hull another eye sees, on track 0 (docs/07, "What a
/// camouflaged machine wears"). The ground contact asks for the detection shield's state and
/// nothing else (`Control.dll:0x1001a923`), so the AI's machines wear it as the player's do
/// (docs/25, "When the AI wears it"). The models changed go to [`OwnView::take_redressed`].
fn wear_camouflage(
    objects: &mut Objects,
    store: &mut TextureStore,
    view: &mut OwnView,
    play: &Play,
) -> Result<()> {
    for machine in std::iter::once(None).chain(play.robots.iter().map(|(t, _)| Some(*t))) {
        let wears = play.camouflage_of(machine);
        if wears == view.camouflage.get(&machine).map(String::as_str) {
            continue;
        }
        let look = wears.map(|name| store.look(name)).transpose()?;
        let instances: Vec<usize> = match machine {
            None => {
                let outside = view.outside.iter().flat_map(|o| view.with_figure(o.0));
                view.nodes.iter().map(|n| n.0).chain(outside).collect()
            }
            Some(t) => {
                let hull = view.targets.iter().filter(|e| e.1 == t).flat_map(|e| view.with_figure(e.0));
                hull.chain(view.cockpits.iter().filter(|c| c.1 == t).map(|c| c.0)).collect()
            }
        };
        for instance in instances {
            let model = objects.instances[instance].model;
            if objects.models[model].wear_ground(look.as_ref()) {
                view.redressed.push(model);
            }
        }
        match wears {
            Some(name) => view.camouflage.insert(machine, name.to_owned()),
            None => view.camouflage.remove(&machine),
        };
    }
    Ok(())
}

/// Units the play has made since the last call, drawn node by node as `own_view` draws a
/// target, and the insignia of what changed owner: whether any was added or wears another
/// emblem, and the world must be uploaded again. And every camouflaged machine's dress, whose
/// models alone the renderer takes again ([`OwnView::take_redressed`]).
pub fn add_targets(
    objects: &mut Objects,
    store: &mut TextureStore,
    view: &mut OwnView,
    play: &mut Play,
) -> Result<bool> {
    let mut added = std::mem::take(&mut play.added);
    // A boarded bot's cockpit, or a tower's in its manual control, the first time it is driven.
    if let Some(t) = play.driving.as_ref().map(|d| d.target)
        && !view.cockpits.iter().any(|c| c.1 == t)
        && let Some(robot) = play.machine(t)
    {
        for (p, part) in robot.parts.iter().enumerate() {
            for node in 0..part.mesh.mesh.nodes.len() {
                let skins = &mut models::OnTrack { skins: &mut *store, track: play.insignia(t) };
                let Some(model) = models::build_view_node(&part.mesh, node, 0, skins)? else { continue };
                objects.models.push(model);
                objects.instances.push(models::Instance {
                    model: objects.models.len() - 1,
                    position: [0.0; 3],
                    rotation: 0.0,
                    scale: 1.0,
                    hidden: true,
                    in_mirror: false,
                    own_view: true,
                });
                objects.placed.push(usize::MAX);
                view.placed.push(usize::MAX);
                view.cockpits.push((objects.instances.len() - 1, t, p, node));
            }
        }
        if view.cockpits.iter().any(|c| c.1 == t) {
            added.push(usize::MAX);
            // It dresses with the rest of a camouflaged machine.
            view.camouflage.remove(&Some(t));
        }
    }
    let added: Vec<usize> = added;
    // A captured target's nodes draw on its new clan's track from the next frame (docs/07, "Who
    // picks an object mesh's material track"), its own view's among them.
    let mut reskinned = false;
    for t in std::mem::take(&mut play.reskinned) {
        let track = play.insignia(t);
        let nodes = view.targets.iter().filter(|e| e.1 == t).flat_map(|e| view.with_figure(e.0));
        let cockpit = view.cockpits.iter().filter(|c| c.1 == t).map(|c| c.0);
        for instance in nodes.chain(cockpit) {
            let model = objects.instances[instance].model;
            reskinned |= objects.models[model].wear_track(&mut *store, track)?;
        }
    }
    for &t in added.iter().filter(|&&t| t != usize::MAX) {
        let target = &play.battle.combat.targets[t];
        for (p, part) in target.parts.iter().enumerate() {
            let Some(loaded) = play.battle.placed.get(t).and_then(|x| x.meshes.get(p)) else { continue };
            for node in 0..part.mesh.nodes.len() {
                let stages = part.life.as_ref().and_then(|l| l.nodes.get(node)).map_or(1, |l| l.stages);
                for variant in 0..usize::from(stages) {
                    let skins = &mut models::OnTrack { skins: &mut *store, track: play.insignia(t) };
                    let mirrored = target_in_mirror(play, t);
                    let at = (node, variant);
                    if let Some(i) = add_node(objects, &mut view.figures, loaded, at, mirrored, skins)? {
                        view.placed.resize(objects.placed.len(), usize::MAX);
                        view.targets.push((i, t, p, node, variant));
                    }
                }
            }
        }
    }
    wear_camouflage(objects, store, view, play)?;
    Ok(!added.is_empty() || reskinned)
}

/// How far a briefing's viewport stands in from the picture's top and bottom, pixels
/// (`iron3d.dll:0x100319e0`).
const BRIEFING_EDGE: u32 = 75;

/// What a frame of the mission is drawn from: the camera and the picture's size, the sky's clock,
/// and whether the camera is a briefing's.
#[derive(Clone, Copy)]
pub struct Frame {
    /// Where the fog is measured from, what the flare's gate looks along, and the field of view a
    /// portal quad's fade is scaled by.
    pub eye: hero::Eye,
    pub view_proj: glam::Mat4,
    pub size: (u32, u32),
    /// Seconds into the mission.
    pub seconds: f64,
    pub briefing: bool,
}

impl Frame {
    /// The camera the rain and the snow are kept about and drawn through.
    pub fn weather(&self) -> parkan_sim::weather::View {
        let (e, (width, height)) = (&self.eye, self.size);
        parkan_sim::weather::View::new(e.position, e.forward, e.up, e.fov_x, (width as f32, height as f32))
    }

    pub fn meets_liquid(&self, world: &World) -> bool {
        meets_liquid(world, self.eye.position, self.seen_through(), self.eye.fov_x)
    }

    /// The camera its objects and the landscape's cells are taken as seen through. A camera's six
    /// planes and its far rectangle are its viewport's, whose height over its width is their
    /// slope (`Terrain.dll:0x1008247a`-`0x100825c5`), and a briefing's viewport is not the
    /// picture: it is created at, and put back each frame to, (0, 75) to (the width, the height
    /// less 75), in pixels (`iron3d.dll:0x100319e0`, `0x100317ee`). So a tree under the lower
    /// bar is out of view, and its smoke with it.
    pub fn seen_through(&self) -> glam::Mat4 {
        let (width, height) = self.size;
        if !self.briefing || height <= 2 * BRIEFING_EDGE {
            return self.view_proj;
        }
        crate::camera::first_person(&self.eye, width as f32 / (height - 2 * BRIEFING_EDGE) as f32)
    }
}

/// Hand the renderer all of a frame but its HUD: the light, the sky and the flare, and with a play
/// the battle ([`sync`]) and the view from its cockpit ([`place_own_view`]). The window's frames
/// and a `--screenshot` both come through here, so what one draws the other does.
///
/// `liquid_met` is whether the frame before met a liquid's face, which draws the water's mirror in
/// this one (docs/03-terrain/, "When it draws"), and is left saying whether this one did.
///
/// The light the HUD's model views are drawn in is handed back: they are cameras of their own, and
/// the infrared is the scene camera's flag alone, cleared before anything else is drawn
/// (`Terrain.dll:0x1008481a`).
pub fn set_frame(
    renderer: &mut parkan_render::Renderer,
    gpu: &parkan_render::Gpu,
    world: &World,
    play: Option<&mut Play>,
    view: Option<&OwnView>,
    frame: &Frame,
    liquid_met: &mut bool,
) -> Option<parkan_render::frame::Lighting> {
    let &Frame { eye, view_proj, size, seconds, briefing } = frame;
    let (at, field) = (eye.position, eye.fov_x);
    // The camera's infrared is the view's flag `0x20`, which the hero's N turns; the briefing
    // runs before any input does.
    let infrared = !briefing && play.as_deref().is_some_and(|p| p.infrared());
    let line_clear = sun_line_clear(world, play.as_deref(), seconds, at, eye.far);
    let lit = |infrared| lighting(world, seconds, at, eye.forward, field, infrared, line_clear);
    renderer.set_field(field);
    if let Some((lighting, colours)) = lit(infrared) {
        renderer.set_lighting(lighting);
        renderer.set_dome_colours(colours);
        renderer.set_sky_layers(sky_layers(world, seconds));
        renderer.set_body_sprites(&gpu.device, body_sprites(world, seconds, infrared));
        renderer.set_flare(&gpu.device, flare(world, seconds, infrared, line_clear));
    }
    if let Some(play) = play {
        // The effects' levels are cut from their size in this picture's own pixels (docs/11,
        // "An instance's level").
        play.lens = parkan_sim::effects::Lens::new(size.0 as f32, field);
        let due = std::mem::replace(liquid_met, frame.meets_liquid(world));
        renderer.set_mirror_due(due);
        let reflections = if due { renderer.reflections() } else { Reflections::Off };
        let mirror = mirror(world, reflections, view_proj, at, field, size);
        // A camera in a building's room is not handed the weather's pass (docs/10, "The
        // weather").
        let weather = (!play.in_a_room(at)).then(|| frame.weather());
        let (device, queue) = (&gpu.device, &gpu.queue);
        let (weather, mirror) = (weather.as_ref(), mirror.as_ref());
        let seen = frame.seen_through();
        let land = (&world.terrain.levels, field);
        sync(renderer, device, queue, play, &world.objects, view_proj, seen, at, weather, view, mirror, land);
        if let Some(v) = view {
            let outside = briefing || play.view_mode().shows_cursor() || play.outer_shows();
            let on_a_unit = !briefing && play.camera_on_a_unit();
            place_own_view(renderer, queue, v, play, outside, (at, field, on_a_unit));
        }
    }
    lit(false).map(|l| l.0)
}

/// Put each node of the hero's own view where the hero's pose has it this frame: the
/// chassis playing its frames, the turret its channels, as the eye is placed. From
/// `outside`, as a briefing's camera sees it, the hero is drawn whole instead: each node's
/// level-0 slot of the variant its stage draws.
///
/// A building drawn node by node draws only the cells the drawing camera, by its position, its
/// field of view and whether it hangs on a unit, sees through its portals ([`Play::drawn_cells`]).
pub fn place_own_view(
    renderer: &mut parkan_render::Renderer,
    queue: &wgpu::Queue,
    view: &OwnView,
    play: &Play,
    outside: bool,
    (at, field, unit_camera): (Vec3, f32, bool),
) {
    use glam::Mat4;
    // Aboard a bot the hero is out of the world, and the bot's cockpit is drawn in place of
    // its hull (docs/39, "Boarding"). In an HQ's command view the hero stays aboard, and the
    // HQ, driven by its AI, is drawn whole. Driving from afar or at a building's guns, the hero
    // stands in its room and the view is the driven one's.
    let driven = play.driving.as_ref().map(|d| d.target);
    let away = play.hero_away() || driven.is_some();
    let first_person = !outside && !away;
    let outside = outside && !away;
    let hero = &play.hero;
    let t = hero.time_ms;
    let (position, _) = hero.walker.drawn(t);
    let unit = Mat4::from_translation(position) * Mat4::from_quat(hero.walker.drawn_turn(t));
    let mount = hero.mount();
    let hero_light = UnitLight::of(play, None);
    let mut lights: std::collections::HashMap<usize, UnitLight> = std::collections::HashMap::new();
    let mut light_of = |t: usize| *lights.entry(t).or_insert_with(|| UnitLight::of(play, Some(t)));
    for &(instance, part, node) in &view.nodes {
        let pose = match part {
            Mount::Chassis => hero.chassis_pose(node),
            Mount::Turret => hero.turret_node(&mount, node),
        };
        renderer.set_instance(queue, instance, unit * models::pose_matrix(&pose), first_person);
        // The mirror's camera is not one of the unit's own views, so in it the unit is drawn whole
        // (`AniMesh.dll:0x10014bdb`).
        renderer.set_mirrored(instance, false);
        // The cockpit is the hero's own mesh drawn at its own view's level, and lit as the hero.
        hero_light.put(renderer, queue, instance);
    }
    // From the outer camera a boarded bot is drawn whole, as any other unit.
    let driven = driven.filter(|_| !play.outer_shows());
    let robot_of = |t: usize| play.machine(t);
    for &(instance, t, p, node) in &view.cockpits {
        let robot = (Some(t) == driven).then(|| robot_of(t)).flatten();
        let placed = robot.map(|r| models::pose_matrix(&r.placement().compose(&r.part_pose(p, node))));
        renderer.set_model_phase(instance, robot.and_then(|r| r.material_phase(p, node)));
        renderer.set_instance(queue, instance, placed.unwrap_or(Mat4::IDENTITY), placed.is_some());
        renderer.set_mirrored(instance, false);
        light_of(t).put(renderer, queue, instance);
    }
    for &(instance, part, node, variant) in &view.outside {
        let index = match part {
            Mount::Chassis => hero.chassis_part,
            Mount::Turret => hero.turret_part,
        };
        let life = play.battle.combat.hero_life(index).and_then(|l| l.nodes.get(node));
        let stands = !away && life.map_or(variant == 0, |l| !l.hidden() && l.block() == variant);
        renderer.set_instance(queue, instance, Mat4::IDENTITY, false);
        if !stands {
            continue;
        }
        let pose = match part {
            Mount::Chassis => hero.chassis_pose(node),
            Mount::Turret => hero.turret_node(&mount, node),
        };
        renderer.move_instance(queue, instance, unit * models::pose_matrix(&pose));
        if outside {
            renderer.set_instance(queue, instance, unit * models::pose_matrix(&pose), true);
        }
        renderer.set_mirrored(instance, true);
        hero_light.put(renderer, queue, instance);
    }
    let mut cells: std::collections::HashMap<usize, Option<Vec<Vec<bool>>>> =
        std::collections::HashMap::new();
    let mut doorways: std::collections::HashMap<usize, Vec<usize>> = std::collections::HashMap::new();
    for &(instance, t, p, node, variant) in &view.targets {
        let Some(part) = play.battle.combat.targets.get(t).and_then(|target| target.parts.get(p)) else {
            continue;
        };
        let celled = cells
            .entry(t)
            .or_insert_with(|| play.drawn_cells(t, at, field, unit_camera))
            .as_ref()
            .and_then(|c| c.get(p)?.get(node).copied());
        let shown = celled != Some(false)
            && match part.life.as_ref().and_then(|l| l.nodes.get(node)) {
                Some(life) => !life.hidden() && life.block() == variant,
                None => variant == 0,
            };
        let stands = shown && !play.deleted(t) && play.shown(t);
        let visible = stands && Some(t) != driven;
        // A tracked chassis's belt runs with the track under it, not with the world clock:
        // its device plays the material (docs/28, "The belt is a material a channel plays").
        let phase = robot_of(t).and_then(|r| r.material_phase(p, node));
        for drawn in view.with_figure(instance) {
            renderer.set_model_phase(drawn, phase);
        }
        // Only a building's own mesh, its part 0, has doorways.
        if p == 0 {
            let shut = doorways.entry(t).or_insert_with(|| play.shut_doorways(t));
            renderer.set_passed_over(instance, shut);
        }
        renderer.set_instance(queue, instance, node_matrix(part, node), visible);
        if stands && !visible {
            renderer.move_instance(queue, instance, node_matrix(part, node));
            renderer.set_mirrored(instance, true);
        }
        light_of(t).put(renderer, queue, instance);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Mission 01's second bridge, its lamps lit, the night not over, 1.5 s in, past the lamp's
    /// rim alone. The water's mirror draws first and its answer stands for the scene
    /// (docs/03-terrain/, "A sprite that goes without the depth test"); the mirror asks only
    /// what it draws, and a sign light's 15.89-m sphere draws in its 256 pixels within 313 m of
    /// its eye. The red sign light on the bridge's east pylon, at (809, 771, 6.3):
    ///
    /// - from 3 m over the lake south-east of it, at (825, 748), is in view, and the mirrored
    ///   eye's line to it meets the water sheet: it is lost from the scene;
    /// - from 3 m over the bridge's deck, at (800, 748), is under the deck, and the mirrored eye
    ///   has it in view: it is drawn.
    ///
    /// The engine asked both from the scene's eye before. A sweep of 2501 such eyes about the two
    /// bridges changes 8532 answers, every one of the ten lamps': each green sign light is lost
    /// from 1086 to 1203 of them, the two small lights from 834 and 910, and each red sign light
    /// gained at 435 to 507.
    #[test]
    #[ignore = "needs the game install"]
    fn a_lamp_is_seen_in_the_scene_as_the_water_mirror_answered() {
        use parkan_world::fx::Owner;
        let game = parkan_formats::gamedir::find(None).expect("a Parkan install: set PARKAN_DIR");
        let flags = "--mission MISSIONS/CAMPAIGN/CAMPAIGN.00/Mission.01 --skip-briefing --ticks 90";
        let args = crate::args(flags.split(' ').map(str::to_owned)).unwrap();
        let loaded = load(&game, args.mission()).unwrap();
        let world = world(&game, &loaded, &mut |_| {}).unwrap();
        let mut play = play(&game, &loaded, &args, &mut |_| {}).unwrap().unwrap();
        crate::rehearse(&mut play, &loaded, &args);
        let field = play.eye().fov_x;
        let (owner, lamp) = play
            .fx
            .instances
            .iter()
            .find(|(_, i)| {
                i.effect.name == "f_signlight_r" && i.test_point().is_some_and(|p| (p.x - 808.8).abs() < 1.0)
            })
            .map(|(o, i)| (*o, i))
            .expect("the bridge's lamp");
        let point = lamp.test_point().unwrap();
        let mirrors = |owner: Owner| owner_in_mirror(&play, None, owner);
        assert!(mirrors(owner), "a building's manager is in the mirror");
        // Three metres over whatever is under the eye, the water or the bridge's deck.
        let over = |x: f32, y: f32| {
            let floor = play.ground.below(x, y, 200.0).map_or(f32::MIN, |h| h.point.z);
            Vec3::new(x, y, floor.max(play.ground.water(x, y, 0.0).unwrap_or(f32::MIN)) + 3.0)
        };
        for (eye, before, now) in [(over(825.0, 748.0), true, false), (over(800.0, 748.0), false, true)] {
            let mirror = mirror(&world, Reflections::Shifted, glam::Mat4::IDENTITY, eye, field, (1024, 768))
                .expect("Tut_1 has water");
            assert_eq!(play.point_seen(owner, lamp, point, eye, None, &mirrors), before, "from {eye}");
            assert_eq!(
                play.point_seen(owner, lamp, point, eye, Some(&mirror), &mirrors),
                now,
                "from {eye}, after the mirror"
            );
        }
    }

    /// The Arrival's two bridges (C01 M02) from where the Let's Play's briefing stands at 370.97 s
    /// ("Part 1", 9_rcJkRzgZQ, 3840 × 2160): the eye (743.4, 193.9, 141.7) looking along
    /// (−0.670, 0.741, −0.048), fitted to the four green sign lights on the pylons through the
    /// briefing's 1.04 rad (docs/03-terrain/, "A sprite that goes without the depth test").
    /// The scene's eye sees all three lamps below. The line from the mirrored eye is cut short of
    /// the near bridge's east green, by a rise of the ground, and of its deck lamp, by a
    /// building's faces, the ground being clear; it reaches the far bridge's deck lamp.
    ///
    /// The recording, whose machine ran `REFLECTION`, shows the east green dark from 369.07 to
    /// 371.48 s with its pylon's top in plain view, the deck lamp dark throughout and the far one
    /// lit throughout. `REFLECTION`'s mirror is the screen's size, so its levels are the scene's
    /// and it asks all three. The install's `REFLECTION_SHIFTED`, which the engine draws, asks
    /// the green from the mirrored eye too, and the 7.94-m deck lamp, under 10 pixels in its 256,
    /// from the scene's.
    #[test]
    #[ignore = "needs the game install"]
    fn the_arrivals_bridge_lamps_go_dark_as_the_mirrored_eye_answers() {
        use parkan_world::fx::Owner;
        let game = parkan_formats::gamedir::find(None).expect("a Parkan install: set PARKAN_DIR");
        let flags = "--mission MISSIONS/CAMPAIGN/CAMPAIGN.01/Mission.02 --skip-briefing --ticks 90";
        let args = crate::args(flags.split(' ').map(str::to_owned)).unwrap();
        let loaded = load(&game, args.mission()).unwrap();
        let world = world(&game, &loaded, &mut |_| {}).unwrap();
        let mut play = play(&game, &loaded, &args, &mut |_| {}).unwrap().unwrap();
        crate::rehearse(&mut play, &loaded, &args);
        let lamp = |name: &str, at: Vec3| {
            play.fx
                .instances
                .iter()
                .find(|(_, i)| i.effect.name == name && i.test_point().is_some_and(|p| p.distance(at) < 1.0))
                .map(|(o, i)| (*o, i, i.test_point().unwrap()))
                .unwrap_or_else(|| panic!("{name} at {at}"))
        };
        let east_green = lamp("f_signlight_g", Vec3::new(533.8, 419.6, 146.3));
        let near_deck = lamp("f_smalllight_r", Vec3::new(498.8, 468.9, 135.8));
        let far_deck = lamp("f_smalllight_r", Vec3::new(528.4, 471.1, 135.8));

        let forward = Vec3::new(-0.6703, 0.7405, -0.0483).normalize();
        let right = Vec3::Z.cross(forward).normalize();
        let eye = parkan_world::hero::Eye {
            position: Vec3::new(743.4, 193.9, 141.7),
            forward,
            up: forward.cross(right),
            fov_x: 1.04,
            near: 3.0,
            far: 700.0,
        };
        let scene = crate::camera::first_person(&eye, 4.0 / 3.0);
        let through = |way| {
            mirror(&world, way, scene, eye.position, eye.fov_x, (1920, 1440)).expect("map 11 has water")
        };
        let shifted = through(Reflections::Shifted);
        // `REFLECTION`: the scene's camera mirrored in the water plane, over the whole screen.
        let screen = through(Reflections::InFrame);
        let every = |owner: Owner| owner_in_mirror(&play, Some(&screen), owner);
        let in_mirror = |owner: Owner| owner_in_mirror(&play, None, owner);
        for (name, (owner, instance, point), drawn, as_shifted) in [
            ("the east green", east_green, false, false),
            ("the near deck lamp", near_deck, false, true),
            ("the far deck lamp", far_deck, true, true),
        ] {
            // Lit, the night not over: the ball and the glow open past the lamp's rim.
            let radius = instance.sphere(play.hero.time_ms).map_or(0.0, |(_, r)| r);
            assert!(radius > 7.0, "{name} is lit: {radius}");
            assert!(
                play.point_seen(owner, instance, point, eye.position, None, &every),
                "{name}, from the eye"
            );
            assert_eq!(
                play.point_seen(owner, instance, point, eye.position, Some(&screen), &every),
                drawn,
                "{name}, after REFLECTION's mirror"
            );
            assert_eq!(
                play.point_seen(owner, instance, point, eye.position, Some(&shifted), &in_mirror),
                as_shifted,
                "{name}, after REFLECTION_SHIFTED's"
            );
        }
    }

    /// The water's mirror is drawn only in a frame after one whose scene met a liquid's face
    /// (`Terrain.dll:0x10044488`, `0x10046b40`, `0x10042910`; docs/03-terrain/, "When it
    /// draws"). On Mission 01, 3 m over the ground at (300, 300), the hero's field on a 4:3 view
    /// meets none looking north, up the map's y, and the lake looking east; 3 m over the lake by
    /// the bridges every heading meets it, the eye's own cell holding water. The engine mirrored
    /// in every frame of a map with water before, so a lamp was asked from the mirrored eye
    /// wherever the eye looked.
    #[test]
    #[ignore = "needs the game install"]
    fn the_mirror_waits_for_a_frame_that_met_the_water() {
        let game = parkan_formats::gamedir::find(None).expect("a Parkan install: set PARKAN_DIR");
        let flags = "--mission MISSIONS/CAMPAIGN/CAMPAIGN.00/Mission.01 --skip-briefing";
        let args = crate::args(flags.split(' ').map(str::to_owned)).unwrap();
        let loaded = load(&game, args.mission()).unwrap();
        let world = world(&game, &loaded, &mut |_| {}).unwrap();
        let land = &world.terrain.land;
        let field_y = 2.0 * (0.65f32.tan() * 0.75).atan();
        let looking = |x: f32, y: f32, toward: Vec3| {
            let eye = Vec3::new(x, y, land.height_at(x, y).expect("on the map") + 3.0);
            let view = glam::Mat4::look_at_rh(eye, eye + toward, Vec3::Z);
            meets_liquid(&world, eye, glam::Mat4::perspective_rh(field_y, 4.0 / 3.0, 0.5, 700.0) * view, 1.3)
        };
        assert!(!looking(300.0, 300.0, Vec3::Y), "inland, looking north");
        assert!(looking(300.0, 300.0, Vec3::X), "looking east over the lake");
        for k in 0..8 {
            let a = k as f32 * std::f32::consts::TAU / 8.0;
            assert!(looking(825.0, 748.0, Vec3::new(a.cos(), a.sin(), 0.0)), "over the lake, heading {k}");
        }
    }

    /// A lump is lit once, at its first draw, and keeps those colours whatever the lights do after
    /// (`Effect.dll:0x1000be08`–`0x1000bead`; docs/11, "Type 10 is a lump of geometry"): its corner
    /// facing the sun takes the sun on its diffuse over its ambient, and the one facing away its
    /// ambient alone.
    #[test]
    fn a_lump_keeps_the_colours_its_first_draw_lit_it_with() {
        use parkan_render::frame::{Light, Lighting};
        use parkan_sim::effects::{Facet, Sprite};

        let facet = Facet {
            corners: [Vec3::ZERO, Vec3::X, Vec3::Y],
            uv: [[0.0; 2]; 3],
            normals: [Vec3::Z, Vec3::NEG_Z, Vec3::Z],
        };
        let lump = Sprite {
            material: "NE_Gibs_Stn".into(),
            centre: Vec3::ZERO,
            along: Vec3::ZERO,
            width: 0.0,
            height: 0.0,
            alpha: 1.0,
            overlay: false,
            lengthwise: false,
            repeat: [0.0, 1.0],
            age_ms: 0.0,
            phase: 0.0,
            unfogged: false,
            dome: None,
            frame: None,
            matrix: None,
            facets: vec![facet],
            lump: Some((5, 1)),
            colour: [1.0; 3],
        };
        let look = parkan_world::fx::Look {
            texture: None,
            blend_mode: 0,
            ambient: [0.5; 3],
            cell: [0.0, 0.0, 1.0, 1.0],
            diffuse: [0.5; 3],
            specular: [0.0; 3],
            power: 0,
        };
        let sun = Lighting {
            lights: [Light { direction: Vec3::NEG_Z, colour: [0.5; 3] }, Light::OFF],
            scene_colour: [0.0; 3],
            ..Default::default()
        };
        let mut kept = std::collections::HashMap::new();
        let first = lump_colours(&lump, Some(&look), &sun, &[], &mut kept);
        let byte = parkan_render::shade::byte;
        assert_eq!(first[0][0].diffuse, [byte(0.75); 3], "0.5 + 0.5 × 0.5 facing the sun");
        assert_eq!(first[0][1].diffuse, [byte(0.5); 3], "its ambient alone facing away");
        let night = Lighting { lights: [Light::OFF; 2], ..sun };
        assert_eq!(lump_colours(&lump, Some(&look), &night, &[], &mut kept), first, "kept");
        let other = Sprite { lump: Some((5, 2)), ..lump };
        assert_eq!(lump_colours(&other, Some(&look), &night, &[], &mut kept)[0][0].diffuse, [byte(0.5); 3]);
    }

    /// The factory's screen draws the hero whole, seen from their own eye, and each pass of the world
    /// cuts what is nearer than 0.5 m (docs/10, "A pass carries its own near plane, far plane and
    /// depth range"): the glass of their visor is nearer, and is not there. With the camera's own 0.1
    /// it lay over all of the picture, half of it pale, where the recording has the room's dark walls
    /// ("Let's Play - Parkan: Iron Strategy, Part 1", 9_rcJkRzgZQ, 17:20 to 17:23).
    #[test]
    #[ignore = "needs the game install"]
    fn the_factorys_screen_does_not_look_through_the_heros_visor() {
        let flags = "--mission MISSIONS/CAMPAIGN/CAMPAIGN.01/Mission.03 --skip-briefing --god-mode --pod wor_l_n1.dat --ticks 400";
        let picture = crate::offscreen::screenshot("visor", flags);
        // The left wall, under the panel and clear of it.
        let wall = (200..300).flat_map(|y| (15..90).map(move |x| (y * 640 + x) * 4));
        let darkest = wall.map(|at| picture[at..at + 3].iter().copied().max().unwrap()).min().unwrap();
        assert!(darkest < 60, "the wall's darkest pixel is {darkest}, and was 114 under the visor");
    }

    /// The cockpit is drawn over the scene through a pass of its own, from 0.05 (docs/07, "A layer is
    /// a pass, and the cockpit's two are a frustum of their own"): looking down, the hero sees their
    /// cockpit's rim from side to side, and its two ends stand nearer than the 0.5 the world is drawn
    /// from. Drawn as the world is, it let the dark ground through there.
    #[test]
    #[ignore = "needs the game install"]
    fn the_cockpits_rim_is_whole_though_nearer_than_the_world_is_drawn_from() {
        let flags =
            "--mission MISSIONS/CAMPAIGN/CAMPAIGN.01/Mission.03 --skip-briefing --ticks 100 --mouse 0,3";
        let picture = crate::offscreen::screenshot("rim", flags);
        for end in [0..24, 616..640] {
            let rim = (248..262).flat_map(|y| end.clone().map(move |x| (y * 640 + x) * 4));
            // The rim's own colour is red and violet, some 85 to 105 of red, the ground's 35 to 45.
            let red = rim.clone().map(|at| u32::from(picture[at])).sum::<u32>() / rim.count() as u32;
            assert!(red > 65, "the rim over {end:?} has {red} of red");
        }
    }

    /// Nothing of the world past 700 along the view is drawn, and the sky shows there (docs/10,
    /// "Nothing of the world past 700 is drawn"). In The Prologue's briefing a hill stood over the
    /// portal's right, all of the fog's one colour, where the recording has the violet nebula ("Let's
    /// Play - Parkan: Iron Strategy, Part 1", 9_rcJkRzgZQ, 2:35).
    #[test]
    #[ignore = "needs the game install"]
    fn the_prologues_briefing_shows_the_sky_past_700_metres() {
        let flags = "--mission MISSIONS/CAMPAIGN/CAMPAIGN.01/Mission.01 --briefing-at 30";
        let picture = crate::offscreen::screenshot("far", flags);
        let hill = (128..150).flat_map(|y| (400..440).map(move |x| (y * 640 + x) * 4));
        let bluest = |least: u8, at: usize| least.min(picture[at + 2]);
        let least = hill.fold(u8::MAX, bluest);
        assert!(least > 60, "the nebula is violet, the hill was orange: blue is down to {least}");
    }

    /// How many pixels of the own panel's view its figure covers, and where their middle is from
    /// the view's own, in pixels of a 640 × 480 window: what is gone with the views taken away.
    fn own_figure(app: &mut crate::App) -> (usize, [f32; 2]) {
        let [with, _] = crate::offscreen::pictures(app);
        let r = app.running.as_mut().expect("entered");
        r.renderer.set_views(&r.gpu.device, Vec::new());
        let [without, _] = crate::offscreen::pictures(app);
        // (503, 315)-(631, 443) on the layout (docs/35, "The unit in the middle").
        let (mut n, mut sum) = (0, [0.0; 2]);
        for (x, y) in (315..443).flat_map(|y| (503..631).map(move |x| (x, y))) {
            let at = (y * 640 + x) * 4;
            if with[at..at + 4] != without[at..at + 4] {
                n += 1;
                sum = [sum[0] + x as f32 - 567.0, sum[1] + y as f32 - 379.0];
            }
        }
        (n, sum.map(|s| s / n.max(1) as f32))
    }

    /// The panels draw a unit at the second level of detail, and a node without one is not in its
    /// figure (docs/35, "The unit in the middle"). The Light Tower's chamber under the ground, nodes
    /// 4 to 12, has none, and the other nodes that draw each have a shape of their own for it.
    #[test]
    #[ignore = "needs the game install"]
    fn a_panels_figure_is_of_the_second_level_and_leaves_out_a_node_without_one() {
        let game = gamedir::find(None).expect("a Parkan install: set PARKAN_DIR");
        let loaded = load(&game, gamedir::C03_MISSION_03).unwrap();
        let play = Play::load(&game, &loaded.mission).unwrap().expect("a hero");
        let mut store = TextureStore::open(&game).unwrap();
        let mut assembly = Assembly::new(&game).unwrap();
        let mut objects = models::build(&mut assembly, &mut store, &loaded.mission).unwrap();
        let view = own_view(&mut objects, &mut store, &play).unwrap();
        let tower = (0..play.units.len())
            .find(|&t| play.battle.placed[t].meshes.first().is_some_and(|m| m.mesh.nodes.len() == 18))
            .expect("the Light Tower");
        let mut seen = [Vec::new(), Vec::new()];
        for &(instance, _, _, node, _) in
            view.targets.iter().filter(|&&(_, t, p, _, variant)| (t, p, variant) == (tower, 0, 0))
        {
            let figure = view.figures.get(&instance);
            seen[usize::from(figure.is_some())].push(node);
            if let Some(&figure) = figure {
                let of = |i: usize| &objects.models[objects.instances[i].model];
                assert_ne!(figure, instance, "node {node}");
                assert!(of(figure).indices.len() < of(instance).indices.len(), "node {node} is plainer");
                assert!(!objects.instances[figure].in_mirror && objects.instances[figure].hidden);
            }
        }
        assert_eq!(seen, [(4..=12).collect::<Vec<_>>(), vec![0, 1, 2, 3, 13, 14, 15]]);
    }

    /// Aboard a warbot the own panel holds the bot in the middle of its view as it holds the hero on
    /// foot, standing and after a walk (docs/35, "The unit in the middle"). The bot is out of its own
    /// first-person view, and its nodes were left where the scene had last drawn them while the
    /// panel's camera went on with it.
    #[test]
    #[ignore = "needs the game install"]
    fn the_own_panel_holds_a_driven_warbot_in_the_middle_as_it_walks() {
        use crate::offscreen::{frame, play_for, program};
        use parkan_world::selection::BUILDERS;
        const MISSION: &str = "--skip-briefing --mission MISSIONS/CAMPAIGN/CAMPAIGN.00/Mission";
        // On foot; aboard a warrior; and in a builder taken over from a bunker's command view.
        let cases = [
            ("on-foot", format!("{MISSION}.01")),
            ("aboard", format!("{MISSION}.01 --drive UNITS\\bld_unit_-2147483647.dat")),
            ("taken-over", format!("{MISSION}.03 --pod sbunk01.dat --ticks 400")),
        ];
        for (name, flags) in cases {
            let (mut program, own) = program(name, &flags);
            frame(&mut program, 1);
            // The objectives stand over the panels as the mission opens.
            program.app().hud.as_mut().unwrap().cockpit.objectives.close();
            if name == "taken-over" {
                let play = program.app().play.as_mut().unwrap();
                let builder = play.own_units_within(BUILDERS)[0];
                assert!(play.telepresence(builder, 0));
            }
            frame(&mut program, 1);
            let driven = |p: &mut crate::program::Program| {
                let play = p.app().play.as_ref().unwrap();
                (play.driving.is_some(), play.driven().walker.body.position)
            };
            let (driving, from) = driven(&mut program);
            assert_eq!(driving, name != "on-foot");
            let held = |program: &mut crate::program::Program, when: &str| {
                let (pixels, [x, y]) = own_figure(program.app());
                assert!(pixels > 500, "{name}, {when}: the figure covers {pixels} pixels of its view");
                assert!(x.hypot(y) < 20.0, "{name}, {when}: its middle is ({x}, {y}) from the view's");
                println!("{name}, {when}: {pixels} pixels about ({x:.1}, {y:.1})");
            };
            held(&mut program, "standing");
            program.app().scan("SCAN_W", true);
            play_for(&mut program, 4);
            let walked = driven(&mut program).1.distance(from);
            assert!(walked > 10.0, "{name}: walked {walked} m");
            held(&mut program, "walking");
            std::fs::remove_dir_all(&own).ok();
        }
    }

    /// A node's explosion is made on its object's own manager, and its lumps are drawn in that
    /// object's draw: lit by its owner-only lights and by no other object's, and without the sun's
    /// two where it stands in an interior (docs/11, "Type 10 is a lump of geometry").
    #[test]
    fn a_lump_takes_its_exploding_objects_own_lights_and_no_sun_in_an_interior() {
        use parkan_render::frame::{Light, Lighting, PointLight};

        let sun = Lighting {
            lights: [Light { direction: Vec3::NEG_Z, colour: [0.5; 3] }, Light::OFF],
            ..Default::default()
        };
        let lamp = |owner: u32| PointLight {
            position: Vec3::Z,
            range: 5.0,
            colour: [1.0; 3],
            attenuation: [1.0, 0.0, 0.0],
            owner,
        };
        let all = [lamp(0), lamp(HERO_OWNER), lamp(target_owner(3)), lamp(target_owner(4))];
        let owners = |by: LumpOwner| by.points(&all).iter().map(|p| p.owner).collect::<Vec<_>>();
        assert_eq!(owners(LumpOwner::WORLD), vec![0], "the lights that light everything");
        assert_eq!(owners(LumpOwner { owner: target_owner(3), sunless: false }), vec![0, target_owner(3)]);
        assert_eq!(owners(LumpOwner { owner: HERO_OWNER, sunless: true }), vec![0, HERO_OWNER]);
        let inside = LumpOwner { owner: target_owner(3), sunless: true }.lighting(&sun);
        assert_eq!(inside.lights.map(|l| l.colour), [[0.0; 3]; 2]);
        assert_eq!(LumpOwner::WORLD.lighting(&sun).lights[0].colour, [0.5; 3]);
    }
}
