//! The research page, against the install and the recording of
//! Mission 04 (docs/41, "The research page, 4").

use glam::{Mat4, Vec3};
use parkan_formats::gamedir;
use parkan_world::cockpit::{Cockpit, Drawn, designer, research};
use parkan_world::hud::{Pages, Space};
use parkan_world::play::{Mode, Play};
use parkan_world::text::GameFont;

use super::common::{mission_04_play, object_target};

const SPACE: Space = Space { width: 640.0, height: 480.0, stretch: false };

/// A cockpit for `play`, and a frame of it with the cursor at a layout point of 640 × 480.
struct Screen {
    cockpit: Cockpit,
    fonts: [GameFont; 2],
}

impl Screen {
    fn open(play: &Play) -> Screen {
        let game = gamedir::find(None).expect("a Parkan install: set PARKAN_DIR");
        let pages = Pages::open(&game).unwrap();
        let cockpit = Cockpit::open(&game, &pages, play).unwrap();
        let fonts = ["GAME_FONT", "MENU_FONT"].map(|n| GameFont::ui(&game, n).unwrap());
        Screen { cockpit, fonts }
    }

    fn frame(&mut self, play: &mut Play, cursor: Option<[f32; 2]>) -> Drawn {
        self.cockpit.commander.cursor = cursor;
        let now = play.hero.time_ms;
        self.cockpit.update(play, now);
        self.cockpit.draw(play, SPACE, &self.fonts[0], &self.fonts[1], Mat4::IDENTITY)
    }
}

/// Mission 04 with the research centre the player's and its pod's screen up.
fn on_the_research_screen() -> (Play, usize) {
    let (mut play, m) = mission_04_play();
    let centre = object_target(&play, &m, "einst01.dat");
    play.units[centre].clan = Some(play.player_clan);
    play.modes.push(Mode::Factory(centre));
    (play, centre)
}

/// The box's contents stand 5 inside its frame (`iron3d.dll:0x10088d98`), and the preview's
/// camera stands off the part's node sphere. At 304.3 s of the recording, 1.74 s after the
/// screen came up, the Large Battle Turret is seen from behind over x 256.0-332.7, its top at y
/// 69.3, of a video's frame divided by 1.5. About the sphere round its drawn vertices it stood a
/// quarter larger. (Its foot is dark on the dark pod's floor in the frame.)
#[test]
#[ignore = "needs the game install"]
fn the_research_boxs_turret_stands_where_and_as_large_as_the_recordings() {
    let (mut play, _) = on_the_research_screen();
    let mut screen = Screen::open(&play);
    let first = screen.frame(&mut play, None);
    assert_eq!(first.previews.len(), 1);
    assert_eq!(first.previews[0].viewport, [231.0, 23.0, 127.0, 127.0]);
    // The turn starts from 0 as the view is made, whatever the hour.
    let (centre, radius) = designer::part_sphere(&mut play.assembly, "e_tur_bb_01").unwrap();
    assert!((radius - 6.093).abs() < 1e-2, "its node sphere: {radius}");
    let (_, side_on) = designer::preview_camera(centre, radius, 0.0, first.previews[0].viewport);
    assert!(first.previews[0].model.abs_diff_eq(side_on, 1e-5));

    play.hero.time_ms += 1740.0;
    let drawn = screen.frame(&mut play, None);
    let p = &drawn.previews[0];
    let reference = play.assembly.library.record_mesh(play.assembly.library.get("e_tur_bb_01"), 0).unwrap();
    let mesh = play.assembly.mesh(&reference).unwrap();
    let posed = mesh.mesh.posed_positions();
    let (mut lo, mut hi) = ([f32::MAX; 2], [f32::MIN; 2]);
    for node in mesh.mesh.nodes.iter().filter(|n| !n.is_collision()) {
        let Some(slot) = node.slot_for_lod(0, 0).and_then(|s| mesh.mesh.slots.get(usize::from(s))) else {
            continue;
        };
        let first = usize::from(slot.first_triangle);
        for &v in mesh.mesh.triangles[first..first + usize::from(slot.triangle_count)].iter().flatten() {
            let at = posed[usize::from(v)].map(|c| c as f32);
            let ndc = p.view_proj.project_point3(p.model.transform_point3(Vec3::from_array(at)));
            let [x0, y0, w, h] = p.viewport;
            for (k, v) in [x0 + (ndc.x + 1.0) / 2.0 * w, y0 + (1.0 - ndc.y) / 2.0 * h].into_iter().enumerate()
            {
                lo[k] = lo[k].min(v);
                hi[k] = hi[k].max(v);
            }
        }
    }
    for (got, seen) in [(lo[0], 256.0), (lo[1], 69.3), (hi[0], 332.7)] {
        assert!((got - seen).abs() < 2.0, "{lo:?}-{hi:?} against 256.0-332.7 from 69.3");
    }
    // The words inside: the name, white as the header's title left the font, and the descendants.
    let words =
        |text: &str| drawn.text.iter().find(|t| t.text == text).unwrap_or_else(|| panic!("no {text}"));
    let title = words("Research Center");
    let name = words("Large Battle Turret");
    assert_eq!(name.colour, title.colour, "the header's title's colour");
    let top_left = |x: f32, y: f32| SPACE.ndc([x, y], parkan_world::hud::Pin::TOP_LEFT);
    assert_eq!(name.anchor, top_left(76.0, 35.0));
    assert_eq!(words("DESCENDANTS").anchor, top_left(76.0, 53.0));
    assert_eq!(words("Large Battle Turret (5L1)").anchor, top_left(91.0, 65.0));
}

/// The page's tooltips: 6243 on the batch button's icon, 6251 on a row's button, 6252 once its
/// technology is queued, and 6169 on the header's exit. At 304.5 s of the recording the cursor,
/// its tip at about (206, 149), shows 6243.
#[test]
#[ignore = "needs the game install"]
fn the_research_pages_buttons_hand_the_tooltips_their_words() {
    let (mut play, _) = on_the_research_screen();
    let mut screen = Screen::open(&play);
    let mut tip = |play: &mut Play, at: [f32; 2]| {
        screen.frame(play, Some(at));
        screen.cockpit.tip.handed()
    };
    assert_eq!(tip(&mut play, [204.5, 149.0]), Some(6243));
    assert_eq!(screen_text(6243), "Mark all items to research");
    assert_eq!(tip(&mut play, [176.0, 140.0]), None, "the frame's rim is not the icon");
    let row = [70.0, research::ROWS_TOP + 8.0];
    assert_eq!(tip(&mut play, row), Some(6251));
    let item = play.research_rows()[0];
    assert!(play.order_research(item));
    assert_eq!(tip(&mut play, row), Some(6252));
    assert_eq!(tip(&mut play, [200.0, row[1]]), None, "only its button");
    assert_eq!(tip(&mut play, [350.0, 8.0]), Some(6169));
}

fn screen_text(id: u32) -> String {
    let game = gamedir::find(None).unwrap();
    parkan_world::resources::game_strings(&game).unwrap()[&id].clone()
}
