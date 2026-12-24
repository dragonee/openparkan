//! The menus worked by cursor, button and key, with no install: their words are the engine's
//! own fallbacks.

use super::missions::{Campaign, Mission, Wins, key};
use super::*;

const SETTINGS: Settings = Settings { level: 1, sounds: 50, music: 1, play_music: true };

fn mission(path: &str) -> Mission {
    Mission { name: path.rsplit('/').next().unwrap_or("").to_owned(), path: path.to_owned() }
}

fn missions() -> Missions {
    let campaign = |c: usize, count: usize| Campaign {
        name: format!("Campaign {c}"),
        missions: (1..=count)
            .map(|m| mission(&format!("MISSIONS/CAMPAIGN/CAMPAIGN.0{c}/Mission.0{m}")))
            .collect(),
    };
    Missions {
        campaigns: vec![campaign(0, 4), campaign(1, 8)],
        singles: vec![mission("MISSIONS/Single.01"), mission("MISSIONS/Single.02")],
        wins: Wins::of("[COMMON]\nALL_AVAILABLE=1"),
    }
}

/// [`missions`] with these of the campaigns' won: the campaign, and how many of its missions.
fn won(counts: &[(usize, usize)]) -> Missions {
    let mut missions = Missions { wins: Wins::default(), ..missions() };
    for &(c, count) in counts {
        let paths: Vec<String> =
            missions.campaigns[c].missions[..count].iter().map(|m| m.path.clone()).collect();
        paths.iter().for_each(|p| missions.wins.add(p));
    }
    missions
}

pub(super) fn opened(played: Option<&str>) -> Shell {
    opened_with(missions(), played.map(|path| Played { path, onward: false }))
}

fn opened_with(missions: Missions, played: Option<Played>) -> Shell {
    let mut shell = Shell::new(BTreeMap::new(), missions, SETTINGS, Video::default(), played, 0, 0.0);
    assert_eq!(shell.frame(0.0), [Event::Sound(SOUND_START)], "a shell opens to the start sound");
    shell
}

/// The middle of the row or icon that reads `name`.
pub(super) fn find(shell: &Shell, name: &str) -> [f32; 2] {
    let page = shell.page();
    if let Some(row) = page.rows.iter().find(|r| r.text == name) {
        return [(page.x[0] + page.x[1]) / 2.0, row.y + 12.0];
    }
    let bar = page.bar.as_ref().expect("a bar");
    for (right, icons) in [(false, &bar.left), (true, &bar.right)] {
        if let Some(n) = icons.iter().position(|i| i.name == name) {
            return [page.icon_x(right, n) + 17.0, bar.y + 12.0];
        }
    }
    panic!("no {name} on {:?}", shell.screen())
}

pub(super) fn click(shell: &mut Shell, name: &str) {
    let at = find(shell, name);
    shell.cursor(at);
    shell.button(at, true);
    shell.button(at, false);
}

#[test]
fn the_main_menu_leads_to_a_mission_once_the_screen_is_black() {
    let mut shell = opened(None);
    assert_eq!(shell.screen(), Screen::Main);
    click(&mut shell, "Start");
    click(&mut shell, "Campaigns");
    click(&mut shell, "Campaign 0");
    assert_eq!(shell.screen(), Screen::Missions(0));
    assert_eq!(shell.page().title, "Campaign : Campaign 0");
    shell.frame(5000.0);
    click(&mut shell, "Mission.03");
    let events = shell.frame(5000.0);
    assert!(events.ends_with(&[Event::Sound(SOUND_CLICK), Event::Sound(SOUND_START)]), "{events:?}");
    assert!(shell.leaving());
    // Nothing more is taken while it goes black, and the mission starts once, at its end.
    click(&mut shell, "back_button");
    assert_eq!(shell.screen(), Screen::Missions(0));
    assert_eq!(shell.frame(5500.0), []);
    let start = Event::Start("MISSIONS/CAMPAIGN/CAMPAIGN.00/Mission.03".to_owned());
    assert_eq!(shell.frame(6600.0), [start]);
    assert_eq!(shell.frame(6700.0), []);
    assert_eq!(shell.patches(), [([0.0, 0.0, 1.0, 1.0], [1.0; 4])], "and it stays black");
}

#[test]
fn every_screen_goes_back_the_way_it_was_come_to() {
    let ways: [(&[&str], Screen, Screen); 7] = [
        (&["Start"], Screen::Start, Screen::Main),
        (&["Start", "Campaigns"], Screen::Campaigns, Screen::Start),
        (&["Start", "Campaigns", "Campaign 1"], Screen::Missions(1), Screen::Campaigns),
        (&["Start", "Single missions"], Screen::Singles, Screen::Start),
        (&["Options"], Screen::Options, Screen::Main),
        (&["Options", "Video"], Screen::Video, Screen::Options),
        (&["Options", "Audio"], Screen::Audio, Screen::Options),
    ];
    for (way, there, back) in ways {
        let come = || {
            let mut shell = opened(None);
            way.iter().for_each(|name| click(&mut shell, name));
            assert_eq!(shell.screen(), there);
            shell
        };
        let mut shell = come();
        let icon =
            if matches!(there, Screen::Video | Screen::Audio) { "cancel_button" } else { "back_button" };
        click(&mut shell, icon);
        assert_eq!(shell.screen(), back, "{icon} on {there:?}");
        let mut shell = come();
        shell.key(Key::Escape);
        assert_eq!(shell.screen(), back, "Esc on {there:?}");
    }
}

/// *Credits* opens where there is a text to scroll, and Esc, the space bar and a click anywhere
/// leave it, with no sound of their own.
#[test]
fn credits_opens_with_its_text_and_any_way_out_goes_to_the_main_menu() {
    let come = || {
        let mut shell = opened(None);
        shell.set_credits("Parkan<<br>>".into());
        click(&mut shell, "Credits");
        assert_eq!(shell.screen(), Screen::Credits);
        shell.frame(10.0);
        assert_eq!(shell.screen(), Screen::Credits, "and stays");
        shell
    };
    let page = come().page();
    assert_eq!((page.background, page.rows.len(), page.bar.is_none()), ("Crdt", 0, true));
    let outs: [fn(&mut Shell); 3] =
        [|s| s.key(Key::Escape), |s| s.key(Key::Enter), |s| s.button([320.0, 240.0], true)];
    for out in outs {
        let mut shell = come();
        out(&mut shell);
        assert_eq!(shell.screen(), Screen::Main);
        assert_eq!(shell.frame(20.0), []);
    }
    let mut shell = come();
    shell.key(Key::Down);
    assert_eq!(shell.screen(), Screen::Credits, "an arrow does nothing");
}

#[test]
fn what_the_engine_has_not_got_is_greyed_out_and_takes_nothing() {
    let mut shell = opened(None);
    let grey = |shell: &Shell| -> Vec<String> {
        shell.page().rows.iter().filter(|r| !r.enabled).map(|r| r.text.clone()).collect()
    };
    assert_eq!(grey(&shell), ["Autoplay", "Credits"]);
    for name in ["Autoplay", "Credits"] {
        click(&mut shell, name);
        assert_eq!((shell.screen(), shell.focus()), (Screen::Main, None), "{name}");
    }
    assert_eq!(shell.frame(10.0), []);
    shell.go(Screen::Start);
    assert_eq!(grey(&shell), ["Multiplayer"]);
    shell.go(Screen::Options);
    assert_eq!(grey(&shell), ["Customize controls", "Tune up controls"]);
    shell.go(Screen::Audio);
    assert_eq!(grey(&shell), [""; 0]);
}

#[test]
fn a_mission_played_is_come_back_to_on_its_row() {
    let shell = opened(Some("missions\\campaign\\campaign.00\\mission.02\\"));
    assert_eq!((shell.screen(), shell.focus()), (Screen::Missions(0), Some(Focus::Row(1, Part::Middle))));
    let shell = opened(Some("MISSIONS/Single.02"));
    assert_eq!((shell.screen(), shell.focus()), (Screen::Singles, Some(Focus::Row(1, Part::Middle))));
    // One past the rows the list has room for is scrolled to.
    let shell = opened(Some("MISSIONS/CAMPAIGN/CAMPAIGN.01/Mission.08"));
    let Some(Focus::Row(row, _)) = shell.focus() else { panic!("{:?}", shell.focus()) };
    assert_eq!(shell.page().rows[row].text, "Mission.08");
    // One the menus do not list, such as a multiplayer map, leads to the main menu.
    assert_eq!(opened(Some("MISSIONS/Multi.01")).screen(), Screen::Main);
}

/// Asked for from play, 2026-12-13: Enter goes on with the campaign.
#[test]
fn a_mission_won_leads_to_the_next_one_and_the_last_of_a_campaign_to_the_next_campaign() {
    let after = |missions: Missions, path: &str| {
        let shell = opened_with(missions, Some(Played { path, onward: true }));
        (shell.screen(), shell.focus(), shell)
    };
    let row = |n: usize| Some(Focus::Row(n, Part::Middle));
    let (screen, focus, mut shell) = after(won(&[(0, 3)]), "MISSIONS/CAMPAIGN/CAMPAIGN.00/Mission.03");
    assert_eq!((screen, focus), (Screen::Missions(0), row(3)));
    shell.frame(5000.0);
    shell.key(Key::Enter);
    shell.frame(5000.0);
    let start = Event::Start("MISSIONS/CAMPAIGN/CAMPAIGN.00/Mission.04".to_owned());
    assert_eq!(shell.frame(7000.0), [start], "Enter starts it");

    // The last of a campaign leads to the campaigns, on the one it has opened, which Enter opens
    // on its first mission and a second starts.
    let (screen, focus, mut shell) = after(won(&[(0, 4)]), "MISSIONS/CAMPAIGN/CAMPAIGN.00/Mission.04");
    assert_eq!((screen, focus), (Screen::Campaigns, row(1)));
    shell.key(Key::Enter);
    assert_eq!((shell.screen(), shell.focus()), (Screen::Missions(1), row(0)));
    // The last of them all has nothing after it.
    let last = "MISSIONS/CAMPAIGN/CAMPAIGN.01/Mission.08";
    let (screen, focus, _) = after(won(&[(0, 4), (1, 8)]), last);
    assert_eq!((screen, focus), (Screen::Campaigns, row(1)));
    // One played again goes on to the one after it.
    let (screen, focus, _) = after(won(&[(0, 4)]), "MISSIONS/CAMPAIGN/CAMPAIGN.00/Mission.01");
    assert_eq!((screen, focus), (Screen::Missions(0), row(1)));
    // One whose next is still shut, as a win out of its turn leaves it, and a single mission, are
    // come back to on their own rows.
    let mut odd = won(&[]);
    odd.wins.add("MISSIONS/CAMPAIGN/CAMPAIGN.00/Mission.03");
    let (screen, focus, _) = after(odd, "MISSIONS/CAMPAIGN/CAMPAIGN.00/Mission.03");
    assert_eq!((screen, focus), (Screen::Missions(0), row(2)));
    let (screen, focus, _) = after(won(&[]), "MISSIONS/Single.01");
    assert_eq!((screen, focus), (Screen::Singles, row(0)));
    // And one past the rows the list has room for is scrolled to.
    let (_, focus, shell) = after(won(&[(0, 4), (1, 7)]), "MISSIONS/CAMPAIGN/CAMPAIGN.01/Mission.07");
    let Some(Focus::Row(n, _)) = focus else { panic!("{focus:?}") };
    assert_eq!(shell.page().rows[n].text, "Mission.08");
}

/// docs/34, "`MISSIONS/dispatcher.ini`, and how the lists are built": an entry is open once every
/// one before it is won, and the single missions always.
#[test]
fn campaigns_and_missions_open_one_by_one_and_what_is_shut_is_grey() {
    let open = |missions: Missions, screen: Screen| -> Vec<bool> {
        let mut shell = opened_with(missions, None);
        shell.go(screen);
        shell.page().rows.iter().map(|r| r.enabled).collect()
    };
    let (campaigns, first, second) = (Screen::Campaigns, Screen::Missions(0), Screen::Missions(1));
    assert_eq!(open(won(&[]), campaigns), [true, false]);
    assert_eq!(open(won(&[]), first), [true, false, false, false]);
    assert_eq!(open(won(&[(0, 2)]), first), [true, true, true, false]);
    assert_eq!(open(won(&[(0, 3)]), campaigns), [true, false], "one short of the campaign");
    assert_eq!(open(won(&[(0, 4)]), campaigns), [true, true]);
    assert_eq!(open(won(&[(0, 4)]), second), [true, false, false, false, false, false]);
    assert_eq!(open(won(&[]), Screen::Singles), [true, true]);
    assert_eq!(open(missions(), campaigns), [true, true], "all of them with ALL_AVAILABLE");

    // A row that is shut takes neither the cursor nor the keys.
    let mut shell = opened_with(won(&[]), None);
    shell.go(Screen::Campaigns);
    click(&mut shell, "Campaign 1");
    assert_eq!((shell.screen(), shell.focus()), (Screen::Campaigns, None));
    shell.key(Key::Down);
    shell.key(Key::Down);
    assert_eq!(shell.focus(), Some(Focus::Icon(false, 0)), "from the first campaign to the way back");
}

#[test]
fn a_dispatcher_ini_is_read_as_the_game_writes_it() {
    let path = "MISSIONS/CAMPAIGN/CAMPAIGN.00/Mission.01";
    assert_eq!(key(path), "missions_campaign_campaign_00_mission_01_");
    assert_eq!(key("missions\\campaign\\campaign.00\\mission.01\\"), key(path));
    let wins = |text: &str| Wins::of(text);
    let mut added = Wins::default();
    added.add(path);
    assert_eq!(wins("[COMPLETE]\r\nmissions_campaign_campaign_00_mission_01_=1\r\n"), added);
    assert_eq!(wins("[COMPLETE]\nmissions_single_01_=0\n[OTHER]\nmissions_single_02_=1"), Wins::default());
    assert!(wins("[COMMON]\nALL_AVAILABLE=1").all);
    assert!(!wins("[COMMON]\nALL_AVAILABLE=0").all && !wins("").all);
}

#[test]
fn a_list_longer_than_its_frame_scrolls() {
    let mut shell = opened(None);
    shell.go(Screen::Missions(1));
    let names = |s: &Shell| s.page().rows.iter().map(|r| r.text.clone()).collect::<Vec<_>>();
    assert_eq!(names(&shell).len(), LIST_ROWS);
    for _ in 0..5 {
        let at = find(&shell, "scroll_down_button");
        shell.button(at, true);
    }
    assert_eq!(names(&shell).last().map(String::as_str), Some("Mission.08"), "and no further than its end");
    assert_eq!(names(&shell).len(), LIST_ROWS);
    // A short list has neither arrow.
    shell.go(Screen::Missions(0));
    assert!(shell.page().bar.unwrap().right.iter().all(|i| i.act.is_none()));
}

#[test]
fn a_volume_moves_while_its_arrow_is_held_and_is_heard_at_once() {
    let mut shell = opened(None);
    shell.go(Screen::Audio);
    let page = shell.page();
    let up = [page.x[1] - ENDING - ICON / 2.0, page.rows[0].y + 12.0];
    let heard = |events: Vec<Event>| -> Vec<u8> {
        events.iter().filter_map(|e| if let Event::Hear(s) = e { Some(s.sounds) } else { None }).collect()
    };
    shell.cursor(up);
    shell.button(up, true);
    assert_eq!(heard(shell.frame(0.0)), [51]);
    assert_eq!(heard(shell.frame(50.0)), [0; 0]);
    let step = shell.frame(100.0);
    assert_eq!(step.last(), Some(&Event::Sound(SOUND_CLICK)), "a step clicks, at the volume it came to");
    assert_eq!(heard(step), [52]);
    assert_eq!(heard(shell.frame(200.0)), [53]);
    shell.button(up, false);
    assert_eq!(heard(shell.frame(400.0)), [0; 0]);
    assert_eq!(shell.page().rows[0].text, "SFX volume : 53%");
    // Cancel puts back what was heard before, OK keeps it.
    click(&mut shell, "cancel_button");
    assert_eq!(heard(shell.frame(500.0)), [50]);
    assert_eq!(shell.settings(), SETTINGS);
    shell.go(Screen::Audio);
    shell.button(up, true);
    shell.button(up, false);
    click(&mut shell, "Play CD tracks");
    click(&mut shell, "ok_button");
    let kept = Settings { sounds: 51, play_music: false, ..SETTINGS };
    assert!(shell.frame(600.0).contains(&Event::Keep(kept)));
    assert_eq!((shell.settings(), shell.screen()), (kept, Screen::Options));
}

#[test]
fn a_volume_stops_at_nothing_and_greys_its_arrow() {
    let mut shell = opened(None);
    shell.go(Screen::Audio);
    let page = shell.page();
    let down = [page.x[0] + ENDING + ICON / 2.0, page.rows[1].y + 12.0];
    shell.cursor(down);
    shell.button(down, true);
    for t in 1..10 {
        shell.frame(f64::from(t) * 100.0);
    }
    let row = &shell.page().rows[1];
    assert_eq!(row.text, "CD volume : 0%");
    assert!(matches!(row.kind, Kind::Level { left: None, right: Some(_), .. }));
}

#[test]
fn the_level_is_picked_by_its_arrows_and_kept() {
    let mut shell = opened(None);
    shell.go(Screen::Start);
    let page = shell.page();
    let right = [page.x[1] - ENDING - ICON / 2.0, page.rows[3].y + 12.0];
    shell.button(right, true);
    assert_eq!(shell.page().rows[3].text, "Level : HARD");
    let hard = Settings { level: 2, ..SETTINGS };
    let (hilight, click) = (Event::Sound(SOUND_HILIGHT), Event::Sound(SOUND_CLICK));
    assert_eq!(shell.frame(10.0), [hilight, Event::Keep(hard), click]);
    shell.button(right, true);
    assert_eq!(shell.page().rows[3].text, "Level : HARD", "and no harder");
    assert_eq!(shell.frame(20.0), [], "to no sound");
}

#[test]
fn the_keys_walk_the_enabled_controls_and_press_them() {
    let mut shell = opened(None);
    shell.key(Key::Down);
    assert_eq!(shell.focus(), Some(Focus::Row(1, Part::Middle)), "Autoplay is passed over");
    for row in [2, 3] {
        shell.key(Key::Down);
        assert_eq!(shell.focus(), Some(Focus::Row(row, Part::Middle)));
    }
    shell.key(Key::Enter);
    assert_eq!(shell.screen(), Screen::Options);
    shell.key(Key::Up);
    assert_eq!(shell.focus(), Some(Focus::Icon(false, 0)));
    shell.key(Key::Enter);
    assert_eq!(shell.screen(), Screen::Main);
    shell.key(Key::Escape);
    assert_eq!(shell.screen(), Screen::Quit);
    click(&mut shell, "No");
    assert_eq!(shell.screen(), Screen::Main);
}

/// The seven slots in a list with room for six: the empty ones take nothing, the last is scrolled
/// to, and the one pressed is loaded once the screen is black. One that is refused says why, over
/// the way back to the others.
#[test]
fn a_filled_slot_is_loaded_once_the_screen_is_black_and_a_refused_one_says_why() {
    let mut shell = opened(None);
    click(&mut shell, "Load game");
    assert_eq!((shell.screen(), shell.page().rows.len()), (Screen::Load, 0), "no slots told of");
    shell.set_slots(
        (0..7)
            .map(|n| match n {
                1 | 6 => Slot { text: format!("save{n}"), filled: true },
                _ => Slot::default(),
            })
            .collect(),
    );
    let rows = |s: &Shell| s.page().rows.iter().map(|r| (r.text.clone(), r.enabled)).collect::<Vec<_>>();
    assert_eq!(rows(&shell)[..2], [("empty".to_owned(), false), ("save1".to_owned(), true)]);
    assert_eq!(rows(&shell).len(), LIST_ROWS);
    click(&mut shell, "empty");
    assert!(!shell.leaving());
    click(&mut shell, "scroll_down_button");
    assert_eq!(rows(&shell)[5], ("save6".to_owned(), true));
    click(&mut shell, "save6");
    assert!(shell.leaving() && !shell.frame(100.0).contains(&Event::Load(6)));
    assert_eq!(shell.frame(2000.0), [Event::Load(6)]);

    let mut shell = opened(None);
    shell.go(Screen::Load);
    shell.key(Key::Escape);
    assert_eq!(shell.screen(), Screen::Main);
}

#[test]
fn yes_to_quitting_leaves_once_the_screen_is_black() {
    let mut shell = opened(None);
    click(&mut shell, "Quit");
    click(&mut shell, "Yes");
    assert!(!shell.frame(100.0).contains(&Event::Quit));
    assert_eq!(shell.frame(2000.0), [Event::Quit]);
}

/// The page's figures against those the recording's rows stand at, at 2.25 pixels a unit.
#[test]
fn the_rows_stand_where_the_recording_has_them() {
    let mut shell = opened(None);
    let middles = |s: &Shell| {
        let page = s.page();
        let bar = page.bar.map(|b| b.y);
        let ys = std::iter::once(page.title_y).chain(page.rows.iter().map(|r| r.y)).chain(bar);
        ys.map(|y| (y + ROW_HEIGHT / 2.0) * 2.25).collect::<Vec<_>>()
    };
    let seen: [(Screen, &[f32]); 5] = [
        (Screen::Main, &[201.0, 271.0, 334.0, 397.0, 460.0, 523.0, 593.0]),
        (Screen::Start, &[123.0, 192.0, 255.0, 318.0, 388.0, 458.0]),
        (Screen::Missions(0), &[123.0, 192.0, 255.0, 318.0, 381.0, 451.0]),
        (Screen::Options, &[201.0, 271.0, 334.0, 397.0, 460.0, 530.0]),
        (Screen::Audio, &[123.0, 192.0, 255.0, 325.0, 395.0]),
    ];
    for (screen, seen) in seen {
        shell.go(screen);
        let rows = middles(&shell);
        assert_eq!(rows.len(), seen.len(), "{screen:?}");
        for (row, seen) in rows.iter().zip(seen) {
            assert!((row - seen).abs() < 1.5, "{screen:?}: {rows:?} against {seen:?}");
        }
    }
    // The video options have a row of the engine's own where the recording's has its icons, so
    // only the title and the game's eight are held to it.
    shell.go(Screen::Video);
    let seen = [123.0, 192.0, 255.0, 318.0, 381.0, 444.0, 507.0, 570.0, 633.0];
    for (row, seen) in middles(&shell).iter().zip(seen) {
        assert!((row - seen).abs() < 1.5, "{row} against {seen}");
    }
}
