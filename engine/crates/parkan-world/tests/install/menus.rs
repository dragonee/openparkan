//! The menus (docs/43) over the install's own lists, words, art and sounds.

use std::collections::BTreeMap;

use parkan_formats::gamedir;
use parkan_world::hud::Vertex;
use parkan_world::resources::{Sounds, game_strings};
use parkan_world::shell::draw::{Art, Fit, NOTE_BELOW, notice, shell};
use parkan_world::shell::loading::Step;
use parkan_world::shell::missions::{DISPATCHER, Missions, Place, Wins};
use parkan_world::shell::{
    Page, RESOURCES, ROW_HEIGHT, SOUND_CHECK, SOUND_CLICK, SOUND_HILIGHT, SOUND_START, Screen, Settings,
    Shell, Video,
};
use parkan_world::text::GameFont;

const SETTINGS: Settings = Settings { level: 1, sounds: 40, music: 60, play_music: true };

fn opened(strings: BTreeMap<u32, String>, missions: Missions) -> Shell {
    let mut shell = Shell::new(strings, missions, SETTINGS, Video::default(), None, 0, 0.0);
    // Long enough for the wipe to be over.
    shell.frame(60_000.0);
    shell
}

fn screens(missions: &Missions) -> Vec<Screen> {
    use Screen::*;
    let mut all = vec![Main, Start, Campaigns, Singles, Load, Options, Video, Audio, Controls, Quit];
    all.extend((0..missions.campaigns.len()).map(Missions));
    all
}

#[test]
#[ignore = "needs the game install"]
fn the_menus_list_every_campaign_and_its_missions_by_the_names_the_recording_shows() {
    let game = gamedir::find(None).expect("a Parkan install: set PARKAN_DIR");
    let missions = Missions::open(&game, Wins::default());
    let campaigns: Vec<(&str, usize)> =
        missions.campaigns.iter().map(|c| (c.name.as_str(), c.missions.len())).collect();
    assert_eq!(
        campaigns,
        [
            ("TARA. THE HOME BASE", 4),
            ("TRICKY TELLUS", 4),
            ("THE ALARI GORGE", 4),
            ("THE FLAME OF LOGY", 4),
            ("THE LABYRINTHS OF TIMANGO", 2),
            ("THE BLACK TOWER OF LAKS", 2),
        ]
    );
    let names = |c: usize| missions.campaigns[c].missions.iter().map(|m| m.name.as_str()).collect::<Vec<_>>();
    assert_eq!(names(0), ["Line of Fire", "The Constructor", "The Field Base", "Teleport"]);
    assert_eq!(names(1), ["The Prologue", "The Arrival", "Outflanking Maneuver", "Unstable Equilibrium"]);
    assert_eq!(missions.singles.len(), 2);
    for (c, campaign) in missions.campaigns.iter().enumerate() {
        for (m, mission) in campaign.missions.iter().enumerate() {
            let dir = gamedir::resolve(&game, &mission.path).expect("the mission's directory");
            assert!(gamedir::resolve(&dir, "data.tma").is_some(), "{} has a mission", mission.path);
            assert_eq!(missions.place(&mission.path), Some(Place::Campaign(c, m)));
        }
    }
}

/// The install's own `dispatcher.ini` (docs/34, "`MISSIONS/dispatcher.ini`, and how the lists are
/// built") names its missions as the engine does: its 21 keys, one for each of the 20 campaign
/// missions and one for a single mission, open every campaign, and an empty file the first alone.
#[test]
#[ignore = "needs the game install"]
fn the_installs_dispatcher_opens_every_campaign_by_the_engines_keys() {
    let game = gamedir::find(None).expect("a Parkan install: set PARKAN_DIR");
    let text = std::fs::read(gamedir::resolve(&game, DISPATCHER).unwrap()).unwrap();
    let wins = Wins::of(&String::from_utf8_lossy(&text));
    assert!(!wins.all, "no ALL_AVAILABLE in it");
    let open = |wins: Wins| -> Vec<Vec<bool>> {
        let missions = Missions::open(&game, wins);
        let mission_open = |c: usize, m: usize| missions.campaign_open(c) && missions.mission_open(c, m);
        (0..missions.campaigns.len())
            .map(|c| (0..missions.campaigns[c].missions.len()).map(|m| mission_open(c, m)).collect())
            .collect()
    };
    assert!(open(wins.clone()).iter().flatten().all(|&o| o));
    assert_eq!(open(Wins::default()).iter().flatten().filter(|&&o| o).count(), 1);
    // Each key is needed: an ini of the missions' own keys is the file's, but for its single.
    let mut own = Wins::default();
    let missions = Missions::open(&game, Wins::default());
    missions.campaigns.iter().flat_map(|c| &c.missions).for_each(|m| own.add(&m.path));
    own.add("MISSIONS/Single.02");
    assert_eq!(own, wins);
}

/// `only_briefing` is true on two missions (docs/34, "After the outcome"), and the menus come
/// back as their briefings end.
#[test]
#[ignore = "needs the game install"]
fn two_missions_are_their_briefings_alone() {
    let game = gamedir::find(None).expect("a Parkan install: set PARKAN_DIR");
    let missions = Missions::open(&game, Wins::default());
    let alone: Vec<&str> = missions
        .campaigns
        .iter()
        .flat_map(|c| &c.missions)
        .chain(&missions.singles)
        .filter(|m| gamedir::resolve(&game, &m.path).is_some_and(|dir| parkan_world::briefing::alone(&dir)))
        .map(|m| m.path.as_str())
        .collect();
    assert_eq!(
        alone,
        ["MISSIONS/CAMPAIGN/CAMPAIGN.01/Mission.01", "MISSIONS/CAMPAIGN/CAMPAIGN.05/Mission.02"]
    );
}

/// The engine's own words for what `iron3d.dll` has none for, and nothing else: every id the
/// menus and the loading screen ask for is the string they take it for.
#[test]
#[ignore = "needs the game install"]
fn the_menus_words_are_the_dlls_strings_of_the_ids_they_ask_for() {
    let game = gamedir::find(None).expect("a Parkan install: set PARKAN_DIR");
    let strings = game_strings(&game).unwrap();
    let missions = Missions::open(&game, Wins::default());
    let page = |strings: &BTreeMap<u32, String>, screen| -> Page {
        let mut shell = opened(strings.clone(), missions.clone());
        shell.go(screen);
        shell.page()
    };
    for screen in screens(&missions) {
        assert_eq!(page(&strings, screen), page(&BTreeMap::new(), screen), "{screen:?}");
    }
    for step in Step::ALL {
        assert_eq!(step.line(&strings), step.line(&BTreeMap::new()));
    }
}

#[test]
#[ignore = "needs the game install"]
fn the_menus_sounds_are_in_the_install() {
    let game = gamedir::find(None).expect("a Parkan install: set PARKAN_DIR");
    let sounds = Sounds::of(&game, RESOURCES).unwrap();
    let members = [SOUND_START, SOUND_CLICK, SOUND_HILIGHT, SOUND_CHECK].map(|name| {
        let sound = sounds.get(name).unwrap_or_else(|| panic!("{name} is bound"));
        assert!(sound.exists(), "{name}: {sound:?}");
        sound.member
    });
    assert_eq!(members, ["i_go.wav", "i_click1.wav", "i_hilit.wav", "i_checkbox1.wav"]);
}

/// Every part a screen is built from is in `ui/shell_ctrls.cfg`, and everything drawn is on the
/// page: nothing is missing from a row, which would leave it short of quads.
#[test]
#[ignore = "needs the game install"]
fn every_screen_draws_all_its_parts_on_the_page() {
    let game = gamedir::find(None).expect("a Parkan install: set PARKAN_DIR");
    let (art, _) = Art::open(&game).unwrap();
    let font = GameFont::ui(&game, "MENU_FONT").unwrap();
    let missions = Missions::open(&game, Wins::default());
    let mut menus = opened(game_strings(&game).unwrap(), missions.clone());
    let fit = Fit::new(640.0, 480.0, false);
    for screen in screens(&missions) {
        menus.go(screen);
        let page = menus.page();
        let drawn = shell(&menus, &art, &font, fit, None);
        let vertices: Vec<&Vertex> = drawn.batches.iter().flat_map(|b| &b.vertices).collect();
        let textured = vertices.iter().filter(|v| v.page.is_some()).count() / 6;
        use parkan_world::shell::Kind;
        let rows: usize = page
            .rows
            .iter()
            .map(|r| match r.kind {
                // Two ends and a tile; with two stubs, and two arrows or a light and a blank.
                Kind::Button => 3,
                Kind::Pick { .. } | Kind::Level { .. } | Kind::Check { .. } => 7,
                // Two ends, and a tile and a stub for the command and for its key.
                Kind::Key { .. } => 6,
                // In the title: a stub and the icons.
                Kind::Tabs(ref tabs) => 1 + tabs.len(),
            })
            .sum();
        let bar = page.bar.as_ref().map_or(0, |b| 3 + b.left.len() + b.right.len());
        assert_eq!(textured, 6 + 3 + rows + bar, "{screen:?}");
        for v in vertices {
            let [x, y] = v.position;
            assert!((-1.0..=641.0).contains(&x) && (-1.0..=481.0).contains(&y), "{screen:?}: {x}, {y}");
        }
        // The controls' rows have two each, their icons none, and a note is under them.
        let words = 1 + page.rows.len();
        let words = if screen == Screen::Controls { 2 * words - 2 } else { words };
        assert_eq!(drawn.menu.len(), words, "{screen:?}: its title and its rows' words");
    }
}

/// Every command's words and keys fit their parts of the row on the smallest screen, whose font is
/// the widest beside it, and so does the line that asks for a key.
#[test]
#[ignore = "needs the game install"]
fn the_commands_and_their_keys_fit_the_page() {
    use parkan_world::keys::{Keys, words::Words};
    use parkan_world::shell::{Key, Kind};
    let game = gamedir::find(None).expect("a Parkan install: set PARKAN_DIR");
    let font = GameFont::ui(&game, "MENU_FONT").unwrap();
    let mut menus = opened(game_strings(&game).unwrap(), Missions::open(&game, Wins::default()));
    menus.set_controls(Keys::open(&game), Words::open(&game));
    menus.go(Screen::Controls);
    let mut seen = 0;
    for _ in 0..4 {
        menus.key(Key::Right);
        loop {
            for row in menus.page().rows {
                let Kind::Key { key, lost, .. } = row.kind else { continue };
                assert!(!lost, "{} has no key", row.text);
                // From the lamp to the stub, and from the other stub to the green of the other
                // lamp, whose part is dark for its first ten.
                assert!(font.advance(&row.text) < 356.0 - 58.0 - 17.0 - 2.0, "{}", row.text);
                assert!(font.advance(&key) < 548.0 - 356.0 - 48.0 - 17.0 - 2.0, "{key}");
                seen += 1;
            }
            let before = menus.page();
            menus.wheel(6);
            if menus.page() == before {
                break;
            }
        }
        menus.key(Key::Enter);
        assert!(font.advance(&menus.note().unwrap()) < 548.0, "{:?}", menus.note());
        menus.key(Key::Escape);
    }
    assert!(seen > 60, "{seen}");
}

/// The engine's notice, however long, is under the rows of every screen and above its foot, so
/// that it hides nothing a player would press.
#[test]
#[ignore = "needs the game install"]
fn a_notice_covers_no_row_of_any_screen() {
    let game = gamedir::find(None).expect("a Parkan install: set PARKAN_DIR");
    let missions = Missions::open(&game, Wins::default());
    let mut menus = opened(game_strings(&game).unwrap(), missions.clone());
    let long = "A file of the game is missing or damaged. ".repeat(40);
    for (width, height) in [(640.0, 480.0), (800.0, 600.0), (1280.0, 720.0), (3440.0, 1440.0)] {
        let fit = Fit::new(width, height, false);
        let font = GameFont::ui_at(&game, "GAME_FONT", fit.font().0).unwrap();
        for screen in screens(&missions) {
            menus.go(screen);
            let page = menus.page();
            let note = page.bar.iter().map(|b| b.y + NOTE_BELOW);
            let last = page.rows.iter().map(|r| r.y).chain(note).fold(page.title_y, f32::max) + ROW_HEIGHT;
            for text in ["There is no sound.", long.as_str()] {
                let said = notice(text, &page, &font, fit);
                let lines = said.game[0].text.lines().count();
                // The video options, the longest page, have room for three.
                assert!(lines >= 1 && (lines >= 3) == (text == long), "{screen:?}: {lines} lines");
                for v in said.batches.iter().flat_map(|b| &b.vertices) {
                    let [_, y] = fit.layout(v.position);
                    assert!((last..450.0).contains(&y), "{screen:?} at {width}: {y}, its rows to {last}");
                }
            }
        }
    }
}

/// A row's words stand down from its top half the row's height less the font's height, truncated,
/// times the vertical scale and rounded, in the page's units (`iron3d.dll:0x10015eb9`, docs/12,
/// "Where a caller puts the next line"): 6 on `mf_640`, (25 − 12) ÷ 2, where the cell's middle is
/// also 6; but 5 at 1024 × 768, `mf_1024`'s 19 leaving 3 that the scale makes 4.8, which is 8
/// pixels where the cell's middle is 10.
#[test]
#[ignore = "needs the game install"]
fn a_rows_words_stand_down_half_its_height_less_the_fonts() {
    let game = gamedir::find(None).expect("a Parkan install: set PARKAN_DIR");
    let (art, _) = Art::open(&game).unwrap();
    let missions = Missions::open(&game, Wins::default());
    let mut menus = opened(game_strings(&game).unwrap(), missions);
    menus.go(Screen::Main);
    for ((width, height), down, pixels) in [((640.0, 480.0), 6.0, 6.0), ((1024.0, 768.0), 5.0, 8.0)] {
        let fit = Fit::new(width, height, false);
        let font = GameFont::ui_at(&game, "MENU_FONT", fit.font().0).unwrap();
        assert_eq!(fit.font().1, 1.0, "drawn as it is");
        let page = menus.page();
        let drawn = shell(&menus, &art, &font, fit, None);
        for row in &page.rows {
            let run = drawn.menu.iter().find(|r| r.text == row.text).unwrap();
            let y = (1.0 - run.anchor[1]) / 2.0 * height;
            let top = fit.pixel([0.0, row.y])[1];
            let at = fit.pixel([0.0, row.y + down])[1].round();
            assert!((y - at).abs() < 1e-3, "{} at {width}: {y} for {at}", row.text);
            assert!((y - top - pixels).abs() <= 0.5, "{}: {} below its top", row.text, y - top);
        }
    }
}

/// *Credits* scrolls the install's own `DATA/credits.txt` between two strips of its background, at
/// the recording's pace, and goes back by itself (docs/43, "What *Credits* scrolls").
#[test]
#[ignore = "needs the game install"]
fn credits_scrolls_the_installs_text_and_goes_back_by_itself() {
    use parkan_world::shell::credits;
    let game = gamedir::find(None).expect("a Parkan install: set PARKAN_DIR");
    let text = std::fs::read(gamedir::resolve(&game, credits::TEXT).expect("the text")).unwrap();
    let text = parkan_world::text::windows_1251(&text);
    let (art, _) = Art::open(&game).unwrap();
    let font = GameFont::ui(&game, "MENU_FONT").unwrap();
    let fit = Fit::new(640.0, 480.0, false);

    let rows = credits::rows(&text, 0.98 * 640.0, |t| font.advance(t));
    let first = rows.iter().position(|r| !r.text.trim().is_empty()).unwrap();
    assert_eq!(first, 28, "a page of empty rows comes before the title: {:?}", rows[first]);

    let mut menus = opened(game_strings(&game).unwrap(), Missions::open(&game, Wins::default()));
    menus.set_credits(text);
    menus.go(Screen::Credits);
    menus.lay_credits(&font, fit);
    let drawn = shell(&menus, &art, &font, fit, None);
    let quads: usize =
        drawn.batches.iter().map(|b| b.vertices.iter().filter(|v| v.page.is_some()).count() / 6).sum();
    assert_eq!(quads, 6 + 4, "the background, and the two strips' halves over the text");

    let mut seconds = 0.0;
    while menus.screen() == Screen::Credits {
        seconds += 1.0 / 60.0;
        assert!(seconds < 600.0, "it never goes back");
        menus.frame(60_000.0 + seconds * 1000.0);
    }
    assert_eq!(menus.screen(), Screen::Main);
    assert!(seconds > 60.0, "{seconds}");
    println!("the credits run {seconds:.1} s over {} rows", rows.len());
}
