//! How the AI moves a machine: the walker cuts a place and a speed into timed movement
//! points, and the Wizard follows them, writing the machine's velocity and spin. See
//! `docs/24-motion.md`, "How the AI drives a machine", and `docs/31-packages.md`, "How a
//! walk's speed is held".

use std::collections::VecDeque;

use glam::{Quat, Vec3};
use serde::{Deserialize, Serialize};

/// A point's flags: one nibble per axis of the machine's frame, x at bit 4, y at 8, z at
/// 12 (`Wizard.dll:0x10003750`); 3 zeroes that axis. A walker's points carry `0x3030`,
/// a flyer's none (`Behavior.dll:0x1003daab`); a hold carries `0x3331`.
pub const GROUND_POINT: u32 = 0x3030;
pub const HOLD_POINT: u32 = 0x3331;
/// A stop: half the last point's velocity on, at rest, a second later
/// (`Behavior.dll:0x1003d7f0`).
pub const STOP_AFTER_MS: f64 = 1000.0;
/// `MWalker::SetTarget`'s holds (`Behavior.dll:0x1003be4f`): `Movement_SpeedPercent`,
/// `Movement_MaxSpeed`, `Movement_MinSpeedPercent`, and the slowest walk.
pub const MOVEMENT_SPEED_PERCENT: f32 = 1.0;
pub const MOVEMENT_MAX_SPEED: f32 = 600.0;
pub const MOVEMENT_MIN_SPEED_PERCENT: f32 = 1.0;
pub const MIN_WALK_SPEED: f32 = 2.0;

/// The speed the walker takes a request at: no more than the unit's top × the speed
/// percent × the difficulty's `Speed_MaximumFactor` and 600, no less than its second
/// figure × the minimum percent and 2 m/s.
pub fn walk_speed(requested: f32, top: f32, low: f32, maximum_factor: f32) -> f32 {
    requested
        .min(top * MOVEMENT_SPEED_PERCENT * maximum_factor)
        .min(MOVEMENT_MAX_SPEED)
        .max(low * MOVEMENT_MIN_SPEED_PERCENT)
        .max(MIN_WALK_SPEED)
}

/// A movement point: where to be, how fast, facing which way, when, and its flags.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Point {
    pub position: Vec3,
    /// In the world.
    pub velocity: Vec3,
    /// The way the machine is to face on arriving, the record's `+0x18`: the walker writes the
    /// point's velocity there, or the leg's direction for a point at rest
    /// (`Behavior.dll:0x1003a81a`-`0x1003a848`), and a stop keeps its last point's
    /// (`0x1003d839`).
    pub heading: Vec3,
    pub time_ms: f64,
    pub flags: u32,
}

/// What the Wizard writes to the machine this takt.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Drive {
    /// In the world, through the point's flags once turned into the machine's frame.
    pub velocity: Vec3,
    /// The heading, as a yaw, the machine turns toward; none holds it.
    pub heading: Option<f32>,
    /// The spin about z it writes into `IControl` slot 4 (`+0x1d4`): a fraction of the live yaw
    /// rate, [`spin_toward`] the heading. Every state step until the next takt turns the hull by
    /// it × the live rate × that step's own length (`Control.dll:0x10014b56`).
    pub spin: f32,
    pub flags: u32,
    /// How the machine stood posed as the takt saw it, its lean with it, whose frame the velocity
    /// is written in (`+0x1b0`, `0x10001dc0`).
    pub turn: Quat,
}

impl Drive {
    pub const HOLD: Drive =
        Drive { velocity: Vec3::ZERO, heading: None, spin: 0.0, flags: HOLD_POINT, turn: Quat::IDENTITY };

    /// The velocity in the machine's frame as the takt saw it, through the flags
    /// (`Wizard.dll:0x10003750`): a nibble of 1 keeps the axis from going negative, 2
    /// from going positive, 3 zeroes it, and 5 or 6 set it to ± `top` on that axis.
    pub fn in_frame(&self, top: [f32; 3]) -> [f32; 3] {
        let mut local = (self.turn.inverse() * self.velocity).to_array();
        for (axis, value) in local.iter_mut().enumerate() {
            match (self.flags >> (4 * (axis + 1))) & 0xF {
                1 => *value = value.max(0.0),
                2 => *value = value.min(0.0),
                3 => *value = 0.0,
                5 => *value = top[axis],
                6 => *value = -top[axis],
                _ => {}
            }
        }
        local
    }
}

/// A cubic from one point to the next (`Wizard.dll:0x10002c80`), and the heading curve beside
/// it.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
struct Segment {
    from: Vec3,
    from_velocity: Vec3,
    /// The hull's forward axis as the segment starts: the matrix's second column
    /// (`0x10002cd6`-`0x10002d15`, into `+0xd4`).
    facing: Vec3,
    to: Point,
    start_ms: f64,
}

impl Segment {
    /// The segment's time and the time gone at `t_ms`, in seconds. Neither sample is held to the
    /// segment (`0x100031c3`-`0x1000326c`, `0x100033dc`-`0x100034a2`): the takt keeps a segment
    /// only while its end is at least a frame on (`0x10001de3`-`0x10001ded`), so a sample runs
    /// past the end only on the first takt of a segment shorter than the frame, and there it
    /// runs on along the cubic (docs/24, "The heading curve").
    fn times(&self, t_ms: f64) -> (f32, f32) {
        (((self.to.time_ms - self.start_ms) / 1000.0) as f32, ((t_ms - self.start_ms) / 1000.0) as f32)
    }

    /// The way to face at `t_ms` (`0x100031a0`, from `0x1000335d`): with flag bit 0 a straight
    /// blend from the hull's forward axis to the point's heading by the share of the segment
    /// gone; otherwise the tangent of the heading curve (`0x10003d80`, built at `0x10003171`),
    /// the cubic from the machine's position to the point's that leaves along the forward axis
    /// and arrives along the point's heading over the segment's time: the same fit as the
    /// position's, with the two headings for its end velocities.
    fn facing_at(&self, t_ms: f64) -> Vec3 {
        let (span, t) = self.times(t_ms);
        let (h0, h1) = (self.facing, self.to.heading);
        if self.to.flags & 1 != 0 {
            let u = if span > 0.0 { t / span } else { 1.0 };
            return h0 * (1.0 - u) + h1 * u;
        }
        // `0x10003de4`: a segment of 0.1 ms or less keeps the forward axis.
        if span <= 1e-4 {
            return h0;
        }
        let d = self.to.position - self.from - h0 * span;
        let e = (h1 - h0) * span;
        let c2 = (d * 3.0 - e) / (span * span);
        let c3 = (e - d * 2.0) / (span * span * span);
        h0 + c2 * (2.0 * t) + c3 * (3.0 * t * t)
    }

    /// Position and velocity at `t_ms`: a Hermite cubic over the segment's time (`0x10002f3e`-
    /// `0x10003145`), and for a segment of 0.1 ms or less the straight line on at the velocity
    /// it starts with, its two upper terms left at 0 (`0x10002fee`).
    fn at(&self, t_ms: f64) -> (Vec3, Vec3) {
        let (span, t) = self.times(t_ms);
        if span <= 1e-4 {
            return (self.from + self.from_velocity * t, self.from_velocity);
        }
        let u = t / span;
        let (p0, p1) = (self.from, self.to.position);
        let (m0, m1) = (self.from_velocity * span, self.to.velocity * span);
        let (u2, u3) = (u * u, u * u * u);
        let position = p0 * (2.0 * u3 - 3.0 * u2 + 1.0)
            + m0 * (u3 - 2.0 * u2 + u)
            + p1 * (-2.0 * u3 + 3.0 * u2)
            + m1 * (u3 - u2);
        let slope = p0 * (6.0 * u2 - 6.0 * u)
            + m0 * (3.0 * u2 - 4.0 * u + 1.0)
            + p1 * (-6.0 * u2 + 6.0 * u)
            + m1 * (3.0 * u2 - 2.0 * u);
        (position, slope / span)
    }
}

/// The yaw facing along `v` in x and y, the placement's sense: facing `(−sin, cos)`.
pub fn yaw_along(v: Vec3) -> Option<f32> {
    (v.x * v.x + v.y * v.y > 1e-6).then(|| (-v.x).atan2(v.y))
}

/// The spin the Wizard writes to turn a hull at `yaw` toward `heading` (`Wizard.dll:0x100034c0`):
/// the signed angle between the two across the ground, over `dt` × the live yaw `rate`, held to
/// ±1, and with a rate under 0.001 its sign alone. Its `dt` is the length of the state step the
/// machine last began (property 101, `Control.dll:0x1000e1d4`, the control's `+0xf0`, which the
/// step stores at `0x100058ae` before it turns the hull), so a step as long as the one before
/// turns the hull by the whole angle and a longer one past it.
pub fn spin_toward(yaw: f32, heading: f32, dt: f32, rate: f32) -> f32 {
    let angle =
        (heading - yaw + std::f32::consts::PI).rem_euclid(std::f32::consts::TAU) - std::f32::consts::PI;
    if angle == 0.0 {
        return 0.0;
    }
    if rate < 0.001 {
        return angle.signum();
    }
    (angle / (dt * rate)).clamp(-1.0, 1.0)
}

/// The points a machine follows, and the segment it is on.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Wizard {
    /// The points held, the one being run to at their head until its time has passed
    /// (`Wizard.dll:0x10002d69`).
    points: VecDeque<Point>,
    /// The stop, which stands until points are given or it is cleared (`+0xb8`).
    stop: Option<Point>,
    segment: Option<Segment>,
    /// Whether the segment was cut short, its end set to now (`0x10001e70`).
    cut: bool,
    /// Whether the segment holds the machine where it is.
    holding: bool,
}

/// How long the machine holds at a time with nothing to follow, and how much longer it runs to a
/// stop already due (`0x10002e04`, `0x10002f1e`): points given meanwhile wait for it.
pub const HOLD_MS: f64 = 1000.0;
/// A stop this near the one standing leaves that one (`0x10001f1a`).
const SAME_STOP: f32 = 0.5;

impl Wizard {
    /// Slot 4: how many points it holds, the one it is running to among them.
    pub fn held(&self) -> usize {
        self.points.len()
    }

    /// The points held, the one being run to at their head.
    pub fn points(&self) -> impl Iterator<Item = &Point> {
        self.points.iter()
    }

    /// Slot 17: points appended to those held, and the stop dropped. The segment running, a
    /// hold's too, runs to its end first.
    pub fn give(&mut self, points: impl IntoIterator<Item = Point>) {
        let before = self.points.len();
        self.points.extend(points);
        if self.points.len() > before {
            self.stop = None;
        }
    }

    /// Slot 19: where to come to rest with no point left.
    pub fn stop_at(&mut self, stop: Point) {
        if self.stop.is_none_or(|s| s.position.distance(stop.position) > SAME_STOP) {
            self.stop = Some(stop);
        }
    }

    /// Slot 18: every point and the stop dropped, and the segment cut short.
    pub fn clear(&mut self) {
        self.points.clear();
        self.stop = None;
        self.cut = true;
    }

    /// The Wizard's takt (`Wizard.dll:0x10001d50`) for a machine posed at `position` and by `turn`
    /// at `now_ms`, turning at a live yaw `rate`: a new segment once the last is
    /// due within dt, from where the machine is and the velocity of the point it was running to.
    /// The velocity is the curve's at t + dt/2 and the heading the heading curve's at t + dt
    /// ([`Segment::facing_at`]), and the spin turns the hull toward that heading
    /// ([`spin_toward`]).
    ///
    /// Its dt, `dt_ms`, is not the frame's. The takt asks the control for property 101 × 0.001
    /// (`0x10001d8c`-`0x10001da0`), and property 101 is the control's `+0xf0`
    /// (`Control.dll:0x1000e1d4`): the length in ms of the state step the machine last began
    /// (`0x100053d1`, `0x100058ae`), 1 from the constructor (`0x10006d02`).
    ///
    /// The game's takt is handed its time in whole milliseconds, adds the frame rounded to a whole
    /// millisecond (`0x10001da6`-`0x10001de9`, through the `fistp` at `0x10001000`) and compares
    /// the two as integers with its points' times (`0x10001deb`, `0x10002dba`), so a segment it
    /// starts lasts at least 1 ms (`0x10002f3e`-`0x10002f5e`). Here `now_ms` is taken to the
    /// nearest whole millisecond: a clock that sums frames of 1000/60 ms stands a hair short of a
    /// point's time, 999.9999999999991 for 1000, and a segment of 10⁻¹² s, sampled a frame on,
    /// flings the heading and the velocity anywhere.
    pub fn takt(&mut self, now_ms: f64, position: Vec3, turn: Quat, dt_ms: f64, rate: f32) -> Drive {
        let now_ms = now_ms.round();
        // The hull's forward axis is the matrix's second column (`0x10002cd6`, `0x100034c0`).
        let forward = turn * Vec3::Y;
        if self.cut || self.segment.is_none_or(|s| s.to.time_ms < now_ms + dt_ms.round()) {
            self.next(now_ms, position, forward);
        }
        let segment = self.segment.expect("a segment was just begun");
        if self.holding {
            return Drive::HOLD;
        }
        let (_, velocity) = segment.at(now_ms + dt_ms / 2.0);
        let heading = yaw_along(segment.facing_at(now_ms + dt_ms));
        let faced = yaw_along(forward);
        let spin = match (heading, faced) {
            (Some(heading), Some(yaw)) => spin_toward(yaw, heading, (dt_ms / 1000.0) as f32, rate),
            _ => 0.0,
        };
        Drive { velocity, heading, spin, flags: segment.to.flags, turn }
    }

    /// The next segment (`0x10002c80`): to the first point whose time has not passed, the ones
    /// before it dropped; with none, to the stop, or a second of holding still.
    fn next(&mut self, now_ms: f64, position: Vec3, forward: Vec3) {
        let ended = self.segment.filter(|_| !self.cut).map(|s| s.to.time_ms);
        let from_velocity = self.segment.map_or(Vec3::ZERO, |s| s.to.velocity);
        self.cut = false;
        if self.points.front().is_some_and(|p| Some(p.time_ms) == ended) {
            self.points.pop_front();
        }
        while self.points.front().is_some_and(|p| p.time_ms <= now_ms) {
            self.points.pop_front();
        }
        let stop = self
            .stop
            .map(|s| Point { time_ms: if now_ms >= s.time_ms { now_ms + HOLD_MS } else { s.time_ms }, ..s });
        let to = self.points.front().copied().or(stop);
        self.holding = to.is_none();
        let to = to.unwrap_or(Point {
            position,
            velocity: Vec3::ZERO,
            heading: forward,
            time_ms: now_ms + HOLD_MS,
            flags: HOLD_POINT,
        });
        self.segment = Some(Segment { from: position, from_velocity, facing: forward, to, start_ms: now_ms });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A level hull facing along `v`.
    fn facing(v: Vec3) -> Quat {
        Quat::from_rotation_z(yaw_along(v).unwrap())
    }

    #[test]
    fn a_walk_is_held_between_two_metres_a_second_and_the_units_capped_top() {
        assert_eq!(walk_speed(80.0 * 14.0, 14.0, 0.6, 1.0), 14.0, "a figure of 80 walks at full speed");
        assert_eq!(walk_speed(14.0, 14.0, 0.6, 0.7), 14.0 * 0.7);
        assert_eq!(walk_speed(0.5, 14.0, 0.6, 1.0), 2.0);
        assert_eq!(walk_speed(1000.0, 900.0, 0.0, 1.0), 600.0);
    }

    #[test]
    fn a_walker_neither_side_slips_nor_climbs_and_a_hold_stops_every_axis() {
        let d = Drive {
            velocity: Vec3::new(3.0, 4.0, 5.0),
            heading: None,
            spin: 0.0,
            flags: GROUND_POINT,
            turn: Quat::IDENTITY,
        };
        let v = d.in_frame([1.0; 3]);
        assert_eq!(v, [0.0, 4.0, 0.0]);
        // Turned a quarter left, world +y is the machine's +x and world +x its −y.
        let v = Drive { flags: 0, turn: Quat::from_rotation_z(std::f32::consts::FRAC_PI_2), ..d }
            .in_frame([1.0; 3]);
        assert!((v[0] - 4.0).abs() < 1e-5 && (v[1] + 3.0).abs() < 1e-5 && v[2] == 5.0, "{v:?}");
        assert_eq!(
            Drive { flags: HOLD_POINT, turn: Quat::from_rotation_z(0.3), ..d }.in_frame([1.0; 3]),
            [0.0; 3]
        );
    }

    #[test]
    fn the_heading_curve_leaves_along_the_hull_and_arrives_along_the_points_heading() {
        use std::f32::consts::FRAC_PI_2;
        // A hull facing +x, a point 20 on up +y reached at 10 m/s in 2 s (`Wizard.dll:0x10003d80`,
        // built at `0x10003171`, sampled at `0x100033dc`).
        let to = Point {
            position: Vec3::new(0.0, 20.0, 0.0),
            velocity: Vec3::new(0.0, 10.0, 0.0),
            heading: Vec3::new(0.0, 10.0, 0.0),
            time_ms: 2000.0,
            flags: 0,
        };
        let seg = Segment { from: Vec3::ZERO, from_velocity: Vec3::ZERO, facing: Vec3::X, to, start_ms: 0.0 };
        let yaw = |t: f64| yaw_along(seg.facing_at(t)).unwrap();
        assert!((yaw(0.0) + FRAC_PI_2).abs() < 1e-5, "it starts along the hull: {}", yaw(0.0));
        assert!(yaw(2000.0).abs() < 1e-5, "and ends along the point's heading: {}", yaw(2000.0));
        // Between, it swings round toward the chord and keeps near it: the chord's pull grows as
        // 6 × its length ÷ the time, against a unit forward axis.
        assert!((-FRAC_PI_2..-0.1).contains(&yaw(100.0)), "turning at 0.1 s: {}", yaw(100.0));
        assert!(yaw(1000.0).abs() < 0.1, "along the chord half-way: {}", yaw(1000.0));
        // With flag bit 0 the heading is a straight blend of the two by the share gone.
        let blend = Segment { to: Point { flags: 1, ..to }, ..seg };
        assert_eq!(blend.facing_at(1000.0), Vec3::new(0.5, 5.0, 0.0));
        // The curve's velocity, which the stand-in took the heading from, starts at rest along
        // the chord; the heading curve does not.
        let mut w = Wizard::default();
        w.give([to]);
        let drive = w.takt(0.0, Vec3::ZERO, facing(Vec3::X), 1000.0 / 60.0, RATE);
        assert!(drive.heading.is_some_and(|h| h < -1.0), "the hull's way, not the chord's: {drive:?}");
    }

    #[test]
    fn a_segment_shorter_than_a_frame_is_sampled_past_its_end_along_its_cubics() {
        // The takt keeps a segment while its end is a frame on (`Wizard.dll:0x10001de3`), so only
        // a segment's first sample can pass its end, and only where its point is due within the
        // frame; there neither sample is held to the end (`0x100031c3`, `0x100033dc`).
        let (p1, h0, h1) = (Vec3::new(0.0, 0.2, 0.0), Vec3::X, Vec3::Y * 10.0);
        let to = Point { position: p1, velocity: h1, heading: h1, time_ms: 1010.0, flags: 0 };
        let seg = Segment { from: Vec3::ZERO, from_velocity: Vec3::ZERO, facing: h0, to, start_ms: 1000.0 };
        // The heading curve's tangent at t + dt, 33 ms in, of a cubic 10 ms long.
        let (span, t) = (0.01_f32, 0.033_f32);
        let d = p1 - h0 * span;
        let c2 = (d * 3.0 - (h1 - h0) * span) / (span * span);
        let c3 = ((h1 - h0) * span - d * 2.0) / (span * span * span);
        let want = h0 + c2 * (2.0 * t) + c3 * (3.0 * t * t);
        assert!(
            (seg.facing_at(1033.0) - want).length() < 1e-3 * want.length(),
            "{:?}",
            seg.facing_at(1033.0)
        );
        assert!(seg.facing_at(1033.0).angle_between(h1) > 0.5, "flung well past the point's heading");
        // The blend runs on past the point's heading too, u = 3.3.
        let blend = Segment { to: Point { flags: 1, ..to }, ..seg };
        assert!((blend.facing_at(1033.0) - (h0 * -2.3 + h1 * 3.3)).length() < 1e-3);
        // The velocity at t + dt/2 likewise, along the position's cubic.
        let (_, v) = seg.at(1016.5);
        let c2 = (p1 * 3.0 - h1 * span) / (span * span);
        let c3 = (h1 * span - p1 * 2.0) / (span * span * span);
        let want = c2 * (2.0 * 0.0165) + c3 * (3.0 * 0.0165 * 0.0165);
        assert!((v - want).length() < 1e-3 * want.length(), "{v} against {want}");
        // A segment of 0.1 ms or less keeps the velocity it starts with (`0x10002fee`).
        let short = Segment { to: Point { time_ms: 1000.05, ..to }, from_velocity: Vec3::X * 3.0, ..seg };
        assert_eq!(short.at(1016.5).1, Vec3::X * 3.0);
        // Through a Wizard: a point due 10 ms on, a frame of 33 ms.
        let mut w = Wizard::default();
        w.give([Point { time_ms: 10.0, ..to }]);
        let drive = w.takt(0.0, Vec3::ZERO, facing(h0), 33.0, RATE);
        let past = Segment { start_ms: 0.0, to: Point { time_ms: 10.0, ..to }, ..seg }.facing_at(33.0);
        assert_eq!(drive.heading, yaw_along(past));
    }

    #[test]
    fn the_wizards_clock_is_in_whole_milliseconds_so_a_stop_due_now_never_spins_the_hull() {
        // Mission 03's idle `r_l_02` at its first stop: the stop due at 1000 ms, its heading the
        // hull's own but for the float's last bits, and a clock that has summed sixty frames of
        // 1000/60 ms to 999.9999999999991, which is 1000 to the millisecond. The takt's time and the
        // points' are whole milliseconds
        // (`Wizard.dll:0x10001de9`-`0x10001ded`, `0x10002dba`, `0x10002f3e`-`0x10002f5e`), so a
        // segment the Wizard starts is never shorter than 1 ms.
        let forward = Vec3::new(-0.717_912_1, -0.696_133_8, 0.0);
        let stop = Point {
            position: Vec3::new(1.0, 2.0, 3.0),
            velocity: Vec3::ZERO,
            heading: Vec3::new(-0.717_912, -0.696_133_85, 0.0),
            time_ms: 1000.0,
            flags: 1,
        };
        let mut w = Wizard::default();
        w.stop_at(stop);
        let (dt, yaw) = (1000.0 / 60.0, yaw_along(forward).unwrap());
        let mut now = 0.0;
        for _ in 0..120 {
            let drive = w.takt(now, stop.position + Vec3::Z * 2e-5, facing(forward), dt, RATE);
            let off = drive.heading.map_or(0.0, |h| {
                (h - yaw + std::f32::consts::PI).rem_euclid(std::f32::consts::TAU) - std::f32::consts::PI
            });
            assert!(off.abs() < 1e-3, "at {now} ms the heading is {off} off the hull: {drive:?}");
            // Nor does the 0.02 mm between the body and the stop become a velocity, as it would
            // over a segment of 1 ms sampled 8 ms on.
            assert!(drive.velocity.length() < 1e-3, "at {now} ms: {drive:?}");
            now += dt;
        }
    }

    #[test]
    fn a_stop_the_machine_cannot_reach_is_run_at_ever_faster_as_it_falls_due() {
        // A flyer held 2.36 m over the stop it was given (C04 M02's, put on a pod under the
        // height its contact lifts it to), a state step of 250 ms and a takt each frame. Within a
        // step of the stop's time the Wizard begins a segment toward it at every takt, from where
        // the machine is to the stop's own time (`Wizard.dll:0x10001de9`-`0x10001ded`,
        // `0x10002df6`-`0x10002dfc`), and samples it half a step on whatever its span
        // (`0x1000326c`-`0x10003289`): past the span's end the cubic runs on, so the velocity it
        // writes grows without bound as the stop falls due, then a hold of a second follows.
        let stop =
            Point { position: Vec3::ZERO, velocity: Vec3::ZERO, heading: Vec3::Y, time_ms: 2533.0, flags: 1 };
        let mut w = Wizard::default();
        w.stop_at(stop);
        let held = Vec3::new(0.0, 0.0, 2.36);
        let (mut now, mut z) = (1883.0, Vec::new());
        while now < 2600.0 {
            z.push((now, w.takt(now, held, Quat::IDENTITY, 250.0, RATE).velocity.z));
            now += DT;
        }
        let at = |t: f64| z.iter().find(|(n, _)| *n >= t).unwrap().1;
        assert!(at(1883.0) < 0.0 && at(1883.0) > -10.0, "a descent toward it: {}", at(1883.0));
        assert!(at(2500.0) > 1000.0, "past its span's end the sample turns up and away: {}", at(2500.0));
        assert!(at(2560.0).abs() < 10.0, "and the stop due, a second's segment from it: {}", at(2560.0));
    }

    /// A point on the +y axis at `y`, passed at `speed` up it at `time_ms`.
    fn point(y: f32, speed: f32, time_ms: f64) -> Point {
        let velocity = Vec3::Y * speed;
        Point { position: Vec3::Y * y, velocity, heading: Vec3::Y, time_ms, flags: 0 }
    }

    const DT: f64 = 1000.0 / 60.0;

    #[test]
    fn the_spin_is_the_angle_over_what_the_last_step_turns_held_to_one() {
        use std::f32::consts::{FRAC_PI_2, PI};
        // `Wizard.dll:0x100034c0`: the angle across the ground over dt × the live yaw rate, its dt
        // the control's last step (property 101), held to ±1; a positive spin turns the hull left.
        assert!((spin_toward(0.0, 0.1, 0.05, 4.0) - 0.5).abs() < 1e-6, "0.1 rad of the 0.2 a step turns");
        assert_eq!(spin_toward(0.0, -FRAC_PI_2, 0.05, 4.0), -1.0, "a right turn past a step's reach");
        assert!((spin_toward(3.0, -3.0, 1.0, 1.0) - TAU_LESS_SIX).abs() < 1e-5, "the short way round");
        assert_eq!(spin_toward(0.5, 0.5, 0.05, 4.0), 0.0);
        assert_eq!(spin_toward(0.0, PI / 8.0, 0.05, 0.0), 1.0, "with no rate to speak of, its sign");
        // A step no longer than the last turns the hull by the angle; one twice as long, by twice
        // it (`Control.dll:0x10014b56`: spin × live rate × the step's own dt).
        let (rate, last) = (4.0, 0.05);
        let s = spin_toward(0.0, 0.1, last, rate);
        assert!((s * rate * last - 0.1).abs() < 1e-6);
        assert!((s * rate * 2.0 * last - 0.2).abs() < 1e-6, "past the heading by the angle again");
        // A takt hands the spin with the heading it samples.
        let mut w = Wizard::default();
        w.give([point(20.0, 10.0, 2000.0)]);
        let drive = w.takt(0.0, Vec3::ZERO, facing(Vec3::X), 50.0, rate);
        let want = spin_toward(yaw_along(Vec3::X).unwrap(), drive.heading.unwrap(), 0.05, rate);
        assert_eq!(drive.spin, want);
        assert!(drive.spin > 0.0, "from facing +x toward +y is a left turn: {drive:?}");
    }

    /// 2π − 6, the angle from a yaw of 3 to one of −3 the short way.
    const TAU_LESS_SIX: f32 = std::f32::consts::TAU - 6.0;
    const RATE: f32 = 4.0;

    #[test]
    fn the_wizard_keeps_the_point_it_runs_to_until_its_time_is_up() {
        // `Wizard.dll:0x10002d69`: the walker finds a point dropped only once its time has passed
        // (`Behavior.dll:0x1003c6a6`), whether or not the machine got there.
        let mut w = Wizard::default();
        w.give((1..=4).map(|k| point(10.0 * k as f32, 10.0, 1000.0 * f64::from(k))));
        let (mut t, mut left) = (0.0, vec![4]);
        while t < 5000.0 {
            w.takt(t, Vec3::ZERO, Quat::IDENTITY, DT, RATE);
            if w.held() != left[left.len() - 1] {
                assert!((t - 1000.0 * left.len() as f64).abs() < DT * 1.5, "{} at {t}", w.held());
                left.push(w.held());
            }
            t += DT;
        }
        assert_eq!(left, [4, 3, 2, 1, 0]);
    }

    #[test]
    fn the_wizard_follows_its_points_then_its_stop_and_holds_a_second_at_a_time() {
        let mut w = Wizard::default();
        w.give((1..=10).map(|k| point(10.0 * k as f32, 10.0, 1000.0 * f64::from(k))));
        w.stop_at(point(105.0, 0.0, 11_000.0));
        let (mut at, mut t) = (Vec3::ZERO, 0.0);
        while t < 13_000.0 {
            let drive = w.takt(t, at, Quat::IDENTITY, DT, RATE);
            if (2000.0..9000.0).contains(&t) {
                assert!((drive.velocity.y - 10.0).abs() < 0.5, "at {t}: {}", drive.velocity);
                assert!(drive.heading.is_some_and(|h| h.abs() < 1e-3), "heading up +y");
            }
            at += drive.velocity * (DT / 1000.0) as f32;
            t += DT;
        }
        assert!((at.y - 105.0).abs() < 1.0, "it ends at the stop: {at}");

        // With neither it holds, 1000 ms at a time (`Wizard.dll:0x10002f1e`), and a point given
        // meanwhile waits for the hold to run out.
        let mut w = Wizard::default();
        assert_eq!(w.takt(0.0, Vec3::ZERO, Quat::IDENTITY, DT, RATE), Drive::HOLD);
        w.give([point(20.0, 10.0, 3000.0)]);
        assert_eq!(w.takt(900.0, Vec3::ZERO, Quat::IDENTITY, DT, RATE), Drive::HOLD, "still holding");
        assert_ne!(
            w.takt(990.0, Vec3::ZERO, Quat::IDENTITY, DT, RATE),
            Drive::HOLD,
            "off with the hold's end"
        );
        // A clear cuts the segment short, and what comes next is followed at once.
        w.clear();
        w.give([point(-20.0, 0.0, 3000.0)]);
        assert!(w.takt(1000.0, Vec3::ZERO, Quat::IDENTITY, DT, RATE).velocity.y < 10.0);
        assert_eq!(w.held(), 1);
    }
}
