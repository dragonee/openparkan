//! The walker's local path: the points a walker takes from where its last leg ended to the next
//! place of its global path, inside the areal it walks across and round the holes cut out of it.
//! See `docs/24-motion.md`, "The local path".
//!
//! Everything here is across the ground: the caller gives the points their heights.

use glam::Vec2;

/// A local path ends once its start is this near the place it was asked for, across the ground
/// (`Behavior.dll:0x100390f0`, `0x1003a1f0`).
pub const NEAR: f32 = 3.0;
/// After this many passes the generator gives up, takes back what it queued and queues the place
/// straight ("Infinite Cycle detected in LocalPath generator", `0x1003910b`, `0x1003a3d5`).
pub const PASSES: usize = 100;
/// A start set past a contour by the walk round it stands this far beyond the crossing it leaves
/// by (`0x1003a093`, "Hardly generated vNowStart").
pub const STEP_PAST: f32 = 0.001;
/// Two lines are parallel, and a vector too short to have a direction, below this
/// (`0x100220ac`, `0x10021167`, `0x10022723`).
const TINY: f32 = 1e-6;

/// Where the line from `start` to `finish` crosses a closed contour (`0x100223b0`): how many times,
/// and its first and last crossing along the line, each with the edge it lies on (edge `k` runs
/// from corner `k` to `k + 1`). A crossing at either end of the line counts, as at either end of an
/// edge (`0x10022435`-`0x10022477`): a leg's ends lie off the outline, a step's points being moved
/// across the edge it crosses into the areal each carries (`Behavior.dll:0x100370b0`-`0x10037433`).
#[derive(Clone, Copy, Debug, PartialEq)]
struct Crossings {
    count: usize,
    near: Vec2,
    near_edge: usize,
    far: Vec2,
    far_edge: usize,
}

fn crossings(contour: &[Vec2], start: Vec2, finish: Vec2) -> Option<Crossings> {
    let n = contour.len();
    let span = finish - start;
    let (mut count, mut first, mut last) = (0, None::<(f32, usize)>, None::<(f32, usize)>);
    for (k, &a) in contour.iter().enumerate() {
        let edge = contour[(k + 1) % n] - a;
        let denominator = span.perp_dot(edge);
        if denominator.abs() <= TINY {
            continue;
        }
        // Along the line, and along the edge, both from 0 to 1 inclusive.
        let t = (a - start).perp_dot(edge) / denominator;
        let u = (a - start).perp_dot(span) / denominator;
        if !(0.0..=1.0).contains(&t) || !(0.0..=1.0).contains(&u) {
            continue;
        }
        count += 1;
        if first.is_none_or(|(f, _)| t < f) {
            first = Some((t, k));
        }
        if last.is_none_or(|(l, _)| t > l) {
            last = Some((t, k));
        }
    }
    let ((t0, near_edge), (t1, far_edge)) = (first?, last?);
    Some(Crossings { count, near: start + span * t0, near_edge, far: start + span * t1, far_edge })
}

/// Whether `p` lies inside `polygon`, by the crossings of a line from it towards +x (`0x100214a0`).
fn inside(polygon: &[Vec2], p: Vec2) -> bool {
    let n = polygon.len();
    (0..n).fold(false, |within, k| {
        let (a, b) = (polygon[k], polygon[(k + 1) % n]);
        let crosses = (a.y > p.y) != (b.y > p.y) && p.x < a.x + (p.y - a.y) * (b.x - a.x) / (b.y - a.y);
        within != crosses
    })
}

/// `v` made a unit across the ground, or nothing where it is too short (`0x10021150`).
fn unit(v: Vec2) -> Vec2 {
    if v.length_squared() <= TINY { Vec2::ZERO } else { v.normalize() }
}

/// The signed angle from `from` to `to` (`0x100212a0`, `0x10021270`): the arc-cosine of their
/// normalised product, π where that is −1 or less and 0 where it is 1 or more or either is too
/// short, negative where `to` turns clockwise of `from`.
fn angle(from: Vec2, to: Vec2) -> f32 {
    let lengths = from.length() * to.length();
    if lengths <= TINY {
        return 0.0;
    }
    let cos = from.dot(to) / lengths;
    if cos <= -1.0 {
        return std::f32::consts::PI;
    }
    if cos >= 1.0 {
        return 0.0;
    }
    let sign = if from.perp_dot(to) >= 0.0 { 1.0 } else { -1.0 };
    sign * cos.acos()
}

/// The corners of `contour` from `a` to `b`, one way round it or the other.
fn arc(n: usize, a: usize, b: usize, forward: bool) -> impl Iterator<Item = (usize, usize)> {
    let step = move |i: usize| if forward { (i + 1) % n } else { (i + n - 1) % n };
    let mut at = Some(a);
    std::iter::from_fn(move || {
        let i = at?;
        at = (i != b).then(|| step(i));
        at.map(|next| (i, next))
    })
}

/// How far the way round an obstacle runs (`0x10022540`): from `p` to corner `a`, along the edges
/// corner by corner to corner `b`, and on to `q`.
fn length_round(contour: &[Vec2], p: Vec2, a: usize, q: Vec2, b: usize, forward: bool) -> f32 {
    let along: f32 = arc(contour.len(), a, b, forward).map(|(i, j)| contour[i].distance(contour[j])).sum();
    p.distance(contour[a]) + along + contour[b].distance(q)
}

/// How far the way round the outline turns, seen from `p` (`0x10022650`): the angle from `q` to
/// corner `a`, each edge's from corner to corner to `b`, and from `b` back to `q`, all signed.
fn angle_round(contour: &[Vec2], p: Vec2, a: usize, q: Vec2, b: usize, forward: bool) -> f32 {
    let along: f32 =
        arc(contour.len(), a, b, forward).map(|(i, j)| angle(contour[i] - p, contour[j] - p)).sum();
    angle(q - p, contour[a] - p) + along + angle(contour[b] - p, q - p)
}

/// Corner `c` of `contour` pushed off by the sum of its two edges' unit normals, each on the
/// side `side` gives: +1 the right of an edge, out of an obstacle turned counter-clockwise, and −1
/// the left, into the outline (`0x10039718`-`0x1003986c`).
fn off_corner(contour: &[Vec2], c: usize, side: f32) -> Vec2 {
    let n = contour.len();
    let right = |v: Vec2| Vec2::new(v.y, -v.x) * side;
    let (before, after) = (contour[(c + n - 1) % n], contour[(c + 1) % n]);
    contour[c] + right(unit(contour[c] - before)) + right(unit(after - contour[c]))
}

/// The points of a walker's local path from `start` to `finish` across one areal
/// (`Behavior.dll:0x10038e00`), `outline` the areal's or the sub-areal's polygon and `obstacles`
/// the holes cut out of the areal, every contour counter-clockwise; the points before `finish`,
/// which the caller queues itself, or none where the generator gives up and queues it straight.
///
/// Each pass tests the line from the start to where it is making for against the outline and every
/// obstacle, and takes the crossing nearest the start of a contour crossed twice or more. With none
/// it queues that place and makes for `finish` from it. Otherwise it picks the way round that
/// contour, the outline's by the smaller angle about the crossing and an obstacle's by the shorter
/// length, and walks the contour's corners that way from the edge it crossed, while the start sees
/// the next edge from the side it would cut across; the corner it stops at, pushed off by its two
/// edges' unit normals, is where it makes for next. If that point falls outside the outline or in
/// an obstacle, it queues the crossing, the corners between it and the last crossing of the line,
/// each pushed off, and that last crossing, and starts again just past it. It ends once the start
/// is within [`NEAR`] of `finish`.
pub fn local_path(start: Vec2, finish: Vec2, outline: &[Vec2], obstacles: &[&[Vec2]]) -> Option<Vec<Vec2>> {
    let mut queued = Vec::new();
    let (mut from, mut to) = (start, finish);
    if from.distance(finish) < NEAR {
        return Some(queued);
    }
    for _ in 0..PASSES {
        // The crossing nearest the start: the outline's first, then an obstacle's that lies nearer.
        let mut hit: Option<(Crossings, Option<usize>)> = None;
        if let Some(c) = crossings(outline, from, to).filter(|c| c.count >= 2) {
            hit = Some((c, None));
        }
        for (k, obstacle) in obstacles.iter().enumerate() {
            if let Some(c) = crossings(obstacle, from, to).filter(|c| c.count >= 2)
                && hit.is_none_or(|(h, _)| from.distance(c.near) < from.distance(h.near))
            {
                hit = Some((c, Some(k)));
            }
        }
        match hit {
            None => {
                queued.push(to);
                from = to;
                to = finish;
            }
            Some((c, which)) => {
                let (contour, side) = match which {
                    None => (outline, -1.0),
                    Some(k) => (obstacles[k], 1.0),
                };
                let n = contour.len();
                let (back_from, back_to) = (c.near_edge, (c.far_edge + 1) % n);
                let (on_from, on_to) = ((c.near_edge + 1) % n, c.far_edge);
                let forward = if which.is_none() {
                    let back = angle_round(contour, c.near, back_from, c.far, back_to, false);
                    let on = angle_round(contour, c.near, on_from, c.far, on_to, true);
                    on.abs() <= back.abs()
                } else {
                    let back = length_round(contour, c.near, back_from, c.far, back_to, false);
                    let on = length_round(contour, c.near, on_from, c.far, on_to, true);
                    on < back
                };
                // From the edge it crossed, the corners that way while the start sees the edge on
                // from the side the line would cut across (`0x10039652`-`0x10039716`,
                // `0x10039976`-`0x10039a44`), at most once round.
                let mut corner = if forward { on_from } else { back_from };
                for _ in 0..n {
                    let (here, there) = if forward {
                        (contour[corner], contour[(corner + 1) % n])
                    } else {
                        (contour[corner], contour[(corner + n - 1) % n])
                    };
                    let seen = if forward {
                        (here - from).perp_dot(there - here)
                    } else {
                        (here - from).perp_dot(here - there)
                    };
                    // On past it only where the start sees the edge from the contour's side; an
                    // unordered product stops the walk too (`jp`, `0x100396bc`).
                    if (side * seen).partial_cmp(&0.0) != Some(std::cmp::Ordering::Less) {
                        break;
                    }
                    corner = if forward { (corner + 1) % n } else { (corner + n - 1) % n };
                }
                let next = off_corner(contour, corner, side);
                if inside(outline, next) && !obstacles.iter().any(|o| inside(o, next)) {
                    to = next;
                } else {
                    // The walk along the contour (`0x10039a49`-`0x1003a1ac`): the crossing, the
                    // corners after its edge up to the last crossing's going on, and from the last
                    // crossing's edge back to the one after the first's going back, each pushed off.
                    queued.push(c.near);
                    let (mut i, end) =
                        if forward { (on_from, c.far_edge % n) } else { (c.far_edge % n, on_from) };
                    while i != end {
                        queued.push(off_corner(contour, i, side));
                        i = if forward { (i + 1) % n } else { (i + n - 1) % n };
                    }
                    queued.push(c.far);
                    from = c.far + unit(c.far - c.near) * STEP_PAST;
                    to = finish;
                }
            }
        }
        if from.distance(finish) < NEAR {
            if queued.last() == Some(&finish) {
                queued.pop();
            }
            return Some(queued);
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    fn square(lo: [f32; 2], hi: [f32; 2]) -> Vec<Vec2> {
        vec![
            Vec2::new(lo[0], lo[1]),
            Vec2::new(hi[0], lo[1]),
            Vec2::new(hi[0], hi[1]),
            Vec2::new(lo[0], hi[1]),
        ]
    }

    #[test]
    fn a_clear_line_queues_nothing_before_the_place() {
        let outline = square([0.0, 0.0], [10.0, 10.0]);
        let path = local_path(Vec2::new(0.5, 5.0), Vec2::new(9.8, 2.0), &outline, &[]);
        assert_eq!(path, Some(vec![]));
        // Within 3 m it is not run at all (`0x100390a3`-`0x100390fd`).
        assert_eq!(local_path(Vec2::new(1.0, 1.0), Vec2::new(2.0, 2.0), &outline, &[]), Some(vec![]));
    }

    #[test]
    fn an_obstacle_is_rounded_by_its_shorter_side_off_each_corner_the_start_sees_past() {
        // A stone [4, 6] × [3, 8] across the line from (0.5, 5) to (9.5, 5): round below it, from the
        // crossing (4, 5) by its corners (4, 3) and (6, 3) to (6, 5), is 6 m, against 8 round
        // above. The start sees the stone's left face alone, so it makes for the corner (4, 3),
        // pushed out by its two edges' normals to (3, 2); from there the line on cuts the stone's
        // lower right, and the way round turns at (6, 3), pushed out to (7, 2).
        let outline = square([0.0, 0.0], [10.0, 10.0]);
        let stone = square([4.0, 3.0], [6.0, 8.0]);
        let path = local_path(Vec2::new(0.5, 5.0), Vec2::new(9.5, 5.0), &outline, &[&stone]).unwrap();
        assert_eq!(path, vec![Vec2::new(3.0, 2.0), Vec2::new(7.0, 2.0)]);
    }

    #[test]
    fn the_outline_is_rounded_at_the_corner_of_its_notch_pushed_in() {
        // An L with its notch [10, 20]²: from the lower arm to the upper, the line leaves the L
        // across the notch, and the smaller angle about the crossing is the way round its corner
        // (10, 10), which the start sees past; pushed into the L by its two edges' normals it is
        // (9, 9), and from there the line to the place is clear.
        let l = [[0.0, 0.0], [20.0, 0.0], [20.0, 10.0], [10.0, 10.0], [10.0, 20.0], [0.0, 20.0]]
            .map(|[x, y]| Vec2::new(x, y));
        let path = local_path(Vec2::new(18.0, 4.0), Vec2::new(4.0, 18.0), &l, &[]).unwrap();
        assert_eq!(path, vec![Vec2::new(9.0, 9.0)]);
    }

    #[test]
    fn a_corner_pushed_into_another_obstacle_has_the_contour_walked_from_crossing_to_crossing() {
        // A pebble over (3, 2), where the stone's corner (4, 3) is pushed out to: the generator
        // queues the first crossing, (4, 5), on the stone's left edge (3, from (4, 8) to (4, 3)),
        // then the corners from the one after that edge, 0, going on, up to the last crossing's
        // edge, 1 (from (6, 3) to (6, 8)), whose own first corner is not walked
        // (`0x10039ad6`-`0x10039d54`): so (4, 3) pushed out alone, into the pebble as it is, and
        // then the last crossing, (6, 5). It sets off again a millimetre past it, and the line to
        // the place is clear.
        let outline = square([0.0, 0.0], [10.0, 10.0]);
        let stone = square([4.0, 3.0], [6.0, 8.0]);
        let pebble = square([2.5, 1.5], [3.5, 2.5]);
        let path = local_path(Vec2::new(0.5, 5.0), Vec2::new(9.5, 5.0), &outline, &[&stone, &pebble]);
        assert_eq!(path, Some(vec![Vec2::new(4.0, 5.0), Vec2::new(3.0, 2.0), Vec2::new(6.0, 5.0)]));
    }

    #[test]
    fn a_crossing_at_the_lines_own_ends_is_counted() {
        // From one edge of a square to the opposite one the line meets the outline at its own two
        // ends, and both count (`0x10022435`-`0x10022477`); a step's points lie inside, 0.2 m and
        // more off the edge they were moved across, and meet nothing.
        let outline = square([0.0, 0.0], [10.0, 10.0]);
        let (from, to) = (Vec2::new(0.0, 3.0), Vec2::new(10.0, 7.0));
        let c = crossings(&outline, from, to).expect("both ends");
        assert_eq!((c.count, c.near, c.near_edge, c.far, c.far_edge), (2, from, 3, to, 1));
        let (from, to) = (Vec2::new(0.5, 3.0), Vec2::new(9.8, 7.0));
        assert_eq!(crossings(&outline, from, to), None);
        assert_eq!(local_path(from, to, &outline, &[]), Some(vec![]));
    }
}
