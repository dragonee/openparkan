//! The sky at a moment: `docs/10-sky.md`, "The clock: sections in turn, and where it
//! starts", "Events", and "The dome, the fog and the scene colour".
//!
//! A file's sections play one after another as one cycle, and the clock starts at the
//! file's closing time. The atmosphere lerps the two keyframes of the current section
//! around its clock, colours channel by channel and floats linearly; the sky takes the
//! horizon, rings and apex for the dome, 700 × slots 5 and 6 for the fog, and slot 20
//! as the scene colour; the sun object takes slots 19, 17 and 21 for its two lights.
//! A body is up from its start opcode to the first stop at or after it.
//!
//! The port of the clock, events and flare gates in `openparkan/sky.py`.

use std::f32::consts::{PI, TAU};

use glam::Vec3;
use parkan_formats::sky::{
    APEX_SLOT, Atmosphere, CLOUD_SLOT, FOG_END_SLOT, FOG_SCALE, FOG_START_SLOT, HORIZON_SLOTS, Keyframe,
    RING2_SLOTS, RING3_SLOTS, SCENE_COLOUR_SLOT, SUN_LIGHT_SLOT,
};

/// The dome's parameter block (`0x1006f1ba`): height, cap angle, rings, and 2 to the
/// `AtmSkyDetail` 4 segments.
pub const DOME_HEIGHT: f32 = 10_000.0;
pub const DOME_ANGLE: f32 = PI / 4.0;
pub const DOME_RINGS: usize = 5;
pub const DOME_SEGMENTS: usize = 16;

/// The sphere the cap is cut from: *W* / (2 sin²(*A*/2)) (`0x100788c9`), which at a
/// quarter-turn cap is *W*(2 + √2) = 34142.1.
pub const DOME_RADIUS: f32 = DOME_HEIGHT * (2.0 + std::f32::consts::SQRT_2);

/// The clouds are the same cap with its origin this far below the camera (`0x1007a08e`).
pub const CLOUD_DROP: f32 = 5000.0;

/// The clouds' own fog (`0x1007a5d4`, the item's record of mask `0x40`): none up to the
/// dome's height less the drop, the 5000 the apex of their cap stands over the eye
/// (`0x10077c43`), and whole from a third of the sphere's radius, 11380.7 (`0x10077c73`).
/// Between, as every fog here, linear in the squared distance: the layer is whole overhead,
/// 0.77 of itself on the cap's first ring, 0.07 on its second, and the fog's colour from the
/// third ring out to the rim.
pub const CLOUD_FOG_START: f32 = DOME_HEIGHT - CLOUD_DROP;
pub const CLOUD_FOG_END: f32 = DOME_RADIUS / 3.0;

/// The cap carries **three** texture-coordinate sets, one a layer, and each is the same
/// top-down planar projection of the vertex -- `(x / R, y / R)` -- times its own constant
/// (`0x10078f2f`, `0x10078fa9`, `0x10079023`). The layer each belongs to is read from the
/// vertex stream the draw names (`docs/10-sky.md`, "The three layers and their texture
/// coordinates").
pub const NEBULA_UV_SCALE: f32 = 1.0;
pub const CLOUD_UV_SCALE: f32 = 3.0;
/// The stars', which the nebula's own draw carries as its second texture on a device with
/// render phase 4 (`Terrain.dll:0x100795e4`–`0x10079657`, `docs/10-sky.md`, "The stars ride
/// the nebula's draw").
pub const STARS_UV_SCALE: f32 = 15.0;

/// How long each layer takes to slide one whole tile of its texture. The sky's update
/// writes every vertex's three coordinate sets afresh each takt as `(K x / R + o, K y / R + o)`
/// with `o` the update's time since the sky's stamp, in milliseconds, modulo a period and
/// times its reciprocal (`Terrain.dll:0x1007b96a`–`0x1007bbab`; the offsets `0x1007aba0`,
/// `0x1007abe0`, `0x1007ac20`, their factors at `0x1009bf28`–`0x1009bf30`): the nebula
/// slides along both of its coordinates once every five minutes, the stars along both every
/// 100 s, and the clouds along their first alone every 50 s (`docs/10-sky.md`, "The layers
/// drift").
pub const NEBULA_DRIFT_MS: f64 = 300_000.0;
pub const STARS_DRIFT_MS: f64 = 100_000.0;
pub const CLOUD_DRIFT_MS: f64 = 50_000.0;

/// A layer's offset at the sky's clock `clock_ms`, for a layer that slides one tile every
/// `period_ms`: the fraction of the period the clock stands into.
pub fn layer_drift(clock_ms: f64, period_ms: f64) -> f32 {
    (clock_ms.rem_euclid(period_ms) / period_ms) as f32
}

/// Where the sun and the moon stand **at the top of their arc**: `CSun`'s constant
/// azimuth and tilt as a direction, `(sin A sin B, −cos A sin B, cos B)`
/// (`docs/10-sky.md`, "Where the sun stands").
pub const SUN_DIRECTION: Vec3 = Vec3::new(0.5, 0.0, 0.866_025_4);
pub const MOON_DIRECTION: Vec3 = Vec3::new(0.0, -0.766_044_4, 0.642_787_6);

/// A body travels an arc of `(SPAN × progress + START) × π` through its lifetime
/// (`Terrain.dll:0x1007ed40`), so it rises 18° below one horizon and sets 18° below the
/// other, standing at its constant azimuth and tilt halfway through.
pub const BODY_ARC_START: f32 = -0.1;
pub const BODY_ARC_SPAN: f32 = 1.2;

/// The sun object's second directional light's colour (`0x1007ed34`).
pub const SUN_SECOND_LIGHT_SLOT: usize = 21;
/// Its alpha scales how far the flare gates lift the main light (`0x1007ea14`).
pub const SUN_BOOST_SLOT: usize = 17;
/// The third float: the main light is slot 19 × this (`0x1006ac9a`).
pub const LIGHT_FLOAT: usize = 2;
/// The first float: the body sprite's extent across (`CSun +0x94`, `0x1006ac9a`).
pub const EXTENT_ACROSS_FLOAT: usize = 0;
/// The second float: its extent up (`CSun +0x98`).
pub const EXTENT_UP_FLOAT: usize = 1;
/// The fourth float: the running weather's intensity.
pub const WEATHER_FLOAT: usize = 3;

/// What each `sky.wea` slot is, fixed across all 29 missions (`docs/10-sky.md`, "The
/// sibling `sky.wea` -- the slot index is the role").
pub const SLOT_ROLES: [&str; 9] =
    ["nebula", "stars", "clouds", "sun", "moon", "flare", "flare2", "snow", "rain"];

/// Seconds in the 24-hour clock a keyframe's stamp is scaled against.
pub const CLOCK_DAY: u64 = 86_400;

/// The flare is out once the body is this far off the view axis (`docs/10-sky.md`,
/// "The lens flare").
pub const FLARE_CONE_DEGREES: f32 = 15.0;
/// The second gate ramps on the body's height between `cos 60°` and `cos 30°`; the
/// sun reaches exactly the top edge at the top of its arc.
pub const FLARE_HEIGHT_ZERO: f32 = 0.5;
pub const FLARE_HEIGHT_FULL: f32 = SUN_DIRECTION.z;
/// How far the gates lift the main light: from its colour `c` to `5c`.
pub const FLARE_LIGHT_BOOST: f32 = 5.0;

/// A ghost's half-size is `FLARE_SCALE × (viewport width / 2) × size`, which makes the
/// largest of the twelve an eighth of the screen across.
pub const FLARE_SCALE: f32 = 0.25;

/// The flare is skipped whole once the first gate falls below this.
pub const FLARE_CUT: f32 = 0.1;

/// One of the twelve sprites `CSun::RenderFlare` strings along the line from the body's
/// place on screen through the centre of it (`docs/10-sky.md`, "The lens flare"). The four
/// fields are four parallel tables in `Terrain.dll`'s data.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Ghost {
    /// Where on that line it sits: 1 is the body, 0 the middle of the screen.
    pub at: f32,
    /// Its size, against [`FLARE_SCALE`].
    pub size: f32,
    /// Its `D3DCOLOR` constant, ARGB. The engine scales **only the alpha** by the flare's
    /// intensity and leaves the three colour bytes alone (`0x1007ea14`'s helper).
    pub colour: [u8; 4],
    /// Which of the two `sky.wea` flare slots, 5 and 6, it draws with.
    pub texture: usize,
}

/// The twelve, in the tables' order.
pub const FLARE_ELEMENTS: [Ghost; 12] = [
    Ghost { at: 1.2, size: 0.2, colour: [0xFF, 0xB0, 0x90, 0xA3], texture: 0 },
    Ghost { at: 0.7, size: 0.3, colour: [0xFF, 0x5A, 0x58, 0xBB], texture: 0 },
    Ghost { at: 0.5, size: 0.2, colour: [0x96, 0x30, 0xBE, 0x52], texture: 1 },
    Ghost { at: 0.2, size: 0.1, colour: [0x96, 0xC9, 0x34, 0x32], texture: 1 },
    Ghost { at: 0.0, size: 0.1, colour: [0xFF, 0x30, 0xBE, 0x52], texture: 0 },
    Ghost { at: -0.2, size: 0.3, colour: [0x96, 0x96, 0x96, 0x64], texture: 1 },
    Ghost { at: -0.3, size: 0.3, colour: [0xFF, 0xB0, 0x90, 0xA3], texture: 0 },
    Ghost { at: -0.5, size: 0.7, colour: [0xFF, 0x7C, 0x6B, 0xC9], texture: 0 },
    Ghost { at: -0.6, size: 0.4, colour: [0x96, 0x30, 0x64, 0x52], texture: 1 },
    Ghost { at: -0.8, size: 1.0, colour: [0xFF, 0x0B, 0x17, 0xB9], texture: 0 },
    Ghost { at: -1.0, size: 0.3, colour: [0xFF, 0xB6, 0x26, 0xB1], texture: 0 },
    Ghost { at: -1.1, size: 0.2, colour: [0xFF, 0x7C, 0xC5, 0xC9], texture: 0 },
];

type Rgb = [f32; 3];

/// A place on the atmosphere's clock: a section, and seconds into its day.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Position {
    pub section: usize,
    pub seconds: f64,
}

impl Position {
    fn before(&self, other: &Position) -> bool {
        (self.section, self.seconds) < (other.section, other.seconds)
    }
}

/// The objects an event starts and stops (`docs/10-sky.md`, "The ten opcodes").
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Sun,
    Rain,
    Snow,
    Lightning,
}

/// `GetEvents`' switch (`0x1006e829`): an opcode as whether it starts its object, and
/// which. 2 and 7 share the default and do nothing.
pub fn event_of(opcode: u32) -> Option<(bool, Kind)> {
    Some(match opcode {
        0 => (true, Kind::Sun),
        1 => (false, Kind::Sun),
        3 => (true, Kind::Rain),
        4 => (false, Kind::Rain),
        5 => (true, Kind::Snow),
        6 => (false, Kind::Snow),
        8 => (true, Kind::Lightning),
        9 => (false, Kind::Lightning),
        _ => return None,
    })
}

/// One event of the cycle, where the clock passes its keyframe.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Event<'a> {
    pub position: Position,
    pub start: bool,
    pub kind: Kind,
    pub keyframe: &'a Keyframe,
}

/// Which body a start-`SUN` event makes: `GetEvents` compares the keyframe's first name
/// with the literal `"sun"`, and anything else is the moon.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Body {
    Sun,
    Moon,
}

impl Body {
    pub fn named(name: &str) -> Body {
        if name == "sun" { Body::Sun } else { Body::Moon }
    }

    /// The `sky.wea` slot it draws with: the fourth field of the block `GetEvents` fills
    /// from the one test against the literal `"sun"` (`docs/10-sky.md`, "Where the sun
    /// stands"). 3 and 4 are `sun` and `moon` in [`SLOT_ROLES`], which is read out of the
    /// file quite separately -- the engine and the data agree without either deriving the
    /// index from the other.
    pub fn slot(self) -> usize {
        match self {
            Body::Sun => 3,
            Body::Moon => 4,
        }
    }

    /// Its azimuth and its tilt from the zenith, the two constants `GetEvents` picks by
    /// the keyframe's name (`docs/10-sky.md`, "Where the sun stands").
    pub fn angles(self) -> (f32, f32) {
        match self {
            Body::Sun => (90f32.to_radians(), 30f32.to_radians()),
            Body::Moon => (0.0, 50f32.to_radians()),
        }
    }

    /// The unit direction **to** the body `progress` of the way through its lifetime.
    ///
    /// `CSun` turns `(cos θ, 0, −sin θ)` through `Rz(A)·Rx(B)` each takt and hands the
    /// result to the light manager as the first light's direction; this is its negation,
    /// the way a viewer sees the body. At `progress` ½ it is the fixed direction the
    /// azimuth and tilt name.
    pub fn direction(self, progress: f32) -> Vec3 {
        let (a, b) = self.angles();
        let theta = (BODY_ARC_SPAN * progress + BODY_ARC_START) * PI;
        let (sa, ca) = a.sin_cos();
        let (sb, cb) = b.sin_cos();
        let (st, ct) = theta.sin_cos();
        Vec3::new(sa * sb * st - ca * ct, -sa * ct - ca * sb * st, cb * st)
    }
}

/// How many sections the cycle walks.
pub fn section_count(atmosphere: &Atmosphere) -> usize {
    atmosphere.section_headers.len().max(1)
}

/// How long one section's day lasts in real seconds: its header's second time, as
/// `CAtmData` keeps it (`0x1006a070`).
pub fn day_seconds(atmosphere: &Atmosphere, section: usize) -> u64 {
    match atmosphere.section_headers.get(section) {
        Some(s) => u64::from(s.day.hour()) * 3600 + u64::from(s.day.minute()) * 60,
        None => atmosphere.day_seconds() as u64,
    }
}

/// Every section's day end to end: the whole cycle (`0x1006efcd`).
pub fn cycle_seconds(atmosphere: &Atmosphere) -> u64 {
    (0..section_count(atmosphere)).map(|s| day_seconds(atmosphere, s)).sum()
}

/// When in its section's day a stamp falls (`0x1006d460`): its seconds since midnight
/// × that section's day length ÷ 86400, in integers.
///
/// **The product is 32 bits** (docs/10, "How a keyframe's clock becomes an event time"): a
/// two-operand `imul` keeps its low 32 bits and an unsigned `div` takes them over 86400
/// (`Terrain.dll:0x1006d545`–`0x1006d553`; the same at `0x1006d248`, `0x1006d3a8`,
/// `0x1006dee5`, `0x100707bc` and the clock's start at `0x1006fb29`). It passes 2³² only on a day of more
/// than 49710 s, and only the two 24-hour skies have one: there a stamp past 13:48:30 wraps,
/// and C01 M01's 20:00 sun stop falls at 06:11:29, its 22:00 start at 08:11:29 and its 24:00
/// stop at 10:11:29, around a clock that opens at 09:55.
pub fn stamp_seconds(atmosphere: &Atmosphere, section: usize, hour: u32, minute: u32) -> u64 {
    let product = (hour * 3600 + minute * 60).wrapping_mul(day_seconds(atmosphere, section) as u32);
    u64::from(product) / CLOCK_DAY
}

/// When in its section's day a keyframe fires.
pub fn keyframe_seconds(atmosphere: &Atmosphere, keyframe: &Keyframe) -> u64 {
    stamp_seconds(atmosphere, keyframe.section, keyframe.hour, keyframe.minute)
}

/// Seconds forward from `from` to `to` (`CAtmData::GetTimeDiffInSec`, `0x1006a850`): out of
/// `from`'s section, through every section between, into `to`'s, wrapping round the
/// cycle when `to` is behind.
pub fn between(atmosphere: &Atmosphere, from: Position, to: Position) -> f64 {
    if from.section == to.section && to.seconds >= from.seconds {
        return to.seconds - from.seconds;
    }
    let count = section_count(atmosphere);
    let day = |s: usize| day_seconds(atmosphere, s) as f64;
    let mut total = day(from.section) - from.seconds;
    let mut s = (from.section + 1) % count;
    for _ in 0..count {
        if s == to.section {
            break;
        }
        total += day(s);
        s = (s + 1) % count;
    }
    total + to.seconds
}

/// Where the clock starts (`0x1006fab0`): the file's closing time, scaled by its
/// section's day.
pub fn start_position(atmosphere: &Atmosphere) -> Position {
    let start = &atmosphere.start;
    let section = (start.section() as usize).min(section_count(atmosphere) - 1);
    Position { section, seconds: stamp_seconds(atmosphere, section, start.hour(), start.minute()) as f64 }
}

/// Seconds since the atmosphere's epoch `elapsed` real seconds after the mission loads:
/// the epoch is set the start's distance from *(0, 0)* back (`0x10070330`).
pub fn since_epoch(atmosphere: &Atmosphere, elapsed: f64) -> f64 {
    between(atmosphere, Position::default(), start_position(atmosphere)) + elapsed
}

/// The position `elapsed` real seconds after the mission loads (`0x10070040`): the time
/// since the epoch, modulo the cycle, walked through the sections from section 0.
pub fn position(atmosphere: &Atmosphere, elapsed: f64) -> Position {
    let cycle = cycle_seconds(atmosphere) as f64;
    if cycle <= 0.0 {
        return Position::default();
    }
    let mut t = since_epoch(atmosphere, elapsed).rem_euclid(cycle);
    let count = section_count(atmosphere);
    for section in 0..count {
        let day = day_seconds(atmosphere, section) as f64;
        if t < day || section + 1 == count {
            return Position { section, seconds: t.min(day) };
        }
        t -= day;
    }
    Position::default()
}

/// One section's keyframes in time order, as `0x10067500`'s bubble sort leaves them.
pub fn section_keyframes(atmosphere: &Atmosphere, section: usize) -> Vec<&Keyframe> {
    let mut frames: Vec<&Keyframe> = atmosphere.keyframes.iter().filter(|k| k.section == section).collect();
    frames.sort_by_key(|k| k.minutes());
    frames
}

/// Every event of the cycle in order, section then time; opcodes 2 and 7 are left out.
pub fn events(atmosphere: &Atmosphere) -> Vec<Event<'_>> {
    (0..section_count(atmosphere))
        .flat_map(|section| section_keyframes(atmosphere, section))
        .filter_map(|k| {
            let (start, kind) = event_of(k.opcode)?;
            let position = Position { section: k.section, seconds: keyframe_seconds(atmosphere, k) as f64 };
            Some(Event { position, start, kind, keyframe: k })
        })
        .collect()
}

/// How long a body started at `start` is given (`0x1006dcb7`): forward to the first
/// stop-`SUN` keyframe at or after it, in its section and then the later ones, and
/// before the end of the cycle, the last section's full day. It never wraps back to
/// section 0, and a stop stamped 24:00 lies on that end and does not count -- but on a
/// 24-hour day, where the stamp's product wraps ([`stamp_seconds`]), 24:00 falls at
/// 10:11:29 and does. `None` when nothing is found.
pub fn lifetime(atmosphere: &Atmosphere, start: Position) -> Option<f64> {
    let last = section_count(atmosphere) - 1;
    let end = Position { section: last, seconds: day_seconds(atmosphere, last) as f64 };
    events(atmosphere)
        .iter()
        .filter(|e| !e.start && e.kind == Kind::Sun)
        .map(|e| e.position)
        .find(|p| !p.before(&start) && p.before(&end))
        .map(|p| between(atmosphere, start, p))
}

/// Every body the cycle starts: which, where it starts, and how long it is given. When
/// the search finds no stop, the block keeps what the previous search left, which no
/// shipped start meets once its stamps wrap as the game's do ([`stamp_seconds`]); a first
/// start with no stop is given nothing.
pub fn bodies(atmosphere: &Atmosphere) -> Vec<(Body, Position, f64)> {
    let mut previous = 0.0;
    events(atmosphere)
        .iter()
        .filter(|e| e.start && e.kind == Kind::Sun)
        .map(|e| {
            previous = lifetime(atmosphere, e.position).unwrap_or(previous);
            (Body::named(&e.keyframe.name), e.position, previous)
        })
        .collect()
}

/// The bodies up `elapsed` real seconds after the mission loads, in the order they
/// start: each from the last time the clock passed its start, for its lifetime. The last
/// event position starts at *(0, 0)*, so the first takt fires every event stamped before
/// the clock's start, and a body due by then is up as the mission begins; one stamped
/// after it waits for the clock.
pub fn bodies_up(atmosphere: &Atmosphere, elapsed: f64) -> Vec<Body> {
    bodies_aloft(atmosphere, elapsed).into_iter().map(|(body, _)| body).collect()
}

/// The same, each with how far through its lifetime it is, 0 to 1 — the fraction `CSun`
/// forms as `(now − start) ÷ lifetime` and clamps to 1 (`Terrain.dll:0x1007ed4c`), which
/// is what carries a body along its arc.
pub fn bodies_aloft(atmosphere: &Atmosphere, elapsed: f64) -> Vec<(Body, f32)> {
    let now = since_epoch(atmosphere, elapsed);
    let cycle = (cycle_seconds(atmosphere) as f64).max(1.0);
    bodies(atmosphere)
        .into_iter()
        .filter_map(|(body, start, life)| {
            let fired = between(atmosphere, Position::default(), start);
            if now < fired {
                return None;
            }
            let into = (now - fired).rem_euclid(cycle);
            (into < life).then(|| (body, (into / life.max(1.0)) as f32))
        })
        .collect()
}

/// Whether the atmosphere calls it night `elapsed` real seconds after the mission loads, which
/// picks the ambient variations' `NIGHT_` list over the `DAY_` one (`iron3d.dll:0x1008e7f7`-
/// `0x1008e81a`, docs/34, "Ambient sound"). The level's `+0xae4` is the atmosphere, the one
/// object of class 7 the mission load adds (`0x100a24b5`-`0x100a24c3`); its interface 3 is its
/// `+0x130` (`Terrain.dll:0x1006f9c8`), whose slot 6 (`0x10070710`) takes the first `SUN` body
/// on its list (`0x100708d0`), the sun's or the moon's, and its `+0x84` -- the main light's
/// colour every body of the type is handed, slot 19 × the third float -- or nothing when no body
/// is up (`0x100709f3`), and answers night while that colour's length is not over 1.1
/// (`0x1009bb48`). That is the lamps' own test ([`Sky::by_day`]), with no body up counted night.
pub fn night(atmosphere: &Atmosphere, elapsed: f64) -> bool {
    bodies_up(atmosphere, elapsed).is_empty()
        || !at(atmosphere, position(atmosphere, elapsed)).is_some_and(|s| s.by_day())
}

/// The keyframe that started the `kind` of weather running `elapsed` real seconds after the
/// mission loads, or `None` while none runs: the last of its events the clock has passed is
/// a start. The clock's first takt fires every event stamped before its start
/// (`0x10070330` leaves the last event position at *(0, 0)*), and from the second time
/// round the cycle an event late in it has been passed too.
pub fn running(atmosphere: &Atmosphere, elapsed: f64, kind: Kind) -> Option<&Keyframe> {
    let cycle = cycle_seconds(atmosphere) as f64;
    if cycle <= 0.0 {
        return None;
    }
    let since = since_epoch(atmosphere, elapsed);
    let (laps, into) = ((since / cycle).floor(), since.rem_euclid(cycle));
    let of_kind: Vec<(f64, Event)> = events(atmosphere)
        .into_iter()
        .filter(|e| e.kind == kind)
        .map(|e| (between(atmosphere, Position::default(), e.position), e))
        .collect();
    let last =
        of_kind.iter().rev().find(|(at, _)| *at <= into).or(if laps >= 1.0 { of_kind.last() } else { None });
    last.filter(|(_, e)| e.start).map(|(_, e)| e.keyframe)
}

/// What the sky holds at one moment. Colours are the files' own, 0..1; the lights may
/// run past 1.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Sky {
    /// Each group runs north, east, south, west: index k at k × 90° from +y to +x.
    pub horizon: [Rgb; 4],
    pub ring3: [Rgb; 4],
    pub ring2: [Rgb; 4],
    pub apex: Rgb,
    /// The same four groups' **alpha**, in the same order, and the apex's. The dome is
    /// drawn over the nebula, so this is what lets the nebula through: *measured* over all
    /// 656 shipped keyframes, the apex is alpha 0 on 355 of them and the horizon 255 on
    /// 2594 of its 2624, so the gradient is clear overhead and solid at the rim. The
    /// control is in the same read: slot 20, the scene colour, is alpha 255 on all 656.
    pub horizon_alpha: [f32; 4],
    pub ring3_alpha: [f32; 4],
    pub ring2_alpha: [f32; 4],
    pub apex_alpha: f32,
    /// The clouds' own colour and alpha, slot 18, which tints their layer.
    pub cloud_colour: [f32; 4],
    pub fog_start: f32,
    pub fog_end: f32,
    pub scene_colour: Rgb,
    /// The sun object's main light before the flare lifts it: slot 19 × the third float.
    pub sun_light: Rgb,
    /// Slot 17's alpha ÷ 255: how far the flare gates may lift the main light.
    pub sun_boost: f32,
    /// Slot 17's colour: the one colour all four vertices of a body's sprite carry. The
    /// sprite's stream block gives its diffuse as `CSun +0x95c`, property 5, with a stride of
    /// 0 (`Terrain.dll:0x1007cd98`-`0x1007cdaa`), and its specular as `0xff000000`
    /// (`0x1007cd7e`), no fog. *Measured*: black on 12 of the 545 keyframes inside a body's
    /// window, start to stop, every one of them its first or last and at alpha 0, and on 72
    /// of the 111 outside every one (docs/10, "A black slot 17 and a body's window").
    pub body_tint: Rgb,
    /// The sun object's second light: slot 21.
    pub second_light: Rgb,
    /// The body sprite's extent across and up: the first two floats (`CSun +0x94`,
    /// `+0x98`). *Measured* over all 656 keyframes of the 29 shipped files: across runs
    /// 0.4 to 3.3 and up 0.4 to 3.0, and **across is at or above up on all 656**, so a
    /// body is never drawn taller than it is wide. Most are (1, 1) or (0.65, 0.65). They
    /// are a factor and not a length, the base being camera slot 27, which is not read.
    pub body_extent: [f32; 2],
    /// What the weather runs at: the fourth float, which rain, snow and lightning each take
    /// (`0x1006ce00`, `0x1006cd81`, `0x1006cef8`).
    pub weather: f32,
    /// Slot 19 as it is, before the third float scales it: what rain and snow are coloured
    /// from (docs/10-sky.md, "The weather").
    pub weather_colour: Rgb,
}

fn lerp(a: Rgb, b: Rgb, t: f32) -> Rgb {
    std::array::from_fn(|i| a[i] + (b[i] - a[i]) * t)
}

/// Lerp one colour slot channel by channel, alpha too, then to 0..1.
fn channels(k0: &Keyframe, k1: &Keyframe, slot: usize, t: f32) -> [f32; 4] {
    let (a, b) = (k0.colour(slot), k1.colour(slot));
    std::array::from_fn(|i| (f32::from(a[i]) + (f32::from(b[i]) - f32::from(a[i])) * t) / 255.0)
}

fn colour(k0: &Keyframe, k1: &Keyframe, slot: usize, t: f32) -> Rgb {
    let [r, g, b, _] = channels(k0, k1, slot, t);
    [r, g, b]
}

/// The sky at `now` (`0x1006a970`): the two keyframes of `now`'s section around its
/// clock, wrapping from the section's last keyframe to its first.
pub fn at(atmosphere: &Atmosphere, now: Position) -> Option<Sky> {
    let frames = section_keyframes(atmosphere, now.section);
    let first = *frames.first()?;
    let day = day_seconds(atmosphere, now.section).max(1) as f64;
    let when = |k: &Keyframe| keyframe_seconds(atmosphere, k) as f64;
    let clock = now.seconds.rem_euclid(day);
    let next = frames.iter().position(|k| when(k) > clock).unwrap_or(frames.len());
    let (k0, k1, span_start, span_end) = if next == 0 || next == frames.len() {
        let last = *frames.last()?;
        let start = when(last) - if next == 0 { day } else { 0.0 };
        (last, first, start, when(first) + if next == 0 { 0.0 } else { day })
    } else {
        let (a, b) = (frames[next - 1], frames[next]);
        (a, b, when(a), when(b))
    };
    let t = if span_end > span_start { ((clock - span_start) / (span_end - span_start)) as f32 } else { 0.0 };
    let t = t.clamp(0.0, 1.0);
    let group = |slots: [usize; 4]| slots.map(|s| colour(k0, k1, s, t));
    let alpha = |slots: [usize; 4]| slots.map(|s| channels(k0, k1, s, t)[3]);
    let number = |slot: usize| k0.number(slot) + (k1.number(slot) - k0.number(slot)) * t;
    let light = k0.intensity[LIGHT_FLOAT] + (k1.intensity[LIGHT_FLOAT] - k0.intensity[LIGHT_FLOAT]) * t;
    Some(Sky {
        horizon: group(HORIZON_SLOTS),
        ring3: group(RING3_SLOTS),
        ring2: group(RING2_SLOTS),
        apex: colour(k0, k1, APEX_SLOT, t),
        horizon_alpha: alpha(HORIZON_SLOTS),
        ring3_alpha: alpha(RING3_SLOTS),
        ring2_alpha: alpha(RING2_SLOTS),
        apex_alpha: channels(k0, k1, APEX_SLOT, t)[3],
        cloud_colour: channels(k0, k1, CLOUD_SLOT, t),
        fog_start: FOG_SCALE * number(FOG_START_SLOT),
        fog_end: FOG_SCALE * number(FOG_END_SLOT),
        scene_colour: colour(k0, k1, SCENE_COLOUR_SLOT, t),
        sun_light: colour(k0, k1, SUN_LIGHT_SLOT, t).map(|c| c * light),
        sun_boost: channels(k0, k1, SUN_BOOST_SLOT, t)[3],
        body_tint: colour(k0, k1, SUN_BOOST_SLOT, t),
        second_light: colour(k0, k1, SUN_SECOND_LIGHT_SLOT, t),
        body_extent: [EXTENT_ACROSS_FLOAT, EXTENT_UP_FLOAT]
            .map(|f| k0.intensity[f] + (k1.intensity[f] - k0.intensity[f]) * t),
        weather: k0.intensity[WEATHER_FLOAT]
            + (k1.intensity[WEATHER_FLOAT] - k0.intensity[WEATHER_FLOAT]) * t,
        weather_colour: colour(k0, k1, SUN_LIGHT_SLOT, t),
    })
}

/// The material named for one of the nine `sky.wea` roles, or `None` when the file is not
/// read or the slot is empty.
pub fn role_texture<'a>(atmosphere: &'a Atmosphere, role: &str) -> Option<&'a str> {
    let index = SLOT_ROLES.iter().position(|r| *r == role)?;
    atmosphere.textures.get(index).map(String::as_str).filter(|n| !n.is_empty())
}

/// The material a body draws with: its own slot's name.
pub fn body_texture(atmosphere: &Atmosphere, body: Body) -> Option<&str> {
    let index = body.slot();
    atmosphere.textures.get(index).map(String::as_str).filter(|n| !n.is_empty())
}

/// The flare's first gate (`docs/10-sky.md`, "The lens flare"): out once `toward` is
/// more than 15° off the view axis, linear in the cosine to full on it.
pub fn flare_view_gate(view: Vec3, toward: Vec3) -> f32 {
    let cos = view.normalize_or_zero().dot(toward.normalize_or_zero());
    let edge = FLARE_CONE_DEGREES.to_radians().cos();
    ((cos - edge) / (1.0 - edge)).clamp(0.0, 1.0)
}

/// The flare's second gate, on the height of a body's unit direction.
pub fn flare_height_gate(height: f32) -> f32 {
    ((height - FLARE_HEIGHT_ZERO) / (FLARE_HEIGHT_FULL - FLARE_HEIGHT_ZERO)).clamp(0.0, 1.0)
}

/// How far out of the eye the sun's ray starts: half a metre (`Terrain.dll:0x1009a1fc`,
/// `0x1007e2a0`-`0x1007e3f4`).
pub const SUN_RAY_FROM: f32 = 0.5;
/// How much of the camera's far plane the ray reaches along the body's way: half. The sun's
/// draw reads the far out of the parameter block the camera's slot 7 copies it
/// (`Terrain.dll:0x1007d9a1`, `0x10084910`; `ebp - 0x60c`, `CCamera +0x14c`), hands it with the
/// near and the field to its own projector, which takes it as the far plane
/// (`0x1007f290`, `0x1008bca0`), and stands the ray's end half of it off the eye against the
/// body's travel (`0x1007dcca`-`0x1007dd8c`, `0x1007de64`).
pub const SUN_RAY_OF_FAR: f32 = 0.5;

/// The segment the sun's draw asks the world along (docs/10-sky.md, "The lens flare"): from
/// `eye` toward a body along the unit vector `toward`, through a camera whose far plane is
/// `far` -- 500 long from a unit's own camera, whose far is 1000, and 350 from the outer, the
/// command and the briefing cameras, whose far is 700.
pub fn sun_ray(eye: Vec3, toward: Vec3, far: f32) -> (Vec3, Vec3) {
    (eye + toward * SUN_RAY_FROM, eye + toward * (SUN_RAY_OF_FAR * far))
}

/// The sun object's two directional lights' colours with the body at `toward`, seen along `view`
/// (`docs/10-sky.md`, "What the sun does with its seven values"): the main light is
/// `lerp(c, 5c, gate1² × gate2 × slot 17's alpha)` of slot 19 × the third float
/// (`0x1007ea14`), the second slot 21.
pub fn sun_lights(sky: &Sky, toward: Vec3, view: Vec3) -> [Rgb; 2] {
    let gate = flare_view_gate(view, toward);
    let lift = gate * gate * flare_height_gate(toward.z) * sky.sun_boost;
    let main = sky.sun_light.map(|c| c + (FLARE_LIGHT_BOOST * c - c) * lift);
    [main, sky.second_light]
}

/// The length of the sun's light past which its draw calls it day (`Terrain.dll:0x1009bb48`).
pub const DAY_LIGHT: f32 = 1.1;

/// The infrared's two constants: a third of each channel, and the gain on their sum
/// (`Terrain.dll:0x1009b360`, 0.33, and `0x1009b35c`, 7.0).
pub const INFRARED_SHARE: f32 = 0.33;
pub const INFRARED_GAIN: f32 = 7.0;

/// The camera's infrared on a stored colour: the shader component's slot 5
/// (`Terrain.dll:0x1004f900`, docs/10, "The colour filter is the camera's infrared"). Seven
/// times 0.33 of the three bytes' sum, rounded and held to 255, as the green alone; the red
/// and the blue are 0 and the alpha is the caller's to keep.
pub fn infrared(c: Rgb) -> Rgb {
    let [r, g, b] = c.map(|v| (v.clamp(0.0, 1.0) * 255.0).round());
    let green = ((r * INFRARED_SHARE + g * INFRARED_SHARE + b * INFRARED_SHARE) * INFRARED_GAIN).round();
    [0.0, green.min(255.0) / 255.0, 0.0]
}

/// The colour on a body's four corners, which the texture is multiplied by, its alpha with the
/// texture's and its colour with the texture's: slot 17, whole (`Terrain.dll:0x1007cd98`), under
/// the render phase `CSun`'s constructor gives the sprite (`0x1007c9d6`, the shade's slot 7,
/// `+0x192c`: 2 on a device that has it, `0x1004119b`), whose stage 0 modulates both
/// (`Ngi32.dll:0x10034cb0`). The infrared's filter keeps the alpha (`0x1004f900`).
pub fn body_colour(sky: &Sky, infrared_on: bool) -> [f32; 4] {
    let [r, g, b] = if infrared_on { infrared(sky.body_tint) } else { sky.body_tint };
    [r, g, b, sky.sun_boost]
}

/// What the sky's and the sun's draws leave of a frame's colours.
#[derive(Clone, Debug, PartialEq)]
pub struct Seen {
    /// The fog colour: the device's `FOGCOLOR`, the rim's colour and the colour of the sky's
    /// screen-wide quad.
    pub fog: Rgb,
    /// The dome's vertex colours in [`dome`]'s order.
    pub dome: Vec<[f32; 4]>,
    /// The sun object's two lights' colours.
    pub lights: [Rgb; 2],
    /// Whether the lens flare is drawn at all.
    pub flare: bool,
}

impl Sky {
    /// Whether the sun's draw calls it day: the length of the main light's colour, slot 19 × the
    /// third float before the flare's lift, over [`DAY_LIGHT`] (`Terrain.dll:0x1007e6e8`-
    /// `0x1007e75d`). It tells every unit and building when the answer turns, and the lamps are
    /// lit by night (docs/11, "A lamp burns by night").
    pub fn by_day(&self) -> bool {
        Vec3::from_array(self.sun_light).length() > DAY_LIGHT
    }

    /// This frame's sky from a camera heading `heading` and looking along `view`, the body up
    /// standing at `toward`. With the camera's `infrared` on, the sky's draw puts its fog
    /// colour through the shader component's slot 5 (`Terrain.dll:0x10079b05`) and then every
    /// one of the dome's vertex colours (`0x10079b4f`-`0x10079bb6`), the rim taking the fog
    /// colour as it then is (`0x10079bb8`); and the sun's draw passes over its flare and the
    /// flare's lift of the main light (`0x1007e7ee`-`0x1007e7f9`), handing the light manager
    /// the plain colour instead (`0x1007eba3`). The lights' own colours are not filtered.
    pub fn seen(&self, heading: f32, toward: Option<Vec3>, view: Vec3, infrared: bool) -> Seen {
        self.seen_along(heading, toward, view, infrared, true)
    }

    /// [`Sky::seen`], with whether the sun's ray reached the body: stopped on a face it takes
    /// the flare and the flare's lift of the main light away (`Terrain.dll:0x1007e4c2`, read at
    /// `0x1007e7d4`), the same jump the infrared takes to the plain colour.
    pub fn seen_along(
        &self,
        heading: f32,
        toward: Option<Vec3>,
        view: Vec3,
        infrared: bool,
        line_clear: bool,
    ) -> Seen {
        let through = |c: Rgb| if infrared { self::infrared(c) } else { c };
        let fog = through(self.fog_colour(heading));
        let rim = self.dome_colours(fog).len() - DOME_SEGMENTS;
        let dome = self
            .dome_colours(fog)
            .into_iter()
            .enumerate()
            .map(|(i, [r, g, b, a])| {
                let [r, g, b] = if i >= rim { fog } else { through([r, g, b]) };
                [r, g, b, a]
            })
            .collect();
        let lights = match toward {
            Some(_) if infrared || !line_clear => [self.sun_light, self.second_light],
            Some(toward) => sun_lights(self, toward, view),
            None => [[0.0; 3]; 2],
        };
        Seen { fog, dome, lights, flare: toward.is_some() && !infrared && line_clear }
    }

    /// The fog colour looking along `heading`, radians from +y towards +x
    /// (`Terrain.dll:0x10079730`): whole degrees from −180, the quadrant and the
    /// fraction through it blending two horizon colours.
    pub fn fog_colour(&self, heading: f32) -> Rgb {
        let heading = (heading + PI).rem_euclid(TAU) - PI;
        let deg = ((heading + PI) * 180.0 / PI).floor() as i32;
        let k = ((deg / 90 + 2) % 4) as usize;
        let f = (deg % 90) as f32 / 90.0;
        lerp(self.horizon[k], self.horizon[(k + 1) % 4], f)
    }

    /// The dome's vertex colours in [`dome`]'s order: the apex and ring 1 the apex, rings
    /// 2–4 their compass groups, the rim `rim` (`0x1007ac60`). Each carries its keyframe's
    /// own alpha, which is what the nebula under it shows through; the rim takes the fog's,
    /// which has none of its own, so it is drawn solid.
    pub fn dome_colours(&self, rim: Rgb) -> Vec<[f32; 4]> {
        let quarter = DOME_SEGMENTS / 4;
        let around = |group: [Rgb; 4], alpha: [f32; 4], j: usize| {
            let (q, m) = (j / quarter, j % quarter);
            let f = m as f32 / quarter as f32;
            let [r, g, b] = lerp(group[q], group[(q + 1) % 4], f);
            [r, g, b, alpha[q] + (alpha[(q + 1) % 4] - alpha[q]) * f]
        };
        let apex = [self.apex[0], self.apex[1], self.apex[2], self.apex_alpha];
        let mut out = vec![apex];
        for ring in 1..=DOME_RINGS {
            for j in 0..DOME_SEGMENTS {
                out.push(match ring {
                    1 => apex,
                    2 => around(self.ring2, self.ring2_alpha, j),
                    3 => around(self.ring3, self.ring3_alpha, j),
                    4 => around(self.horizon, self.horizon_alpha, j),
                    _ => [rim[0], rim[1], rim[2], 1.0],
                });
            }
        }
        out
    }
}

/// One vertex's texture coordinates for a sky layer: the vertex projected straight down
/// on to the horizontal plane, in radii, times the layer's own scale
/// (`0x10078eea`–`0x10079093`). At the rim that reaches sin(π/4) = 0.707 of the scale, so
/// the nebula's set never leaves one tile and the clouds' crosses three.
pub fn layer_uv(vertex: Vec3, scale: f32) -> [f32; 2] {
    [vertex.x / DOME_RADIUS * scale, vertex.y / DOME_RADIUS * scale]
}

/// The dome around the camera (`0x100787f0`): the apex at the dome's height, then
/// ring by ring a spherical cap whose rim lies at eye height.
pub fn dome() -> Vec<Vec3> {
    let radius = DOME_HEIGHT / (2.0 * (DOME_ANGLE / 2.0).sin().powi(2));
    let mut out = vec![Vec3::new(0.0, 0.0, DOME_HEIGHT)];
    for r in 1..=DOME_RINGS {
        let theta = r as f32 / DOME_RINGS as f32 * DOME_ANGLE;
        for j in 0..DOME_SEGMENTS {
            let phi = j as f32 * TAU / DOME_SEGMENTS as f32;
            out.push(Vec3::new(
                radius * theta.sin() * phi.sin(),
                radius * theta.sin() * phi.cos(),
                radius * theta.cos() + DOME_HEIGHT - radius,
            ));
        }
    }
    out
}

/// A cap vertex's normal, the stream the cap keeps at `+0x3c` for its lit layer, the clouds
/// (`0x10078c39`–`0x10078edd`, a `{pointer, 4}` pair in the normal place of the block at
/// `+0x134`): the unit vector **out** from the sphere's centre, each component a signed byte
/// at 127 -- (0, 0, 1) at the apex, 45° off it at the rim. It points up and away from the eye
/// inside, so the layer is lit by whichever of the sun object's two lights comes down at it:
/// the main one while the body is above the horizon, the second while it is below.
pub fn dome_normal(vertex: Vec3) -> Vec3 {
    let out = (vertex - Vec3::new(0.0, 0.0, DOME_HEIGHT - DOME_RADIUS)) / DOME_RADIUS;
    (out * 127.0).round() / 127.0
}

/// The dome's triangles over [`dome`]'s vertices, wound to face its centre.
pub fn dome_indices() -> Vec<u32> {
    let at = |ring: usize, j: usize| (1 + (ring - 1) * DOME_SEGMENTS + j % DOME_SEGMENTS) as u32;
    let mut out = Vec::new();
    for j in 0..DOME_SEGMENTS {
        out.extend([0, at(1, j + 1), at(1, j)]);
    }
    for ring in 1..DOME_RINGS {
        for j in 0..DOME_SEGMENTS {
            let (a, b, c, d) = (at(ring, j), at(ring, j + 1), at(ring + 1, j), at(ring + 1, j + 1));
            out.extend([a, b, c, b, d, c]);
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use parkan_formats::sky::{ClockTime, Section};

    use super::*;

    fn keyframe(section: usize, hour: u32, minute: u32, opcode: u32, name: &str) -> Keyframe {
        Keyframe {
            hour,
            minute,
            section,
            slots: [[0u8; 4]; 22],
            name: name.to_owned(),
            names: vec![
                name.to_owned(),
                String::new(),
                String::new(),
                String::new(),
                String::new(),
                String::new(),
            ],
            effects: Vec::new(),
            intensity: [0.0; 4],
            opcode,
            version: 3,
            time: ClockTime::of(hour, minute),
        }
    }

    fn sky_keyframe(hour: u32, horizon_red: u8, fog_end: f32) -> Keyframe {
        let mut k = keyframe(0, hour, 0, 7, "");
        k.slots[HORIZON_SLOTS[0]] = [0, 0, horizon_red, 255];
        k.slots[FOG_END_SLOT] = fog_end.to_le_bytes();
        k
    }

    /// Sections whose days last these many minutes, starting at `start`.
    fn atmosphere(days: &[u32], keyframes: Vec<Keyframe>, start: ClockTime) -> Atmosphere {
        let section_headers = days
            .iter()
            .enumerate()
            .map(|(index, &minutes)| Section {
                index,
                version: 1,
                count: 0,
                end: ClockTime::of(23, 59),
                day: ClockTime::of(minutes / 60, minutes % 60),
            })
            .collect();
        Atmosphere {
            sections: days.len() as u32,
            header: vec![0u8; parkan_formats::sky::HEADER_SIZE],
            section_headers,
            keyframes,
            start,
            trailer_word: 0,
            sky_flag: 0,
            textures: Vec::new(),
        }
    }

    fn day(keyframes: Vec<Keyframe>) -> Atmosphere {
        atmosphere(&[24], keyframes, ClockTime::default())
    }

    fn at_seconds(section: usize, seconds: f64) -> Position {
        Position { section, seconds }
    }

    #[test]
    fn weather_runs_from_its_start_to_its_stop_and_takes_the_fourth_float() {
        // Two 24-minute days, a minute of the clock a second: the first dry, the second
        // raining from 04:00 to 09:00 and coming on by degrees; the clock starts at 01:00.
        let mut start = keyframe(1, 4, 0, 3, "");
        start.effects = vec!["atm_rain1.wav".to_owned()];
        start.slots[SUN_LIGHT_SLOT] = [0, 0, 200, 255];
        let mut hard = keyframe(1, 6, 0, 7, "");
        hard.intensity[WEATHER_FLOAT] = 0.8;
        hard.slots[SUN_LIGHT_SLOT] = [100, 0, 100, 255];
        let a = atmosphere(
            &[24, 24],
            vec![keyframe(0, 0, 0, 7, ""), start, hard, keyframe(1, 9, 0, 4, "")],
            ClockTime::of(1, 0),
        );
        // An hour of the clock is 60 s; the second day starts 1380 s after the clock does.
        let begins = 1380.0 + 240.0;
        assert!(running(&a, 0.0, Kind::Rain).is_none());
        assert!(running(&a, begins - 1.0, Kind::Rain).is_none());
        let started = running(&a, begins + 1.0, Kind::Rain).expect("raining");
        assert_eq!(started.effects, ["atm_rain1.wav"]);
        assert!(running(&a, begins + 1.0, Kind::Snow).is_none());
        // Half way to the next keyframe the intensity and slot 19 are half way too.
        let sky = at(&a, position(&a, begins + 60.0)).unwrap();
        assert!((sky.weather - 0.4).abs() < 1e-4, "{}", sky.weather);
        assert!((sky.weather_colour[0] - 150.0 / 255.0).abs() < 1e-4);
        assert!((sky.weather_colour[2] - 50.0 / 255.0).abs() < 1e-4);
        // It stops at 09:00, and rains again the second time round the two days.
        assert!(running(&a, 1380.0 + 541.0, Kind::Rain).is_none());
        assert!(running(&a, begins + 2880.0 + 1.0, Kind::Rain).is_some());
    }

    #[test]
    fn weather_started_before_the_clocks_start_runs_from_the_first_takt() {
        // Snow from 00:00 to 23:00 of a 24-minute day whose clock starts at 01:00.
        let a =
            atmosphere(&[24], vec![keyframe(0, 0, 0, 5, ""), keyframe(0, 23, 0, 6, "")], ClockTime::of(1, 0));
        assert!(running(&a, 0.0, Kind::Snow).is_some());
        // 23:00 is 1320 s after the clock's start; the next day's snow starts 60 s on.
        assert!(running(&a, 1321.0, Kind::Snow).is_none());
        assert!(running(&a, 1381.0, Kind::Snow).is_some());
    }

    #[test]
    fn keyframes_lerp_around_the_clock_and_wrap_at_midnight() {
        let a = day(vec![sky_keyframe(18, 200, 1.0), sky_keyframe(6, 100, 0.5)]);
        // A 24-minute day: 6h is 360 s, 18h 1080 s.
        let noon = at(&a, at_seconds(0, 720.0)).unwrap();
        assert!((noon.horizon[0][0] - 150.0 / 255.0).abs() < 1e-5);
        assert!((noon.fog_end - 525.0).abs() < 1e-3);
        let midnight = at(&a, at_seconds(0, 0.0)).unwrap();
        assert!((midnight.horizon[0][0] - 150.0 / 255.0).abs() < 1e-5, "halfway from 18h to 6h");
        let evening = at(&a, at_seconds(0, 1080.0 + 1440.0)).unwrap();
        assert!((evening.fog_end - 700.0).abs() < 1e-3, "a whole day later");
    }

    #[test]
    fn a_named_keyframe_is_one_of_the_two_around_the_clock() {
        // The sun's start keyframe carries colours like any other.
        let mut sun = sky_keyframe(12, 0, 0.6);
        sun.name = "sun".to_owned();
        sun.opcode = 0;
        let a = day(vec![sky_keyframe(6, 100, 0.5), sun, sky_keyframe(18, 200, 1.0)]);
        let sky = at(&a, at_seconds(0, 720.0)).unwrap();
        assert!((sky.fog_end - 420.0).abs() < 1e-3, "{}", sky.fog_end);
    }

    #[test]
    fn colours_lerp_within_the_current_section() {
        let mut second = sky_keyframe(12, 250, 1.0);
        second.section = 1;
        let a = atmosphere(&[24, 48], vec![sky_keyframe(12, 50, 0.5), second], ClockTime::default());
        // Section 1's noon is 1440 s into its 48-minute day, and it has one keyframe.
        let sky = at(&a, at_seconds(1, 1440.0)).unwrap();
        assert!((sky.horizon[0][0] - 250.0 / 255.0).abs() < 1e-5);
        assert!((at(&a, at_seconds(0, 0.0)).unwrap().horizon[0][0] - 50.0 / 255.0).abs() < 1e-5);
    }

    #[test]
    fn a_stamp_is_scaled_by_its_own_sections_day_in_integers() {
        let a = atmosphere(&[15, 40], Vec::new(), ClockTime::default());
        // Mission 01's start: 01:30 of a 900-second day is 56 s in, not 56.25.
        assert_eq!(stamp_seconds(&a, 0, 1, 30), 56);
        assert_eq!(stamp_seconds(&a, 1, 12, 0), 1200);
        assert_eq!(cycle_seconds(&a), 900 + 2400);
    }

    #[test]
    fn the_clock_starts_at_the_files_closing_time_and_plays_the_sections_in_turn() {
        let mut start = ClockTime::of(1, 30);
        start.0[0] = 1;
        let a = atmosphere(&[15, 15], Vec::new(), start);
        assert_eq!(start_position(&a), at_seconds(1, 56.0));
        assert_eq!(position(&a, 0.0), at_seconds(1, 56.0));
        assert_eq!(position(&a, 843.0), at_seconds(1, 899.0), "section 1 runs out");
        assert_eq!(position(&a, 845.0), at_seconds(0, 1.0), "then section 0 plays again");
        assert_eq!(position(&a, 845.0 + 900.0), at_seconds(1, 1.0));
        // Forward only, wrapping round the cycle.
        assert_eq!(between(&a, at_seconds(1, 100.0), at_seconds(0, 50.0)), 850.0);
        assert_eq!(between(&a, at_seconds(0, 50.0), at_seconds(1, 100.0)), 950.0);
    }

    #[test]
    fn the_opcode_says_what_starts_and_stops() {
        assert_eq!(event_of(0), Some((true, Kind::Sun)));
        assert_eq!(event_of(1), Some((false, Kind::Sun)));
        assert_eq!(event_of(4), Some((false, Kind::Rain)));
        assert_eq!(event_of(8), Some((true, Kind::Lightning)));
        assert_eq!((event_of(2), event_of(7)), (None, None));
        let a = day(vec![keyframe(0, 12, 0, 7, ""), keyframe(0, 6, 0, 3, ""), keyframe(0, 1, 0, 0, "sun")]);
        let e = events(&a);
        assert_eq!(e.len(), 2, "opcode 7 does nothing");
        assert_eq!((e[0].kind, e[0].position), (Kind::Sun, at_seconds(0, 60.0)), "in time order");
    }

    /// Mission 01's day: the sun from 00:30 to 14:30 and the moon from 15:30 to 23:30 of a
    /// 15-minute day, starting at 01:30.
    fn mission_01() -> Atmosphere {
        atmosphere(
            &[15],
            vec![
                keyframe(0, 0, 30, 0, "sun"),
                keyframe(0, 14, 30, 1, "sun"),
                keyframe(0, 15, 30, 0, "moon"),
                keyframe(0, 23, 30, 1, "moon"),
                keyframe(0, 24, 0, 7, ""),
            ],
            ClockTime::of(1, 30),
        )
    }

    #[test]
    fn a_body_is_up_from_its_start_to_the_first_stop_after_it() {
        let a = mission_01();
        let b = bodies(&a);
        assert_eq!(b[0], (Body::Sun, at_seconds(0, 18.0), 525.0), "{b:?}");
        assert_eq!(b[1], (Body::Moon, at_seconds(0, 581.0), 300.0));
        // The clock opens 56 s into the day.
        assert_eq!(bodies_up(&a, 0.0), vec![Body::Sun], "the mission opens with the sun up");
        assert_eq!(bodies_up(&a, 542.0 - 56.0), vec![Body::Sun]);
        assert!(bodies_up(&a, 543.0 - 56.0).is_empty(), "set at its stop");
        assert_eq!(bodies_up(&a, 600.0 - 56.0), vec![Body::Moon]);
        assert!(bodies_up(&a, 900.0 + 10.0 - 56.0).is_empty(), "before the next sunrise");
        // A cycle later the sun is up again.
        assert_eq!(bodies_up(&a, 900.0), vec![Body::Sun]);
    }

    #[test]
    fn a_body_stamped_after_the_start_waits_for_the_clock_and_then_outlasts_the_cycle() {
        // A 24-minute day starting at 10:00 (600 s), with suns started at 00:00 and 22:00;
        // the second finds no stop before the cycle's end and keeps the first's 1200 s.
        let a = atmosphere(
            &[24],
            vec![
                keyframe(0, 0, 0, 0, "sun"),
                keyframe(0, 20, 0, 1, "sun"),
                keyframe(0, 22, 0, 0, "sun"),
                keyframe(0, 24, 0, 1, "sun"),
            ],
            ClockTime::of(10, 0),
        );
        assert_eq!(bodies(&a)[1], (Body::Sun, at_seconds(0, 1320.0), 1200.0));
        assert_eq!(bodies_up(&a, 0.0), vec![Body::Sun], "only the start due by 10:00 has fired");
        assert!(bodies_up(&a, 1300.0 - 600.0).is_empty(), "between 20:00 and 22:00");
        assert_eq!(bodies_up(&a, 1320.0 - 600.0), vec![Body::Sun]);
        // Into the next cycle both are up: the first from 00:00, the second still going.
        assert_eq!(bodies_up(&a, 1440.0 + 60.0 - 600.0), vec![Body::Sun, Body::Sun]);
    }

    #[test]
    fn a_lifetime_never_wraps_back_to_section_0_and_a_stop_at_the_cycles_end_does_not_count() {
        let a = atmosphere(
            &[24, 24],
            vec![
                keyframe(0, 1, 0, 1, "sun"),
                keyframe(0, 20, 0, 0, "sun"),
                keyframe(1, 2, 0, 1, "sun"),
                keyframe(1, 22, 0, 0, "sun"),
                keyframe(1, 24, 0, 1, "sun"),
            ],
            ClockTime::default(),
        );
        // From section 0's 20:00 (1200 s) on through its end to section 1's 02:00 (120 s).
        assert_eq!(lifetime(&a, at_seconds(0, 1200.0)), Some(240.0 + 120.0));
        // Section 1's 22:00 finds only the 24:00 stop, on the cycle's end.
        assert_eq!(lifetime(&a, at_seconds(1, 1320.0)), None);
        let b = bodies(&a);
        assert_eq!(b[1].2, 360.0, "the block keeps what the previous search left");
    }

    /// C01 M01's sky, and C05 M02's but for its 09:45 start: five keyframes on a 24-hour day,
    /// the sun started at 00:00 and 22:00 and stopped at 20:00 and 24:00. The game scales a
    /// stamp in 32 bits (`Terrain.dll:0x1006d545`), so the last four wrap; at the first takt the
    /// clock runs from 00:00 to 09:55 and fires the first start, its stop and the second start,
    /// and the sun up through the prologue's briefing is the second, low and setting, where
    /// the stamps taken whole would have the first at the top of its arc.
    #[test]
    fn a_24_hour_days_stamps_wrap_as_the_games_32_bit_product_does() {
        let a = atmosphere(
            &[24 * 60],
            vec![
                keyframe(0, 0, 0, 0, "sun"),
                keyframe(0, 20, 0, 1, "sun"),
                keyframe(0, 21, 0, 7, "sun"),
                keyframe(0, 22, 0, 0, "sun"),
                keyframe(0, 24, 0, 1, "sun"),
            ],
            ClockTime::of(9, 55),
        );
        // 72000 × 86400 is 6 220 800 000, which leaves 1 925 832 704 in 32 bits: 22289 s.
        let stamps: Vec<u64> = a.keyframes.iter().map(|k| keyframe_seconds(&a, k)).collect();
        assert_eq!(stamps, [0, 22289, 25889, 29489, 36689]);
        // Below 13:48:30 nothing wraps, the clock's start among them.
        assert_eq!(stamp_seconds(&a, 0, 13, 48), 13 * 3600 + 48 * 60);
        assert_eq!(start_position(&a), at_seconds(0, 35700.0));
        // The first sun is given 22289 s and the second the two hours to the 24:00 stop,
        // which now lies inside the day and counts.
        assert_eq!(
            bodies(&a),
            vec![(Body::Sun, at_seconds(0, 0.0), 22289.0), (Body::Sun, at_seconds(0, 29489.0), 7200.0)]
        );
        // 73.5 s into the briefing the second sun is 6284.5 s into its 7200, 8° up.
        let aloft = bodies_aloft(&a, 73.5);
        assert_eq!(aloft.len(), 1, "{aloft:?}");
        assert!((aloft[0].1 - 6284.5 / 7200.0).abs() < 1e-5, "{aloft:?}");
        let height = Body::Sun.direction(aloft[0].1).z.asin().to_degrees();
        assert!((height - 8.2).abs() < 0.1, "{height}");
        // It sets at the 24:00 stop, 989 s after the clock opens.
        assert!(bodies_aloft(&a, 988.0).len() == 1 && bodies_aloft(&a, 990.0).is_empty());
    }

    #[test]
    fn a_name_other_than_sun_is_the_moon() {
        assert_eq!(Body::named("sun"), Body::Sun);
        assert_eq!(Body::named("moon"), Body::Moon);
        assert_eq!(Body::named("Sun"), Body::Moon);
    }

    /// `CSun` turns `(cos θ, 0, −sin θ)` through `Rz(A)·Rx(B)` with θ running from −0.1π
    /// to 1.1π across the body's lifetime, and hands the result to the light manager as
    /// the first light's direction and its negation as the second's
    /// (`Terrain.dll:0x1007ed40`, `0x1007ee2a`, `0x1007eea8`).
    #[test]
    fn a_body_travels_an_arc_and_stands_at_its_constant_angles_halfway() {
        for (body, top) in [(Body::Sun, SUN_DIRECTION), (Body::Moon, MOON_DIRECTION)] {
            let mid = body.direction(0.5);
            assert!((mid - top).length() < 1e-5, "{body:?} {mid:?} against {top:?}");
            for p in [0.0, 0.25, 0.5, 0.75, 1.0] {
                assert!((body.direction(p).length() - 1.0).abs() < 1e-5, "unit at {p}");
            }
            // It rises from below one horizon and sets below the other.
            assert!(body.direction(0.0).z < 0.0 && body.direction(1.0).z < 0.0);
            assert!(body.direction(0.25).z > 0.0 && body.direction(0.75).z > 0.0);
            // Rise and set are mirror images about the top of the arc.
            let (rise, set) = (body.direction(0.2), body.direction(0.8));
            assert!((rise.z - set.z).abs() < 1e-5, "{rise:?} {set:?}");
            // The height is cos(tilt) × sin θ, so the top of the arc is cos(tilt).
            assert!((mid.z - body.angles().1.cos()).abs() < 1e-6);
        }
        // The sun's zenith is exactly the top edge of the flare's second gate, and the
        // moon's 0.39 of the way up it; away from the top the sun's flare fades.
        assert_eq!(flare_height_gate(Body::Sun.direction(0.5).z), 1.0);
        assert!(flare_height_gate(Body::Sun.direction(0.15).z) < 1.0);
        assert_eq!(flare_height_gate(Body::Sun.direction(0.0).z), 0.0);
    }

    #[test]
    fn a_body_carries_how_far_through_its_lifetime_it_is() {
        let a = mission_01();
        // The sun is up 525 s from 18 s into the day, and the clock opens 56 s in.
        let aloft = |t: f64| bodies_aloft(&a, t);
        assert_eq!(aloft(0.0).len(), 1);
        assert!((aloft(0.0)[0].1 - 38.0 / 525.0).abs() < 1e-6, "{:?}", aloft(0.0));
        assert!((aloft(262.5 - 38.0)[0].1 - 0.5).abs() < 1e-6, "halfway, at its zenith");
        assert!(aloft(524.0 - 38.0)[0].1 < 1.0);
        assert!(aloft(525.0 - 38.0).is_empty(), "down at its stop");
        // The moon runs its own arc over its own 300 s.
        assert_eq!(aloft(600.0 - 56.0)[0].0, Body::Moon);
    }

    #[test]
    fn a_face_on_the_suns_ray_takes_the_flare_and_its_lift_away() {
        let mut sky = at(&day(vec![sky_keyframe(0, 0, 1.0)]), at_seconds(0, 0.0)).unwrap();
        sky.sun_light = [0.5, 0.2, 0.0];
        sky.second_light = [0.3, 0.3, 0.4];
        sky.sun_boost = 1.0;
        let clear = sky.seen_along(0.0, Some(SUN_DIRECTION), SUN_DIRECTION, false, true);
        assert!(clear.flare);
        assert!((clear.lights[0][0] - 2.5).abs() < 1e-4, "{:?}", clear.lights);
        let stopped = sky.seen_along(0.0, Some(SUN_DIRECTION), SUN_DIRECTION, false, false);
        assert!(!stopped.flare);
        assert_eq!(stopped.lights, [[0.5, 0.2, 0.0], [0.3, 0.3, 0.4]], "the plain colours");
    }

    #[test]
    fn a_bodys_corners_carry_slot_17_alpha_and_all() {
        let mut sky = at(&day(vec![sky_keyframe(0, 0, 1.0)]), at_seconds(0, 0.0)).unwrap();
        // C00 M01's sun at 00:30: an orange at 50 of 255.
        sky.body_tint = [1.0, 40.0 / 255.0, 0.0];
        sky.sun_boost = 50.0 / 255.0;
        assert_eq!(body_colour(&sky, false), [1.0, 40.0 / 255.0, 0.0, 50.0 / 255.0]);
        // The infrared's filter takes the colour and keeps the alpha: 7 x 0.33 x 295 = 681, held.
        assert_eq!(body_colour(&sky, true), [0.0, 1.0, 0.0, 50.0 / 255.0]);
    }

    #[test]
    fn the_suns_ray_reaches_half_the_cameras_far_plane() {
        let eye = Vec3::new(100.0, 200.0, 30.0);
        // A unit's own camera's far is 1000: the line stops 500 along, not past the map.
        let (from, to) = sun_ray(eye, SUN_DIRECTION, 1000.0);
        assert!((from - (eye + SUN_DIRECTION * 0.5)).length() < 1e-4, "half a metre out: {from}");
        assert!((to.distance(eye) - 500.0).abs() < 1e-3, "{}", to.distance(eye));
        assert!((to - eye).normalize().dot(SUN_DIRECTION) > 0.9999, "towards the body");
        // The outer, the command and the briefing cameras' 700: 350.
        let (_, to) = sun_ray(eye, MOON_DIRECTION, 700.0);
        assert!((to.distance(eye) - 350.0).abs() < 1e-3);
    }

    #[test]
    fn the_flare_gates_lift_the_main_light_up_to_five_times() {
        let mut sky = at(&day(vec![sky_keyframe(0, 0, 1.0)]), at_seconds(0, 0.0)).unwrap();
        sky.sun_light = [0.5, 0.2, 0.0];
        sky.second_light = [0.3, 0.3, 0.4];
        sky.sun_boost = 1.0;
        // On the view axis the sun, on the top edge of the height ramp, lights at 5×.
        let [main, second] = sun_lights(&sky, SUN_DIRECTION, SUN_DIRECTION);
        assert!((main[0] - 2.5).abs() < 1e-4 && (main[1] - 1.0).abs() < 1e-4, "{main:?}");
        assert_eq!(second, [0.3, 0.3, 0.4], "the second light is slot 21, unlifted");
        // The moon's height gives 0.39 of the lift.
        assert!((flare_height_gate(MOON_DIRECTION.z) - 0.390).abs() < 1e-3);
        assert_eq!(flare_height_gate(SUN_DIRECTION.z), 1.0);
        // Past 15° off the axis the light is its colour.
        assert_eq!(sun_lights(&sky, SUN_DIRECTION, Vec3::Y)[0], [0.5, 0.2, 0.0]);
        // Halfway along the cosine the gate is a half, and squared a quarter of the lift.
        let edge = FLARE_CONE_DEGREES.to_radians().cos();
        let half = ((1.0 + edge) / 2.0).acos() + 30f32.to_radians();
        let view = Vec3::new(half.sin(), 0.0, half.cos());
        assert!((flare_view_gate(view, SUN_DIRECTION) - 0.5).abs() < 1e-3);
        let lifted = sun_lights(&sky, SUN_DIRECTION, view)[0];
        assert!((lifted[0] - 0.5 * (1.0 + 4.0 * 0.25)).abs() < 5e-3, "{lifted:?}");
        sky.sun_boost = 0.0;
        assert_eq!(
            sun_lights(&sky, SUN_DIRECTION, SUN_DIRECTION)[0],
            [0.5, 0.2, 0.0],
            "slot 17's alpha scales it"
        );
    }

    /// The sun's draw calls it day while the length of its light's colour is over 1.1, the float
    /// at `Terrain.dll:0x1009bb48`, and not its brightest channel.
    #[test]
    fn it_is_day_once_the_suns_light_is_longer_than_1_1() {
        let mut sky = at(&day(vec![sky_keyframe(0, 0, 1.0)]), at_seconds(0, 0.0)).unwrap();
        sky.sun_light = [1.1, 0.0, 0.0];
        assert!(!sky.by_day(), "1.1 itself is night");
        sky.sun_light = [0.9, 0.6, 0.3];
        assert!(sky.by_day(), "1.12 long, no channel past 0.9");
        sky.sun_light = [0.9, 0.42, 0.18];
        assert!(!sky.by_day(), "Mission 04's at 02:40, 1.01");
    }

    /// With the camera's infrared on the sky's fog colour and every colour of its dome go
    /// through slot 5, each keeping its alpha, and the sun's flare and its lift of the main
    /// light are passed over.
    #[test]
    fn the_infrared_greens_the_fog_and_the_dome_and_passes_over_the_flare() {
        assert_eq!(
            (f32::from_bits(0x3ea8_f5c3), f32::from_bits(0x40e0_0000)),
            (INFRARED_SHARE, INFRARED_GAIN)
        );
        // C02 M04's horizon ahead, (107, 172, 25): 2.31 × 304 is past the byte.
        assert_eq!(infrared([107.0 / 255.0, 172.0 / 255.0, 25.0 / 255.0]), [0.0, 1.0, 0.0]);
        // A night's (10, 10, 30) is 2.31 × 50 = 115.5, 116 of green.
        assert_eq!(infrared([10.0 / 255.0, 10.0 / 255.0, 30.0 / 255.0]), [0.0, 116.0 / 255.0, 0.0]);
        // The sky's constant white becomes the 0xff00ff00 it is given outright (`0x100797a8`).
        assert_eq!((infrared([1.0; 3]), infrared([0.0; 3])), ([0.0, 1.0, 0.0], [0.0; 3]));

        let mut sky = at(&day(vec![sky_keyframe(0, 0, 1.0)]), at_seconds(0, 0.0)).unwrap();
        sky.horizon = [[0.1, 0.0, 0.02], [0.0, 0.1, 0.0], [0.0, 0.0, 0.1], [0.04, 0.04, 0.04]];
        sky.apex = [0.02, 0.02, 0.1];
        sky.apex_alpha = 0.25;
        sky.sun_light = [0.5, 0.2, 0.0];
        sky.second_light = [0.3, 0.3, 0.4];
        sky.sun_boost = 1.0;
        let plain = sky.seen(0.0, Some(SUN_DIRECTION), SUN_DIRECTION, false);
        assert_eq!(plain.fog, sky.fog_colour(0.0));
        assert_eq!(plain.dome, sky.dome_colours(plain.fog));
        assert!((plain.lights[0][0] - 2.5).abs() < 1e-4 && plain.flare, "{:?}", plain.lights);
        let seen = sky.seen(0.0, Some(SUN_DIRECTION), SUN_DIRECTION, true);
        // The fog: 26 + 0 + 5 of 255, 2.31 × 31 = 71.6, 72 of green.
        assert_eq!(seen.fog, [0.0, 72.0 / 255.0, 0.0]);
        assert_eq!(seen.dome.len(), plain.dome.len());
        for (i, (s, p)) in seen.dome.iter().zip(&plain.dome).enumerate() {
            assert_eq!((s[0], s[2], s[3]), (0.0, 0.0, p[3]), "vertex {i}: green alone, its alpha kept");
        }
        // The apex, (5, 5, 26) at alpha 0.25: 2.31 × 36 = 83.2.
        assert_eq!(seen.dome[0], [0.0, 83.0 / 255.0, 0.0, 0.25]);
        // The rim is the fog colour as the filter left it, not filtered a second time.
        assert_eq!(*seen.dome.last().unwrap(), [0.0, 72.0 / 255.0, 0.0, 1.0]);
        // The sun on the view axis lifts nothing, and the lights keep their own colours.
        assert_eq!(seen.lights, [[0.5, 0.2, 0.0], [0.3, 0.3, 0.4]]);
        assert!(!seen.flare);
        // No body up: no lights and no flare either way.
        assert_eq!(sky.seen(0.0, None, Vec3::Y, false).lights, [[0.0; 3]; 2]);
        assert!(!sky.seen(0.0, None, Vec3::Y, false).flare);
    }

    #[test]
    fn the_sky_carries_the_suns_seven_values() {
        let mut k = sky_keyframe(0, 0, 1.0);
        k.slots[SUN_LIGHT_SLOT] = [0, 40, 255, 255];
        k.slots[SUN_BOOST_SLOT] = [0, 0, 255, 51];
        k.slots[SUN_SECOND_LIGHT_SLOT] = [115, 80, 80, 255];
        k.intensity[LIGHT_FLOAT] = 0.2;
        let sky = at(&day(vec![k]), at_seconds(0, 0.0)).unwrap();
        assert!(
            (sky.sun_light[0] - 0.2).abs() < 1e-6 && (sky.sun_light[1] - 0.2 * 40.0 / 255.0).abs() < 1e-6
        );
        assert!((sky.sun_boost - 0.2).abs() < 1e-6);
        assert!((sky.second_light[2] - 115.0 / 255.0).abs() < 1e-6, "stored BGRA");
    }

    #[test]
    fn the_fog_colour_is_the_horizon_ahead() {
        let mut sky = at(&day(vec![sky_keyframe(6, 100, 0.5)]), at_seconds(0, 360.0)).unwrap();
        sky.horizon = [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0], [1.0, 1.0, 1.0]];
        assert_eq!(sky.fog_colour(0.0), [1.0, 0.0, 0.0], "north");
        assert_eq!(sky.fog_colour(PI / 2.0), [0.0, 1.0, 0.0], "east");
        assert_eq!(sky.fog_colour(PI / 4.0), [0.5, 0.5, 0.0]);
    }

    #[test]
    fn the_cap_is_cut_from_a_34142_sphere_and_its_rim_lies_at_eye_height() {
        assert!((DOME_RADIUS - 34_142.1).abs() < 0.5, "{DOME_RADIUS}");
        let dome = dome();
        assert_eq!(dome.len(), DOME_RINGS * DOME_SEGMENTS + 1);
        assert!((dome[0].z - DOME_HEIGHT).abs() < 1e-3, "the apex is at the dome's height");
        let rim = *dome.last().expect("a rim vertex");
        assert!(rim.z.abs() < 1e-2, "the rim is at eye height: {rim}");
        assert!((rim.length() - 24_142.1).abs() < 1.0, "24142 out: {}", rim.length());
    }

    #[test]
    fn a_layer_is_the_cap_seen_from_above_and_each_layer_has_its_own_scale() {
        let dome = dome();
        // Straight down on to the horizontal plane, in radii: only x and y reach it.
        for v in &dome {
            let [u, w] = layer_uv(*v, 1.0);
            assert!((u - v.x / DOME_RADIUS).abs() < 1e-6 && (w - v.y / DOME_RADIUS).abs() < 1e-6);
        }
        assert_eq!(layer_uv(dome[0], CLOUD_UV_SCALE), [0.0, 0.0], "the apex is the middle of every set");
        // The three scales are 1, 3 and 15, so the clouds tile three times over the cap
        // and the stars fifteen.
        assert_eq!([NEBULA_UV_SCALE, CLOUD_UV_SCALE, STARS_UV_SCALE], [1.0, 3.0, 15.0]);
    }

    /// C01 M01's briefing at 73.5 s: the recording's nebula stands where the cap's coordinates
    /// put it with 0.258 added to both, the clock 77.4 s in -- 3.9 s of loading before the
    /// camera's first frame -- and at 35 s with 0.130 (docs/10-sky.md, "The layers drift").
    #[test]
    fn the_layers_slide_a_tile_each_period_and_start_again() {
        assert_eq!(layer_drift(0.0, NEBULA_DRIFT_MS), 0.0);
        assert!((layer_drift(77_400.0, NEBULA_DRIFT_MS) - 0.258).abs() < 1e-3);
        assert!((layer_drift(39_000.0, NEBULA_DRIFT_MS) - 0.130).abs() < 1e-3);
        // A whole period is a whole tile, which wraps to where it began.
        assert!((layer_drift(300_000.0 + 15_000.0, NEBULA_DRIFT_MS) - 0.05).abs() < 1e-6);
        assert!((layer_drift(25_000.0, CLOUD_DRIFT_MS) - 0.5).abs() < 1e-6);
        assert!((layer_drift(125_000.0, STARS_DRIFT_MS) - 0.25).abs() < 1e-6);
    }

    #[test]
    fn the_domes_alpha_is_the_keyframes_own_and_the_rim_is_drawn_solid() {
        let mut k = sky_keyframe(6, 100, 0.5);
        k.slots[APEX_SLOT] = [0, 0, 0, 0];
        k.slots[RING2_SLOTS[0]] = [0, 0, 0, 64];
        let sky = at(&day(vec![k]), at_seconds(0, 360.0)).unwrap();
        assert_eq!(sky.apex_alpha, 0.0, "clear overhead, so the nebula shows through");
        let colours = sky.dome_colours([1.0, 0.0, 0.0]);
        assert_eq!(colours.len(), DOME_RINGS * DOME_SEGMENTS + 1);
        assert_eq!(colours[0][3], 0.0, "the apex");
        assert_eq!(colours[1][3], 0.0, "ring 1 takes the apex's");
        assert!((colours[1 + DOME_SEGMENTS][3] - 64.0 / 255.0).abs() < 1e-6, "ring 2 its own");
        assert_eq!(colours.last().expect("the rim")[3], 1.0, "the rim, from the fog, is solid");
    }

    #[test]
    fn the_flare_chain_is_twelve_sprites_from_past_the_body_to_the_far_side() {
        assert_eq!(FLARE_ELEMENTS.len(), 12);
        let places: Vec<f32> = FLARE_ELEMENTS.iter().map(|g| g.at).collect();
        assert!(places.windows(2).all(|w| w[0] > w[1]), "they run in order: {places:?}");
        assert!(places[0] > 1.0, "the first is past the body");
        assert!(*places.last().expect("a tail") < -1.0, "the last is out the far side");
        // Both flare slots are used, and the largest ghost is an eighth of the screen.
        assert!(
            FLARE_ELEMENTS.iter().any(|g| g.texture == 0) && FLARE_ELEMENTS.iter().any(|g| g.texture == 1)
        );
        let largest = FLARE_ELEMENTS.iter().map(|g| g.size).fold(0.0_f32, f32::max);
        assert!((FLARE_SCALE * largest - 0.25).abs() < 1e-6, "{largest}");
    }

    #[test]
    fn the_second_gate_is_full_only_at_the_top_of_the_suns_arc_and_shut_for_a_low_body() {
        // The sun reaches cos 30 exactly at the top of its arc, which is the gate's top
        // edge; the moon's 50-degree tilt never gets there.
        assert!((flare_height_gate(SUN_DIRECTION.z) - 1.0).abs() < 1e-6);
        assert!((flare_height_gate(MOON_DIRECTION.z) - 0.39).abs() < 0.01, "the moon flares at 0.39");
        assert_eq!(flare_height_gate(0.4), 0.0, "a body below 60 degrees off the vertical has none");
    }

    #[test]
    #[ignore = "needs the game install"]
    fn mission_01s_sky_opens_at_01_30_with_the_sun_up() {
        use parkan_formats::gamedir;
        let game = gamedir::find(None).expect("a Parkan install: set PARKAN_DIR");
        let dir = gamedir::resolve(&game, gamedir::MISSION_01).unwrap();
        let a = parkan_formats::sky::parse(&std::fs::read(dir.join("sky.ske")).unwrap(), "sky.ske").unwrap();
        // docs/10-sky.md: 01:30 of a 900-second day is 56 s in; the sun is given 525 s from
        // 00:30 and the moon 300 from 15:30.
        assert_eq!(position(&a, 0.0), at_seconds(0, 56.0));
        let b = bodies(&a);
        assert_eq!(
            b.iter().map(|&(body, _, life)| (body, life)).collect::<Vec<_>>(),
            [(Body::Sun, 525.0), (Body::Moon, 300.0)]
        );
        assert_eq!(bodies_up(&a, 0.0), vec![Body::Sun]);
        // The sky at the start is the 01:30 keyframe's: slot 19 × 0.7, slot 21 and slot 17.
        let sky = at(&a, position(&a, 0.0)).unwrap();
        assert!((sky.sun_light[0] - 0.7).abs() < 1e-5, "{:?}", sky.sun_light);
        assert!((sky.second_light[2] - 160.0 / 255.0).abs() < 1e-5, "{:?}", sky.second_light);
        assert!((sky.sun_boost - 75.0 / 255.0).abs() < 1e-5);
        assert!((sky.fog_end - 525.0).abs() < 1e-3);
    }

    #[test]
    #[ignore = "needs the game install"]
    fn every_mission_opens_with_the_sun_up() {
        fn skies(dir: &std::path::Path, out: &mut Vec<std::path::PathBuf>) {
            for entry in std::fs::read_dir(dir).unwrap().flatten() {
                let path = entry.path();
                if path.is_dir() {
                    skies(&path, out);
                } else if path.file_name().is_some_and(|n| n.eq_ignore_ascii_case("sky.ske")) {
                    out.push(path);
                }
            }
        }
        let game = parkan_formats::gamedir::find(None).expect("a Parkan install: set PARKAN_DIR");
        let mut files = Vec::new();
        skies(&parkan_formats::gamedir::resolve(&game, "MISSIONS").unwrap(), &mut files);
        assert_eq!(files.len(), 29);
        // docs/10-sky.md, "Where the clock starts": every start is inside the sun's window.
        for f in &files {
            let a = parkan_formats::sky::parse(&std::fs::read(f).unwrap(), "sky.ske").unwrap();
            assert_eq!(bodies_up(&a, 0.0), vec![Body::Sun], "{}", f.display());
        }
    }

    /// The prologue's ground (docs/11, "What lights the prologue's ground"): of the 29 skies'
    /// 656 keyframes, the stamps whose 32-bit product differs from the product taken whole are
    /// the last four of each 24-hour sky's five, and none of the 27 other skies'. So C01 M01's
    /// sun at briefing time 73.5 s is its second, 8° up, and a flat face takes 1.3 × its height
    /// in red, under the scene colour's 0.33: the near ground is held at the floor, as the
    /// recording shows it.
    #[test]
    #[ignore = "needs the game install"]
    fn only_the_24_hour_skies_stamps_wrap_and_the_prologues_sun_is_low() {
        fn skies(dir: &std::path::Path, out: &mut Vec<std::path::PathBuf>) {
            for entry in std::fs::read_dir(dir).unwrap().flatten() {
                let path = entry.path();
                if path.is_dir() {
                    skies(&path, out);
                } else if path.file_name().is_some_and(|n| n.eq_ignore_ascii_case("sky.ske")) {
                    out.push(path);
                }
            }
        }
        let game = parkan_formats::gamedir::find(None).expect("a Parkan install: set PARKAN_DIR");
        let mut files = Vec::new();
        skies(&parkan_formats::gamedir::resolve(&game, "MISSIONS").unwrap(), &mut files);
        let (mut frames, mut wrapped, mut skies_wrapping) = (0, 0, 0);
        for f in &files {
            let a = parkan_formats::sky::parse(&std::fs::read(f).unwrap(), "sky.ske").unwrap();
            let here = a
                .keyframes
                .iter()
                .filter(|k| {
                    let whole =
                        u64::from(k.hour * 3600 + k.minute * 60) * day_seconds(&a, k.section) / CLOCK_DAY;
                    keyframe_seconds(&a, k) != whole
                })
                .count();
            frames += a.keyframes.len();
            wrapped += here;
            if here > 0 {
                skies_wrapping += 1;
                assert_eq!(day_seconds(&a, 0), CLOCK_DAY, "{}", f.display());
            }
        }
        assert_eq!((files.len(), frames, wrapped, skies_wrapping), (29, 656, 8, 2));

        let dir =
            parkan_formats::gamedir::resolve(&game, "MISSIONS/CAMPAIGN/CAMPAIGN.01/Mission.01").unwrap();
        let a = parkan_formats::sky::parse(&std::fs::read(dir.join("sky.ske")).unwrap(), "sky.ske").unwrap();
        let aloft = bodies_aloft(&a, 73.5);
        assert_eq!(aloft.len(), 1, "{aloft:?}");
        let height = Body::Sun.direction(aloft[0].1).z;
        let sky = at(&a, position(&a, 73.5)).unwrap();
        assert!((sky.sun_light[0] - 1.3).abs() < 1e-5 && (sky.scene_colour[0] - 85.0 / 255.0).abs() < 1e-5);
        assert!(sky.sun_light[0] * height < sky.scene_colour[0], "{height}");
    }

    #[test]
    fn the_dome_is_a_cap_from_its_height_to_eye_level() {
        let v = dome();
        assert_eq!(v.len(), 1 + DOME_RINGS * DOME_SEGMENTS);
        assert_eq!(v[0].z, DOME_HEIGHT);
        let rim = v[v.len() - DOME_SEGMENTS];
        assert!(rim.z.abs() < 0.5 && (rim.length() - 24_142.1).abs() < 1.0, "{rim}");
        assert!(v[1].y > 0.0 && v[1].x.abs() < 1e-3, "segment 0 lies north");
        assert_eq!(dome_indices().len(), 3 * DOME_SEGMENTS * (2 * DOME_RINGS - 1));
    }
}
