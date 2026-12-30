//! The *Video options*: the game's eight rows, of which the engine has four to set, and one of
//! its own for fullscreen (docs/43, "The video options").

use super::{Act, Bar, Event, GAP, Kind, Page, Row, Screen, Shell, confirm};

/// What the page sets. `Iron_3D.ini` keeps it, under the game's own keys.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Picture {
    /// `WINDOW_MODE` is 0.
    pub fullscreen: bool,
    /// The window's size when it is not fullscreen, in the system's units: `DISPLAY_WIDTH` and
    /// `DISPLAY_HEIGHT`.
    pub window: (u32, u32),
    /// `REFLECTIONS`.
    pub reflections: bool,
    /// `EMBM`: the reflection goes through the bump map, from a small texture of its own. Off,
    /// the mirrored world is drawn into the frame at the screen's size, under the liquid's own
    /// texture (docs/03-terrain/, "Water reflects").
    pub embm: bool,
    /// `SUBTITLES`.
    pub subtitles: bool,
}

impl Default for Picture {
    fn default() -> Picture {
        Picture {
            fullscreen: false,
            window: (640, 480),
            // An ini without the key sends 0, for either (`iron3d.dll:0x10005513`, `0x1006140a`).
            reflections: false,
            embm: false,
            subtitles: true,
        }
    }
}

/// What the page shows.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Video {
    pub adapter: String,
    /// The size the picture is drawn at, in pixels.
    pub size: (u32, u32),
    /// The sizes the window's monitor has room for, each of more area than the last.
    pub sizes: Vec<(u32, u32)>,
    /// What is in force, kept or not.
    pub picture: Picture,
}

/// What a press on one of its controls does.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Set {
    /// The window takes the next of the sizes, up or down.
    Size(bool),
    Fullscreen,
    Reflections,
    Embm,
    Subtitles,
    /// OK, and Cancel.
    Keep,
    Drop,
}

/// The next of `sizes` after a window of `from`, which need not be one of them.
fn next(sizes: &[(u32, u32)], from: (u32, u32), up: bool) -> Option<(u32, u32)> {
    let area = |&(w, h): &(u32, u32)| u64::from(w) * u64::from(h);
    let from = area(&from);
    if up {
        sizes.iter().find(|s| area(s) > from).copied()
    } else {
        sizes.iter().rev().find(|s| area(s) < from).copied()
    }
}

/// The page. The game's eight rows stand where its own do, the four the engine has nothing
/// behind greyed out.
///
/// DEPARTURE: docs/43-shell.md#the-video-options -- the game has no row for a window, which its
/// ini alone asks for (`iron3d.dll:0x100a0939`). Here there is one under its eight, where its
/// icons stand, and they go a row down.
pub(super) fn page(shell: &Shell) -> Page {
    let Video { adapter, size: (w, h), sizes, .. } = &shell.video;
    let seen = shell.seen;
    let act = |set: Set| Some(Act::Video(set));
    let greyed = |kind: Kind, text: String| (kind, text, None);
    let pick = || Kind::Pick { left: None, right: None };
    let (mut rows, last) = shell.rows(
        42.0,
        vec![
            greyed(pick(), adapter.clone()),
            greyed(pick(), format!("{w}x{h}x32")),
            greyed(pick(), shell.word(6105, "Render quality : High")),
            (
                Kind::Check { on: seen.reflections },
                shell.word(6107, "Water reflections"),
                act(Set::Reflections),
            ),
            (
                Kind::Check { on: seen.embm },
                shell.word(6108, "Environment bump mapping (EMBM)"),
                // It says how a reflection is drawn, and without one it says nothing.
                act(Set::Embm).filter(|_| seen.reflections),
            ),
            greyed(Kind::Check { on: false }, shell.word(6109, "Emboss bump mapping")),
            greyed(Kind::Check { on: false }, shell.word(6111, "Hardware cursor")),
            (
                Kind::Check { on: seen.subtitles },
                shell.word(6160, "Briefing text subtitles"),
                act(Set::Subtitles),
            ),
        ],
    );
    // Fullscreen is the monitor's own size.
    if !seen.fullscreen {
        let arrow = |up: bool| next(sizes, seen.window, up).and(act(Set::Size(up)));
        rows[1].kind = Kind::Pick { left: arrow(false), right: arrow(true) };
        rows[1].enabled = true;
    }
    rows.push(Row {
        kind: Kind::Check { on: seen.fullscreen },
        y: last,
        text: "Fullscreen (Alt+Enter)".to_owned(),
        act: act(Set::Fullscreen),
        enabled: true,
    });
    let left = confirm(Act::Video(Set::Keep), Act::Video(Set::Drop));
    let bar = Bar { y: last + GAP, left, right: Vec::new() };
    let title = shell.word(6106, "Video options");
    Page { background: "Opts", x: [42.0, 590.0], title, title_y: 42.0, rows, bar: Some(bar) }
}

impl Shell {
    /// A control of the page was pressed. Each change is seen at once, as the *Audio options*'
    /// are heard; OK keeps them, and Cancel puts back what there was.
    pub(super) fn set_video(&mut self, set: Set) {
        let picture = &mut self.seen;
        match set {
            Set::Size(up) => {
                let Some(size) = next(&self.video.sizes, picture.window, up) else { return };
                picture.window = size;
            }
            Set::Fullscreen => picture.fullscreen = !picture.fullscreen,
            Set::Reflections => picture.reflections = !picture.reflections,
            Set::Embm => picture.embm = !picture.embm,
            Set::Subtitles => picture.subtitles = !picture.subtitles,
            Set::Keep => {
                self.video.picture = self.seen;
                self.events.push(Event::KeepPicture(self.seen));
                return self.go(Screen::Options);
            }
            Set::Drop => {
                if self.seen != self.video.picture {
                    self.events.push(Event::See(self.video.picture));
                }
                return self.go(Screen::Options);
            }
        }
        self.events.push(Event::See(self.seen));
    }

    /// The player has the window fullscreen, or not, by a key: that is kept already, and stays
    /// whatever this page comes to.
    pub fn fullscreen(&mut self, on: bool) {
        self.video.picture.fullscreen = on;
        self.seen.fullscreen = on;
    }

    /// The window has come to be of `size`. While the page is up Cancel goes back to the one it
    /// opened at.
    pub fn window(&mut self, size: (u32, u32)) {
        self.seen.window = size;
        if self.screen != Screen::Video {
            self.video.picture.window = size;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::super::tests::{click, find, opened};
    use super::super::{Focus, ICON, Key, Part, ROW_HEIGHT, SOUND_CHECK, SOUND_CLICK};
    use super::*;

    const SIZES: [(u32, u32); 4] = [(640, 480), (800, 600), (1024, 768), (1280, 720)];
    const PICTURE: Picture =
        Picture { fullscreen: false, window: (800, 600), reflections: true, embm: true, subtitles: true };
    const FULLSCREEN: &str = "Fullscreen (Alt+Enter)";

    fn on_the_page() -> Shell {
        let mut shell = opened(None);
        shell.video = Video {
            adapter: "A card".to_owned(),
            size: (1600, 1200),
            sizes: SIZES.to_vec(),
            picture: PICTURE,
        };
        shell.go(Screen::Video);
        shell
    }

    /// The pictures asked to be seen, or kept, since the last frame.
    fn asked(shell: &mut Shell) -> (Vec<Picture>, Vec<Picture>) {
        let (mut seen, mut kept) = (Vec::new(), Vec::new());
        for event in shell.frame(0.0) {
            match event {
                Event::See(picture) => seen.push(picture),
                Event::KeepPicture(picture) => kept.push(picture),
                _ => {}
            }
        }
        (seen, kept)
    }

    /// The size's arrow, left or right.
    fn arrow(shell: &Shell, right: bool) -> [f32; 2] {
        let [x0, x1] = shell.page().x;
        let from = super::super::ENDING + ICON / 2.0;
        [if right { x1 - from } else { x0 + from }, shell.page().rows[1].y + ROW_HEIGHT / 2.0]
    }

    #[test]
    fn what_the_engine_has_something_behind_is_set_and_the_rest_is_grey() {
        let mut shell = on_the_page();
        let grey = |shell: &Shell| -> Vec<usize> {
            let page = shell.page();
            (0..page.rows.len()).filter(|&n| !page.rows[n].enabled).collect()
        };
        assert_eq!(grey(&shell), [0, 2, 5, 6], "adapter, quality, the embossing and the cursor");
        assert_eq!(shell.page().rows[1].text, "1600x1200x32", "the pixels that are drawn");
        click(&mut shell, FULLSCREEN);
        assert_eq!(grey(&shell), [0, 1, 2, 5, 6], "and fullscreen the size, which is the monitor's");
    }

    /// The bump map is a way to reflect: it is set by its own row, and has none to set while
    /// nothing reflects, keeping what it was.
    #[test]
    fn the_bump_map_is_set_while_the_water_reflects() {
        const EMBM: &str = "Environment bump mapping (EMBM)";
        let mut shell = on_the_page();
        asked(&mut shell);
        click(&mut shell, EMBM);
        let plain = Picture { embm: false, ..PICTURE };
        assert_eq!(asked(&mut shell).0, [plain]);
        assert_eq!(shell.page().rows[4].kind, Kind::Check { on: false });
        click(&mut shell, "Water reflections");
        assert!(!shell.page().rows[4].enabled);
        click(&mut shell, "Water reflections");
        assert_eq!(asked(&mut shell).0.last(), Some(&plain));
        assert!(shell.page().rows[4].enabled);
        click(&mut shell, "ok_button");
        assert_eq!(asked(&mut shell).1, [plain]);
    }

    #[test]
    fn a_change_is_seen_at_once_and_ok_keeps_it() {
        let mut shell = on_the_page();
        asked(&mut shell);
        click(&mut shell, "Water reflections");
        click(&mut shell, "Briefing text subtitles");
        let events = shell.frame(0.0);
        assert!(events.contains(&Event::Sound(SOUND_CHECK)) && !events.contains(&Event::Sound(SOUND_CLICK)));
        click(&mut shell, FULLSCREEN);
        let set = Picture { fullscreen: true, reflections: false, subtitles: false, ..PICTURE };
        assert_eq!(asked(&mut shell), (vec![set], vec![]));
        click(&mut shell, "ok_button");
        assert_eq!(asked(&mut shell), (vec![], vec![set]));
        assert_eq!((shell.screen(), shell.video.picture), (Screen::Options, set));
    }

    #[test]
    fn cancel_and_esc_put_back_what_there_was() {
        for way in ["cancel_button", "Esc"] {
            let mut shell = on_the_page();
            let leave = |shell: &mut Shell| match way {
                "Esc" => shell.key(Key::Escape),
                icon => click(shell, icon),
            };
            leave(&mut shell);
            assert_eq!(asked(&mut shell), (vec![], vec![]), "{way}: nothing to put back");
            shell.go(Screen::Video);
            let right = arrow(&shell, true);
            shell.button(right, true);
            // The window takes the size, and says so.
            shell.window((1024, 768));
            click(&mut shell, FULLSCREEN);
            asked(&mut shell);
            leave(&mut shell);
            assert_eq!(asked(&mut shell), (vec![PICTURE], vec![]), "{way}");
            assert_eq!((shell.screen(), shell.video.picture), (Screen::Options, PICTURE));
            shell.go(Screen::Video);
            assert_eq!(shell.seen, PICTURE, "and the page opens on it again");
        }
    }

    #[test]
    fn the_size_steps_through_those_the_monitor_has_room_for() {
        let mut shell = on_the_page();
        let mut press = |right: bool| {
            let at = arrow(&shell, right);
            shell.button(at, true);
            shell.button(at, false);
            let ends = match &shell.page().rows[1].kind {
                Kind::Pick { left, right } => (left.is_some(), right.is_some()),
                kind => panic!("{kind:?}"),
            };
            (shell.seen.window, ends)
        };
        assert_eq!(press(true), ((1024, 768), (true, true)));
        assert_eq!(press(true), ((1280, 720), (true, false)), "and no larger");
        assert_eq!(press(true), ((1280, 720), (true, false)));
        for _ in 0..3 {
            press(false);
        }
        assert_eq!(press(false), ((640, 480), (false, true)), "and no smaller");
        // From a size of the player's own the next one either way.
        shell.window((1000, 700));
        shell.focus = Some(Focus::Row(1, Part::Middle));
        shell.key(Key::Left);
        assert_eq!(shell.seen.window, (800, 600));
    }

    /// Alt+Enter keeps what it does at once, so Cancel does not undo it.
    #[test]
    fn the_key_is_no_part_of_what_cancel_puts_back() {
        let mut shell = on_the_page();
        click(&mut shell, "Water reflections");
        shell.fullscreen(true);
        asked(&mut shell);
        click(&mut shell, "cancel_button");
        assert_eq!(asked(&mut shell).0, [Picture { fullscreen: true, ..PICTURE }]);
    }

    #[test]
    fn the_games_rows_stand_where_they_did_and_the_engines_is_under_them() {
        let shell = on_the_page();
        let ys: Vec<f32> = shell.page().rows.iter().map(|r| r.y).collect();
        assert_eq!(ys[..8], [73.0, 101.0, 129.0, 157.0, 185.0, 213.0, 241.0, 269.0]);
        assert_eq!((ys[8], shell.page().bar.unwrap().y), (300.0, 331.0));
        assert!(find(&shell, FULLSCREEN)[1] < 480.0);
    }
}
