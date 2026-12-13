//! `Iron_3D.ini`, the engine's own settings. See `docs/22-settings.md`.

use std::path::Path;

use parkan_formats::gamedir;

pub const FILE: &str = "Iron_3D.ini";

/// The value of `key` in `[section]`, if the file has it.
pub fn value(game: &Path, section: &str, key: &str) -> Option<String> {
    let bytes = std::fs::read(gamedir::resolve(game, FILE)?).ok()?;
    value_in(&String::from_utf8_lossy(&bytes), section, key)
}

/// The value of `key` in `[section]` of an ini's `text`.
pub fn value_in(text: &str, section: &str, key: &str) -> Option<String> {
    let mut inside = false;
    for line in text.lines().map(str::trim) {
        if let Some(name) = line.strip_prefix('[').and_then(|l| l.strip_suffix(']')) {
            inside = name.eq_ignore_ascii_case(section);
        } else if inside
            && let Some((k, v)) = line.split_once('=')
            && k.trim().eq_ignore_ascii_case(key)
        {
            return Some(v.trim().to_owned());
        }
    }
    None
}

/// An ini's `text` with `key` of `[section]` set to `value`, every other line as it was: in the
/// key's own place, else at the section's end, else in a section added at the file's.
pub fn with_value(text: &str, section: &str, key: &str, value: &str) -> String {
    let named = |line: &str| {
        line.trim()
            .strip_prefix('[')
            .and_then(|l| l.strip_suffix(']'))
            .map(|n| n.eq_ignore_ascii_case(section))
    };
    let set = format!("{key}={value}");
    let mut lines: Vec<String> = text.lines().map(str::to_owned).collect();
    let Some(head) = lines.iter().position(|l| named(l) == Some(true)) else {
        if lines.last().is_some_and(|l| !l.trim().is_empty()) {
            lines.push(String::new());
        }
        lines.extend([format!("[{section}]"), set, String::new()]);
        return lines.join("\n");
    };
    let end = lines[head + 1..].iter().position(|l| named(l).is_some()).map_or(lines.len(), |n| head + 1 + n);
    let found = lines[head + 1..end]
        .iter()
        .position(|l| l.split_once('=').is_some_and(|(k, _)| k.trim().eq_ignore_ascii_case(key)));
    match found {
        Some(n) => lines[head + 1 + n] = set,
        None => {
            let last = lines[head..end].iter().rposition(|l| !l.trim().is_empty()).unwrap_or(0);
            lines.insert(head + last + 1, set);
        }
    }
    lines.join("\n") + "\n"
}

/// The level ratio `GAME_LEVEL` picks (`iron3d.dll:0x10076010`): 0 `EASY`, 1 `MEDIUM`,
/// anything else `HARD`. See `docs/26-damage.md`, "The difficulty ratio".
pub fn level_ratio(game: &Path) -> f32 {
    let level = value(game, "CS", "GAME_LEVEL").and_then(|v| v.parse::<i32>().ok()).unwrap_or(1);
    level_ratio_at(game, usize::try_from(level).unwrap_or(usize::MAX))
}

/// The level ratio of game level `level`, whatever `GAME_LEVEL` says.
pub fn level_ratio_at(game: &Path, level: usize) -> f32 {
    let (key, default) = match level {
        0 => ("EASY", 0.5),
        1 => ("MEDIUM", 0.7),
        _ => ("HARD", 1.0),
    };
    value(game, "LEVEL_RATIO", key).and_then(|v| v.parse().ok()).unwrap_or(default)
}

/// `[CS] GAME_LEVEL`: 0 easy, 1 medium, 2 hard. The value is the *index* the SuperAI is
/// built with, which is what picks `fDifficulty` ([`crate::progress::Progression::load`]).
pub fn game_level(game: &Path) -> usize {
    value(game, "CS", "GAME_LEVEL").and_then(|v| v.parse::<usize>().ok()).unwrap_or(1)
}

/// `[CS] FORCE_SOFTWARE_CURSOR`, read as `atoi` reads it (`iron3d.dll:0x100614e8`): anything
/// but 0 has the display draw the cursor itself (its slot 21 handed 0, `0x10061534`). The
/// install's own file sets 1. See `docs/42-selection.md`, "The cursor shows a state".
pub fn software_cursor(game: &Path) -> bool {
    value(game, "CS", "FORCE_SOFTWARE_CURSOR").is_some_and(|v| atoi(&v) != 0)
}

/// The C library's `atoi`: leading white space, a sign, and the digits up to the first that
/// is not one; 0 for none.
fn atoi(text: &str) -> i64 {
    let t = text.trim_start();
    let (sign, digits) = match t.as_bytes().first() {
        Some(b'-') => (-1, &t[1..]),
        Some(b'+') => (1, &t[1..]),
        _ => (1, t),
    };
    let n = digits
        .bytes()
        .take_while(u8::is_ascii_digit)
        .fold(0i64, |n, d| n.saturating_mul(10).saturating_add(i64::from(d - b'0')));
    sign * n
}

#[cfg(test)]
mod tests {
    use super::{atoi, value_in, with_value};

    #[test]
    fn a_setting_is_written_in_its_own_place_and_leaves_the_rest_as_it_was() {
        let text = "[CS]\nGAME_LEVEL=1\nMOUSE_SENS=100\n\n[TEMP]\nNORMALIZE=1\n";
        let set = with_value(text, "cs", "game_level", "2");
        assert_eq!(set, "[CS]\ngame_level=2\nMOUSE_SENS=100\n\n[TEMP]\nNORMALIZE=1\n");
        // A key the section has not goes to its end, ahead of the blank line and the next.
        let added = with_value(text, "CS", "SFX_VOLUME", "40");
        assert_eq!(added, "[CS]\nGAME_LEVEL=1\nMOUSE_SENS=100\nSFX_VOLUME=40\n\n[TEMP]\nNORMALIZE=1\n");
        // A section the file has not is added, to an empty file too.
        let new = with_value(&with_value("", "CS", "SFX_VOLUME", "40"), "CS", "CD_VOLUME", "7");
        assert_eq!(value_in(&new, "CS", "SFX_VOLUME").as_deref(), Some("40"));
        assert_eq!(value_in(&new, "CS", "CD_VOLUME").as_deref(), Some("7"));
        assert_eq!(value_in(&new, "TEMP", "CD_VOLUME"), None);
    }

    #[test]
    fn atoi_reads_a_leading_number_and_nothing_else() {
        assert_eq!([atoi("1"), atoi(" 12x"), atoi("-3"), atoi("x"), atoi("")], [1, 12, -3, 0, 0]);
    }
}
