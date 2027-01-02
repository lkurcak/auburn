//! Every place where two shapes touch, or nearly: [`Collider::each_touch`].
//!
//! The built-in shapes are taken as [`Solid`]s, whatever their types, in functions that aren't
//! generic, so that they are compiled once, in this crate, and no other query's code has them.
//!
//! - A box or a polyhedron against another, by [`solids`]: along the shortest way out, `b` has a
//!   top and `a` an underside, and how deep they are in each other at a place is from the one to
//!   the other there, along a line through both. That is concave over the area that both cover, so
//!   its corners say all: a corner of `a`'s underside over `b`, one of `b`'s top under `a`, and where
//!   an edge of each cross, as seen along the way out. No face is picked for either, as engines
//!   that clip one face to another do, so the places don't depend on which of two faces nearly
//!   square on to the way out is the nearer to it, and a fold between two faces is touched on both
//!   sides. Both are turned first into the frame that they are seen in, with the way out as z.
//! - A point, a ball, a segment or a capsule against those, by [`line_on`]: how deep a ball along the
//!   segment is in the other shape is concave in where it is. So the two ends of the part that is near
//!   enough, and where it is the deepest, say all, by [`along`]. They are ends of the segment, or where
//!   it passes a corner or an edge of the other shape, seen along the way out.
//! - Two of those, by [`lines`]: an end of either beside the other, and where they are the nearest.
//! - Any other pair, by [`one`], through the shapes' support functions.

use crate::algorithm::toi::nearest_to_origin;
use crate::algorithm::{epa, gjk};
use crate::collider::Collider;
use crate::interactions::cast::{Cuboid, Form, Segment, own_support, support_from};
use crate::interactions::generic::length_and_direction;
use crate::interactions::polyhedra::{self, Polyhedron, Rounded};
use crate::interactions::segments::{across, nearest_between};
use crate::interactions::separating_axes::{self, Placed};
use crate::interactions::turned_capsules::segment_cuboid_way_out;
use crate::shape::poly3d::LANES;
use crate::shape::{Primitive, Shape};
use crate::touch::Touch;
use crate::transformation::Transformation3d;
use crate::{Mat3, Vec2, Vec3};

/// How far a rounding of a place is, as a fraction of how far the shapes reach from `b`'s origin.
const ROUNDING: f32 = 16.0 * f32::EPSILON;

/// How near each other two places count as one, as a fraction of the smaller shape's size: where a
/// corner of each meet, as of two crates stacked, both and the crossing of their edges are there.
const SAME: f32 = 1e-3;

/// The sine of the angle, seen along the way out, up to which two edges count as parallel, or an edge
/// as square on to what is seen. Where they cross moves along them by a rounding over the angle, and
/// the area's outline bends there by no more than the angle.
const PARALLEL: f32 = 1e-3;

/// The least cosine of the angle between the way out of a ball of a capsule and the whole capsule's by
/// which the ball takes its own.
const SAME_WAY: f32 = 0.5;

/// [`Collider::each_touch`].
pub(crate) fn each_touch<S1, S2, T1, T2>(
    a: &Collider<'_, S1, T1>,
    b: &Collider<'_, S2, T2>,
    near: f32,
    each: &mut dyn FnMut(Touch),
) where
    S1: Shape,
    S2: Shape,
    T1: Transformation3d,
    T2: Transformation3d,
{
    debug_assert!(near >= 0.0, "how near counts as touching is 0 or more: {near}");
    let origin = b.transformation.apply_to_origin();
    // From `b`'s origin, so that it is as precise far from the world's as near it.
    let each = &mut |touch: Touch| {
        each(Touch {
            point: origin + touch.point,
            ..touch
        });
    };
    if let (Some(x), Some(y)) = (Solid::of(a, origin), Solid::of(b, origin)) {
        return touches(&x, &y, near, each);
    }
    if const { can_be_other::<S1, T1>() || can_be_other::<S2, T2>() } {
        one(a, b, origin, near, each);
    }
}

/// Whether [`Solid::of`] can give `None` for the shape under the transformation. The formulas' pairs
/// have no code of [`one`]'s then.
const fn can_be_other<S: Shape, T: Transformation3d>() -> bool {
    S::OWN.0 || S::POLYHEDRON.0 || T::STRETCHES.0
}

/// A built-in shape where its transformation puts it, from `b`'s origin, along the world's axes.
enum Solid<'a> {
    /// A point, a ball, a segment or a capsule: a segment's ends, which are the same for the first
    /// two, and the radius that rounds it.
    Line([Vec3; 2], f32),
    Box(Cuboid),
    Poly(Polyhedron<'a>),
}

impl<'a> Solid<'a> {
    /// The collider, measured from `origin`: `None` for a shape of the game's own, one that is
    /// stretched into another, and a flat polyhedron, which has no faces.
    fn of<S: Shape, T: Transformation3d>(c: &Collider<'a, S, T>, origin: Vec3) -> Option<Self> {
        Some(match Form::of(c) {
            Form::Point(p) => Solid::Line([p - origin; 2], 0.0),
            Form::Ball(p, r) => Solid::Line([p - origin; 2], r),
            Form::Cuboid(cuboid) => Solid::Box(cuboid.shifted(-origin)),
            Form::Segment(s) => Solid::Line(s.ends.map(|p| s.origin - origin + p), 0.0),
            Form::Rounded(core, r) => {
                let (middle, half) = (core.center - origin, core.in_world(core.half));
                Solid::Line([middle - half, middle + half], r)
            }
            Form::Other => match c.shape.primitive() {
                Primitive::Poly3d(p) => {
                    Solid::Poly(Polyhedron::of(p, c.transformation)?.moved(-origin))
                }
                _ => return None,
            },
        })
    }
}

/// [`each_touch`] for two built-in shapes.
fn touches(a: &Solid<'_>, b: &Solid<'_>, near: f32, each: &mut dyn FnMut(Touch)) {
    match (a, b) {
        (&Solid::Line(p, r), &Solid::Line(q, s)) => lines(p, r, q, s, near, each),
        (&Solid::Line(p, r), b) => line_on(p, r, &Faceted::of(b), near, each),
        // The same places, from the other side.
        (a, &Solid::Line(q, s)) => line_on(q, s, &Faceted::of(a), near, &mut |touch| {
            each(Touch {
                point: touch.point - touch.normal * touch.depth,
                normal: -touch.normal,
                depth: touch.depth,
            });
        }),
        (a, b) => solids(&Faceted::of(a), &Faceted::of(b), near, each),
    }
}

// Boxes and polyhedra.

/// A box or a polyhedron, and what turns its own frame into the world's, or into the one that it is
/// [turned](Self::turned) into: its form has that no more.
struct Faceted<'a> {
    form: Facets<'a>,
    axes: Mat3,
}

#[derive(Clone, Copy)]
enum Facets<'a> {
    Box(Cuboid),
    Poly(Polyhedron<'a>),
}

impl<'a> Faceted<'a> {
    fn of(solid: &Solid<'a>) -> Self {
        match *solid {
            Solid::Box(cuboid) => Self {
                form: Facets::Box(cuboid),
                axes: Mat3::from_quat(cuboid.rot),
            },
            Solid::Poly(poly) => Self {
                form: Facets::Poly(poly),
                axes: Mat3::from_quat(poly.rot),
            },
            Solid::Line(..) => unreachable!("a line has no faces"),
        }
    }

    /// The same, turned about the origin.
    fn turned(&self, by: Mat3) -> Self {
        let mut form = self.form;
        match &mut form {
            Facets::Box(cuboid) => cuboid.center = by.mul_vec3(cuboid.center),
            Facets::Poly(poly) => poly.origin = by.mul_vec3(poly.origin),
        }
        Self {
            form,
            axes: by.mul_mat3(&self.axes),
        }
    }

    /// How far it is across, the way it is the longest.
    fn size(&self) -> f32 {
        match &self.form {
            Facets::Box(cuboid) => 2.0 * cuboid.half.max_element(),
            Facets::Poly(poly) => poly.size(),
        }
    }

    /// No less than how far it reaches from the origin.
    fn reach(&self) -> f32 {
        match &self.form {
            Facets::Box(cuboid) => cuboid.center.length() + cuboid.half.length(),
            Facets::Poly(poly) => {
                let first = poly.scale.abs() * poly.features.vertex(0).length();
                poly.origin.length() + first + 2.0 * poly.size()
            }
        }
    }

    /// Its corner that reaches the furthest along `dir`.
    fn support(&self, dir: Vec3) -> Vec3 {
        let own = self.axes.transpose().mul_vec3(dir);
        match &self.form {
            Facets::Box(cuboid) => {
                let corner = Vec3::select(own.cmpge(Vec3::ZERO), cuboid.half, -cuboid.half);
                cuboid.center + self.axes.mul_vec3(corner)
            }
            Facets::Poly(poly) => poly.origin + self.axes.mul_vec3(poly.support(own)),
        }
    }

    /// Each of its corners, and where it is in the shape's own frame, before a polyhedron's scale:
    /// exactly, where the first is rounded by how far the shape is from the origin.
    fn each_vertex(&self, mut each: impl FnMut(Vec3, Vec3)) {
        match &self.form {
            Facets::Box(cuboid) => {
                let (x, y, z) = self.sides(cuboid);
                let half = cuboid.half;
                for (x, own_x) in [(-x, -half.x), (x, half.x)] {
                    for (y, own_y) in [(-y, -half.y), (y, half.y)] {
                        for (z, own_z) in [(-z, -half.z), (z, half.z)] {
                            each(cuboid.center + x + y + z, Vec3::new(own_x, own_y, own_z));
                        }
                    }
                }
            }
            Facets::Poly(poly) => {
                for i in 0..poly.features.count {
                    let own = poly.features.vertex(i);
                    each(poly.origin + self.axes.mul_vec3(poly.scale * own), own);
                }
            }
        }
    }

    /// A rounding of its own size, in its own frame, before a polyhedron's scale.
    fn own_rounding(&self) -> f32 {
        match &self.form {
            Facets::Box(cuboid) => f32::EPSILON * cuboid.half.max_element(),
            Facets::Poly(poly) => f32::EPSILON * poly.size() / poly.scale.abs(),
        }
    }

    /// Each of its edges: one end, and the way to the other.
    fn each_edge(&self, mut each: impl FnMut(Vec3, Vec3)) {
        match &self.form {
            Facets::Box(cuboid) => {
                let (x, y, z) = self.sides(cuboid);
                for (along, u, w) in [(x, y, z), (y, z, x), (z, x, y)] {
                    for u in [-u, u] {
                        for w in [-w, w] {
                            each(cuboid.center - along + u + w, 2.0 * along);
                        }
                    }
                }
            }
            Facets::Poly(poly) => {
                let edges = &poly.features.segments;
                for k in 0..edges.count {
                    let (from, along) = edges.get(k);
                    let from = poly.origin + self.axes.mul_vec3(poly.scale * from);
                    each(from, self.axes.mul_vec3(poly.scale * along));
                }
            }
        }
    }

    /// Each of its faces' normals: two parallel faces' is one.
    fn each_normal(&self, each: &mut dyn FnMut(Vec3)) {
        match &self.form {
            Facets::Box(_) => [self.axes.x_axis, self.axes.y_axis, self.axes.z_axis]
                .into_iter()
                .for_each(each),
            Facets::Poly(poly) => (poly.features.faces.iter())
                .for_each(|face| each(self.axes.mul_vec3(face.normal))),
        }
    }

    /// A box's half sides, in the world.
    fn sides(&self, cuboid: &Cuboid) -> (Vec3, Vec3, Vec3) {
        let half = cuboid.half;
        let Mat3 {
            x_axis,
            y_axis,
            z_axis,
        } = self.axes;
        (x_axis * half.x, y_axis * half.y, z_axis * half.z)
    }

    /// The lines through it along the unit vector `n`.
    fn lines(&'a self, n: Vec3) -> Lines<'a> {
        let back = self.axes.transpose();
        let own = back.mul_vec3(n);
        let (own, inverse) = match &self.form {
            Facets::Box(_) => (own, 1.0 / own),
            // In its own frame and size, which leaves how far along the line as it is.
            Facets::Poly(poly) => (own / poly.scale, Vec3::splat(1.0 / poly.scale)),
        };
        Lines {
            of: self,
            back,
            n: own,
            inverse,
        }
    }
}

/// The lines through a box or a polyhedron along one unit vector.
struct Lines<'a> {
    of: &'a Faceted<'a>,
    /// What turns the world into its frame.
    back: Mat3,
    /// The vector in its frame, and over a polyhedron's scale.
    n: Vec3,
    /// One over that for a box, and one over the scale for a polyhedron.
    inverse: Vec3,
}

impl Lines<'_> {
    /// Where the line through `p` goes into it and where it comes out, from `p`, or `None` if it misses
    /// it by more than `tolerance`.
    ///
    /// A face square on to the line is where it is. One that the line goes along is as much as
    /// `tolerance` further out, so that a corner on the shape's outline is over it whichever way
    /// rounding puts it.
    ///
    /// A quarter of the tolerance has nearly every such corner over it, and moves where the line comes
    /// out of a steep face by a quarter as much.
    fn through(&self, p: Vec3, tolerance: f32) -> Option<(f32, f32)> {
        [0.25 * tolerance, tolerance].into_iter().find_map(|wider| {
            let (entry, exit) = self.ends(p, wider);
            // Where two faces nearly square on to the line meet, their planes cross that near it.
            (entry <= exit + wider).then_some((entry, exit))
        })
    }

    /// Where the line through `p` crosses the planes of the faces that it goes in by and comes out by,
    /// as [`Self::through`] has it, the first past the second if it misses.
    fn ends(&self, p: Vec3, tolerance: f32) -> (f32, f32) {
        match &self.of.form {
            Facets::Box(cuboid) => {
                let own = self.back.mul_vec3(p - cuboid.center);
                self.ends_from(own, tolerance)
            }
            Facets::Poly(poly) => {
                let inverse = self.inverse.x;
                let own = self.back.mul_vec3(p - poly.origin) * inverse;
                self.ends_from(own, tolerance * inverse.abs())
            }
        }
    }

    /// [`Self::ends`] for a place in the shape's own frame, before a polyhedron's scale, as is
    /// `tolerance`: so a corner of its own is where the shape has it, with no rounding of how far the
    /// shape is from the origin.
    ///
    /// Forced inline: as a call from [`Self::ends`], which every line through a shape goes by, a box on
    /// a box took 1.06 times as long, and a capsule on one 1.035.
    #[cfg_attr(not(debug_assertions), inline(always))]
    fn ends_from(&self, own: Vec3, tolerance: f32) -> (f32, f32) {
        match &self.of.form {
            Facets::Box(cuboid) => {
                let half = cuboid.half + tolerance * (Vec3::ONE - self.n.abs()).max(Vec3::ZERO);
                let (s, t) = ((-half - own) * self.inverse, (half - own) * self.inverse);
                (s.min(t).max_element(), s.max(t).min_element())
            }
            Facets::Poly(poly) => through_faces(poly, own, self.n, tolerance),
        }
    }
}

/// [`Lines::ends`] for a polyhedron, with all of it in its own frame, before its scale.
fn through_faces(poly: &Polyhedron<'_>, p: Vec3, n: Vec3, tolerance: f32) -> (f32, f32) {
    let faces = &poly.features.face_lanes;
    let [xs, ys, zs] = &faces.normal;
    let chunks = <[f32]>::as_chunks::<LANES>;
    let scale = poly.scale.abs();
    let (mut entry, mut exit) = ([f32::NEG_INFINITY; LANES], [f32::INFINITY; LANES]);
    let normals = (chunks(xs).0.iter()).zip(chunks(ys).0).zip(chunks(zs).0);
    for (((x, y), z), (lo, hi)) in normals.zip(chunks(&faces.lo).0.iter().zip(chunks(&faces.hi).0)) {
        for k in 0..LANES {
            let along = x[k] * n.x + y[k] * n.y + z[k] * n.z;
            let at = x[k] * p.x + y[k] * p.y + z[k] * p.z;
            let wider = tolerance * (1.0 - scale * along.abs()).max(0.0);
            let (s, t) = ((lo[k] - wider - at) / along, (hi[k] + wider - at) / along);
            let (s, t) = if s < t { (s, t) } else { (t, s) };
            entry[k] = if s > entry[k] { s } else { entry[k] };
            exit[k] = if t < exit[k] { t } else { exit[k] };
        }
    }
    (
        entry.into_iter().fold(f32::NEG_INFINITY, f32::max),
        exit.into_iter().fold(f32::INFINITY, f32::min),
    )
}

/// The way out of `b` for `a`, a unit vector, and how far, as [`separating_axes::parting`] has it.
/// `None` if they are more than `near` apart along an axis.
///
/// Where they are apart, it is less than 0, and [`nearest`] can have them further.
///
/// Two shapes with too many edges for the separating axis test take EPA's where they overlap, and the
/// way between their nearest points where they don't.
fn parting(a: &Faceted<'_>, b: &Faceted<'_>, near: f32, tolerance: f32) -> Option<(Vec3, f32)> {
    let turned = |(normal, depth): (Vec3, f32)| (-normal, depth);
    let by_axes = match (&a.form, &b.form) {
        (Facets::Box(a), Facets::Box(b)) => {
            Some(separating_axes::boxes_parting(a, b, near, tolerance))
        }
        (Facets::Box(a), Facets::Poly(b)) => polyhedra::box_parting(a, b, near, tolerance),
        (Facets::Poly(a), Facets::Box(b)) => {
            polyhedra::box_parting(b, a, near, tolerance).map(|way| way.map(turned))
        }
        (Facets::Poly(a), Facets::Poly(b)) => {
            polyhedra::polyhedra_parting(a, b, near, tolerance)
        }
    };
    if let Some(best) = by_axes {
        return best;
    }
    let (support_a, support_b) = (|dir: Vec3| a.support(dir), |dir: Vec3| b.support(dir));
    let way = match gjk(support_a, support_b) {
        // EPA's vector pushes `b` away from `a`.
        Some(simplex) => length_and_direction(-epa(simplex, support_a, support_b))
            .map(|(depth, normal)| (normal, depth)),
        None => nearest(a, b).map(|(normal, distance)| (normal, -distance)),
    };
    // Where they touch but for a rounding, that rounding is all that either way is.
    let way = way.filter(|way| way.1.abs() > 4.0 * tolerance).or_else(|| {
        let (inward, _) = epa::touching(support_a, support_b, epa::EPA_MAX_ITERATIONS)?;
        Some((-inward, (a.support(inward) - b.support(-inward)).dot(inward)))
    })?;
    (way.1 >= -near).then(|| by_a_face(a, b, way, tolerance))
}

/// The way out as it is, or square on to a face of either that it is nearly square on to, if that is
/// no further but for the tolerance: as [`separating_axes::parting`] has a face's before an edge's.
fn by_a_face(
    a: &Faceted<'_>,
    b: &Faceted<'_>,
    (normal, depth): (Vec3, f32),
    tolerance: f32,
) -> (Vec3, f32) {
    let mut best = (normal, depth + tolerance);
    let mut test = |face: Vec3| {
        let along = face.dot(normal);
        if along.abs() > 0.999 {
            let face = face * along.signum();
            let depth = (b.support(face) - a.support(-face)).dot(face);
            if depth <= best.1 {
                best = (face, depth);
            }
        }
    };
    b.each_normal(&mut test);
    a.each_normal(&mut test);
    if best.0 == normal { (normal, depth) } else { best }
}

/// The way from `b`'s nearest point to `a`'s, a unit vector, and how far apart they are: `None` where
/// they touch. Shapes that are apart, but nearest at a corner or an edge of each that no axis is square
/// on to, are further apart than along any axis.
fn nearest(a: &Faceted<'_>, b: &Faceted<'_>) -> Option<(Vec3, f32)> {
    let (between, _) = nearest_to_origin(|dir| a.support(dir), |dir| b.support(dir))?;
    length_and_direction(-between).map(|(distance, normal)| (normal, distance))
}

/// An edge as it is seen along the way out, which is z there.
#[derive(Clone, Copy, Default)]
struct Seen {
    from: Vec3,
    along: Vec3,
    length_squared: f32,
    /// How much of the edge a rounding of its place is.
    slack: f32,
}

/// A place where two boxes or polyhedra touch.
#[derive(Clone, Copy, Default)]
struct Place {
    /// On `b`, as it is seen along the way out, which is z there.
    at: Vec3,
    depth: f32,
}

/// The places where two boxes or polyhedra touch.
struct Places {
    found: Few<Place, 16>,
    /// How near each other two of them count as one.
    same: f32,
    /// What turns them, as they are seen, into the world.
    out: Mat3,
}

impl Places {
    /// Adds a place, or puts it in the place of one that counts as the same, if it is deeper.
    fn add(&mut self, at: Vec3, depth: f32) {
        let same = self.same * self.same;
        let is_near = |old: &&mut Place| (old.at - at).truncate().length_squared() <= same;
        match self.found.as_mut_slice().iter_mut().find(is_near) {
            Some(old) if old.depth < depth => *old = Place { at, depth },
            Some(_) => {}
            None => self.found.push(Place { at, depth }),
        }
    }

    fn deepest(&self) -> f32 {
        let depths = self.found.as_slice().iter().map(|place| place.depth);
        depths.fold(f32::NEG_INFINITY, f32::max)
    }
}

/// The touches of two boxes or polyhedra: see [the module](self).
fn solids(a: &Faceted<'_>, b: &Faceted<'_>, near: f32, each: &mut dyn FnMut(Touch)) {
    let tolerance = ROUNDING * (a.reach() + b.reach());
    let Some((mut normal, mut depth)) = parting(a, b, near, tolerance) else {
        return;
    };
    let mut places = places(a, b, normal, near, tolerance);
    // Apart along an axis, and no place is as near as that: they are further apart, and the axis is turned
    // from the way between them. By how much further doesn't tell, as a rounding hides it where the two
    // are only just apart, or the axis is a little off, while the places along it are lower by far, on a
    // steep side, or there are none. So the places say which of the two to take: along the way between
    // them, one is as near as they are.
    if depth < 0.0
        && places.deepest() < depth - 0.25 * tolerance
        && let Some((way, distance)) = nearest(a, b)
    {
        if distance > near {
            return;
        }
        let along_way = self::places(a, b, way, near, tolerance);
        if (along_way.deepest() + distance).abs() < depth - places.deepest() {
            (normal, depth, places) = (way, -distance, along_way);
        }
    }
    // The deepest place is one of those, but where two edges that count as parallel cross, or rounding
    // has the two miss each other: it is `b`'s point nearest `a`, once they are only just apart. By a
    // little less, the places are right and `depth` isn't, as it takes the whole of both along an
    // axis that is off where two edges are nearly parallel.
    if places.deepest() < depth - places.same {
        let apart = if depth < 0.0 { 0.0 } else { depth + 2.0 * tolerance };
        let point = beside(&|dir| a.support(dir), &|dir| b.support(dir), normal, apart);
        places.add(places.out.transpose().mul_vec3(point), depth);
    }
    for place in places.found.as_slice() {
        each(Touch {
            point: places.out.mul_vec3(place.at),
            normal,
            depth: place.depth.max(-near),
        });
    }
}

/// Each place where the two touch along the way out, `normal`, or are no more than `near` apart.
fn places(
    a: &Faceted<'_>,
    b: &Faceted<'_>,
    normal: Vec3,
    near: f32,
    tolerance: f32,
) -> Places {
    let (u, w) = normal.any_orthonormal_pair();
    let out = Mat3::from_cols(u, w, normal);
    let mut places = Places {
        found: Few::new(),
        same: (SAME * a.size().min(b.size())).max(2.0 * tolerance),
        out,
    };
    // Both as they are seen along the way out, with it as z: so how high a place is, and where it is
    // across, are its coordinates.
    let seen = out.transpose();
    let (a, b) = (&a.turned(seen), &b.turned(seen));
    let (through_a, through_b) = (a.lines(Vec3::Z), b.lines(Vec3::Z));
    let (rounding_a, rounding_b) = (a.own_rounding(), b.own_rounding());
    // No place is past these. A line just past where two steep sides of a shape meet goes through both
    // as much further out as the tolerance, and they cross above the shape.
    let (highest, lowest) = (b.support(Vec3::Z).z, a.support(Vec3::NEG_Z).z);

    // A place both cover, at `p`, which is on `a`'s underside, or on `b`'s top, `above` it: a corner of
    // one of them comes with where it is in that one's own frame, `own`.
    let mut place = |p: Vec3, on_a: bool, above: Option<f32>, own: Option<Vec3>| {
        // What it is on is as high as it there: on the side that faces the other, or it is over a place
        // of its own, as a corner on the far side of a thin plate. An edge along the way out is on both,
        // by a rounding, and its deeper end is the one that stays. For a corner, that is a rounding of
        // the shape's own size, in its own frame: by one of how far both reach, a line through a corner
        // on the outline of a body went into a steep side of it further down than counts as the same
        // place, on a floor 100 times the body's size, and the corner was left out.
        let ends = |of: &Lines<'_>, rounding: f32| match own {
            Some(own) => of.ends_from(own, rounding),
            None => of.ends(p, tolerance / 16.0),
        };
        let top = match above {
            Some(above) if ends(&through_b, rounding_b).1 > above + places.same => return,
            Some(above) => above,
            None => match through_b.through(p, tolerance) {
                Some((_, top)) => top.min(highest - p.z),
                None => return,
            },
        };
        let underside = match on_a {
            true if ends(&through_a, rounding_a).0 < -places.same => return,
            true => 0.0,
            false => match through_a.through(p, tolerance) {
                Some((underside, _)) => underside.max(lowest - p.z),
                None => return,
            },
        };
        let depth = top - underside;
        if depth >= -near - tolerance {
            places.add(p + Vec3::Z * top, depth);
        }
    };

    // What of `a` is further up than `b`'s top, or of `b` further down than `a`'s underside, is too
    // far from the other.
    let low = highest + near + tolerance;
    let high = lowest - near - tolerance;
    a.each_vertex(|p, own| {
        if p.z <= low {
            place(p, true, None, Some(own));
        }
    });
    b.each_vertex(|p, own| {
        if p.z >= high {
            place(p, false, Some(0.0), Some(own));
        }
    });

    let edges = |of: &Faceted<'_>, is_near: &dyn Fn(f32, f32) -> bool| {
        let mut edges: Few<Seen, 12> = Few::new();
        of.each_edge(|from, along| {
            let length_squared = along.length_squared();
            let across = along.truncate().length_squared();
            let edge = Seen {
                from,
                along,
                length_squared,
                slack: tolerance / across.sqrt(),
            };
            let is_seen = across > PARALLEL * PARALLEL * length_squared;
            edges.push_if(edge, is_seen & is_near(from.z, from.z + along.z));
        });
        edges
    };
    let of_a = edges(a, &|from, to| (from <= low) | (to <= low));
    let of_b = edges(b, &|from, to| (from >= high) | (to >= high));
    for e in of_a.as_slice() {
        for f in of_b.as_slice() {
            let (e_way, f_way) = (e.along.truncate(), f.along.truncate());
            let between = (f.from - e.from).truncate();
            let turn = e_way.perp_dot(f_way);
            // How far along each they cross, times how much they turn: less than 0 or more than all of
            // it, they don't. One branch for all, as no more than a few of the pairs cross.
            let size = turn.abs();
            let s = between.perp_dot(f_way) * turn.signum();
            let t = between.perp_dot(e_way) * turn.signum();
            let within = |x: f32, slack: f32| (-slack * size <= x) & (x <= (1.0 + slack) * size);
            let parallel = turn * turn <= PARALLEL * PARALLEL * e.length_squared * f.length_squared;
            if within(s, e.slack) & within(t, f.slack) & !parallel {
                // Not past the end of an edge that goes nearly along the way out, and by the place on
                // the other that is beside this one, which the rounding of `t` is off from where they
                // are nearly parallel.
                let p = e.from + e.along * (s / size).clamp(0.0, 1.0);
                let beside = (p - f.from).truncate().dot(f_way) / f_way.length_squared();
                let above = f.from.z + f.along.z * beside.clamp(0.0, 1.0) - p.z;
                if above >= -near - tolerance {
                    place(p, true, Some(above), None);
                }
            }
        }
    }
    places
}

// Points, balls, segments and capsules.

/// The touches of a segment rounded by a radius with another shape: at both ends of the part of it that
/// is no more than `near` from the shape, and where it is the deepest, if that is between them and
/// deeper than either.
///
/// `at` gives the touch of the ball at a place on the segment, from 0 at one end to 1 at the other,
/// if it is near enough, and `places` has each place where how deep it is can bend. None is more than
/// `most` deep, the whole segment's depth: so where an end of the part is, none between is looked at.
fn along(
    length: f32,
    same: f32,
    tolerance: f32,
    places: &mut [f32],
    most: f32,
    at: impl Fn(f32) -> Option<Touch>,
    each: &mut dyn FnMut(Touch),
) {
    places.sort_unstable_by(f32::total_cmp);
    let found = |s: f32| at(s).map(|touch| (s, touch));
    let Some((first_at, first)) = (places.iter().enumerate())
        .find_map(|(i, &s)| found(s).map(|place| (i, place)))
    else {
        return;
    };
    let rest = &places[first_at + 1..];
    let last = (rest.iter().enumerate().rev()).find_map(|(i, &s)| found(s).map(|place| (i, place)));
    let (last_at, last) = last.unwrap_or((0, first));
    let mut deepest = if last.1.depth > first.1.depth { last } else { first };
    if deepest.1.depth < most - tolerance {
        for place in rest[..last_at].iter().filter_map(|&s| found(s)) {
            if place.1.depth > deepest.1.depth {
                deepest = place;
            }
        }
    }
    let far = |(s, _): (f32, Touch), (t, _): (f32, Touch)| (s - t).abs() * length > same;
    let [first, last] = [first, last].map(|end| if far(end, deepest) { end } else { deepest });
    each(first.1);
    if far(first, last) {
        each(last.1);
    }
    let deeper = deepest.1.depth > first.1.depth.max(last.1.depth) + tolerance;
    if deeper && far(deepest, first) && far(deepest, last) {
        each(deepest.1);
    }
}

/// The touches of two segments, each rounded by a radius: points, balls, segments and capsules.
///
/// They are the balls of each that are nearest to one of the other's: an end of either against the
/// place on the other beside it, and where the two are the nearest, if that is between their ends and
/// deeper. An end that is past the other's end is left out, as that other end is beside a place
/// nearer to it, unless each is the other's nearest, as of two that lie end to end.
fn lines(
    a: [Vec3; 2],
    radius_a: f32,
    b: [Vec3; 2],
    radius_b: f32,
    near: f32,
    each: &mut dyn FnMut(Touch),
) {
    let (from, e, f) = (a[0] - b[0], a[1] - a[0], b[1] - b[0]);
    let radius = radius_a + radius_b;
    let reach = a[0].length() + e.length() + b[0].length() + f.length() + radius;
    let tolerance = ROUNDING * reach;
    let same = (SAME * (e.length().min(f.length()) + radius)).max(2.0 * tolerance);
    // The touch of the ball at `s` along `a` with the one at `t` along `b`, from 0 to 1.
    let pair = |s: f32, t: f32| {
        let q = f * t;
        let (distance, normal) = match length_and_direction(from + e * s - q) {
            Some(way) if way.0 > tolerance => way,
            // They cross, and part square on to both, or to the one there is.
            _ => (0.0, crossing(e, f)),
        };
        Touch {
            point: b[0] + q + normal * radius_b,
            normal,
            depth: radius - distance,
        }
    };
    let at_nearest = nearest_between(from, e, f);
    let nearest = pair(at_nearest.0, at_nearest.1);
    if nearest.depth < -near {
        return;
    }
    let is_one = |(s, t): (f32, f32), (u, v): (f32, f32)| {
        (s - u).abs() * e.length() + (t - v).abs() * f.length() <= same
    };
    let beside = |p: Vec3, along: Vec3| {
        let squared = along.length_squared();
        if squared > 0.0 { (p.dot(along) / squared).clamp(0.0, 1.0) } else { 0.0 }
    };
    let beside_a = |t: f32| beside(f * t - from, e);
    let beside_b = |s: f32| beside(from + e * s, f);
    let is_between = |x: f32| 0.0 < x && x < 1.0;

    let from_a = [0.0, 1.0].map(|s| {
        let t = beside_b(s);
        (is_between(t) || beside_a(t) == s).then_some((s, t))
    });
    let from_b = [0.0, 1.0].map(|t| {
        let s = beside_a(t);
        is_between(s).then_some((s, t))
    });
    let mut found: [Option<((f32, f32), Touch)>; 4] = [None; 4];
    for (k, &place) in from_a.iter().chain(&from_b).enumerate() {
        let Some(place) = place else {
            continue;
        };
        // Where the two cross beside an end, that end's own way out is further through.
        let touch = if is_one(place, at_nearest) { nearest } else { pair(place.0, place.1) };
        let is_new = |&(other, _): &((f32, f32), Touch)| !is_one(place, other);
        if touch.depth >= -near && found.iter().flatten().all(is_new) {
            found[k] = Some((place, touch));
        }
    }
    let ends = || found.iter().flatten().map(|&(_, touch)| touch);
    if ends().all(|touch| touch.depth + tolerance < nearest.depth) {
        each(nearest);
    }
    ends().for_each(each);
}

/// A unit vector square on to segments along `e` and `f`, which cross.
fn crossing(e: Vec3, f: Vec3) -> Vec3 {
    let squared = e.length_squared() * f.length_squared();
    let n = e.cross(f);
    match length_and_direction(n) {
        Some((length, normal)) if length * length > PARALLEL * PARALLEL * squared => normal,
        _ => across(if e == Vec3::ZERO { f } else { e }, Vec3::ZERO),
    }
}

/// The touches of a segment, `ends`, rounded by `radius`, with a box or a polyhedron.
fn line_on(
    ends: [Vec3; 2],
    radius: f32,
    b: &Faceted<'_>,
    near: f32,
    each: &mut dyn FnMut(Touch),
) {
    let [from, to] = ends;
    let e = to - from;
    let length = e.length();
    // No two places of theirs are further apart, and past that, a radius grown by `near` rounds away how
    // far they are.
    let reach = b.reach() + from.length() + length + radius;
    let near = near.min(reach);
    let grown = radius + near;
    if length <= 0.0 {
        if let Some((normal, depth)) = ball_way_out(from, grown, b) {
            let depth = depth - near;
            each(Touch {
                point: from - normal * (radius - depth),
                normal,
                depth,
            });
        }
        return;
    }
    let tolerance = ROUNDING * reach;
    let segment = Segment {
        origin: Vec3::ZERO,
        ends,
    };
    let way_out = match &b.form {
        Facets::Box(cuboid) => segment_cuboid_way_out(&segment, cuboid, grown),
        Facets::Poly(poly) => Rounded::Capsule(segment, grown, *poly).way_out(),
    };
    let Some((normal, depth)) = way_out else {
        return;
    };
    // The ball at a place on the segment: where its center is out of `b`, by the nearest point of
    // `b`, and where it is in it, by the way out of the whole, or each would have a way of its own.
    // So too where it is out on another side, as where the segment comes out below a thin plate.
    let through_b = b.lines(normal);
    let highest = b.support(normal).dot(normal);
    let at = |s: f32| {
        let p = from + e * s;
        let through = through_b.through(p, tolerance);
        // Straight over the highest that `b` is along the way out, no place of `b` is nearer.
        if let Some((_, out)) = through
            && p.dot(normal) - highest >= -out - 0.25 * tolerance
            && out < -tolerance
        {
            let depth = radius + out;
            return (depth >= -near - tolerance).then(|| Touch {
                point: p + normal * out,
                normal,
                depth: depth.max(-near),
            });
        }
        if let Some((own, depth)) = ball_way_out(p, grown + tolerance, b) {
            let depth = depth - near - tolerance;
            let distance = radius - depth;
            if distance > tolerance && own.dot(normal) > SAME_WAY {
                return Some(Touch {
                    point: p - own * distance,
                    normal: own,
                    depth: depth.max(-near),
                });
            }
        }
        // No place is deeper than the whole, but for how the faces meet where the ball is off `b`.
        let (_, out) = through?;
        let out = out.min(depth - near - radius);
        let depth = radius + out;
        (depth >= -near - tolerance).then(|| Touch {
            point: p + normal * out,
            normal,
            depth: depth.max(-near),
        })
    };

    let mut places: Few<f32, 16> = Few::new();
    places.push(0.0);
    places.push(1.0);
    let squared = length * length;
    let same = (SAME * (length + radius).min(b.size())).max(2.0 * tolerance);
    // A corner of `b` counts only where it is about the nearest, and so the furthest along the way out:
    // past an edge that goes nearly along the segment, the balls are as deep up to its end.
    let top = highest - 4.0 * same;
    b.each_vertex(|v, _| {
        let s = (v - from).dot(e) / squared;
        if v.dot(normal) >= top && s > 0.0 && s < 1.0 {
            places.push(s);
        }
    });
    let (u, w) = normal.any_orthonormal_pair();
    let seen = |p: Vec3| Vec2::new(p.dot(u), p.dot(w));
    let (at_a, way_a) = (seen(from), seen(e));
    let lowest = from.dot(normal).min(to.dot(normal)) - grown - tolerance;
    b.each_edge(|start, side| {
        let height = start.dot(normal);
        if height.max(height + side.dot(normal)) < lowest {
            return;
        }
        let way = seen(side);
        let turn = way_a.perp_dot(way);
        if turn * turn <= PARALLEL * PARALLEL * squared * side.length_squared() {
            return;
        }
        let between = seen(start) - at_a;
        let (s, t) = (between.perp_dot(way) / turn, between.perp_dot(way_a) / turn);
        let slack = tolerance / way.length();
        if s > 0.0 && s < 1.0 && -slack <= t && t <= 1.0 + slack {
            places.push(s);
        }
    });

    let mut any = false;
    along(length, same, tolerance, places.as_mut_slice(), depth - near, at, &mut |touch| {
        any = true;
        each(touch);
    });
    if !any {
        // Between those places, where each ball is a little further off than `near`: over an edge that
        // it lies nearly along, and crosses, as the crossing isn't one of them.
        let depth = depth - near;
        let segment = |dir: Vec3| if dir.dot(e) > 0.0 { to } else { from };
        let apart = (2.0 * tolerance - (radius - depth)).max(0.0);
        each(Touch {
            point: beside(&segment, &|dir| b.support(dir), normal, apart),
            normal,
            depth,
        });
    }
}

/// The way out of `b` for a ball at `p`, a unit vector, and how far: `None` if they are apart.
fn ball_way_out(p: Vec3, radius: f32, b: &Faceted<'_>) -> Option<(Vec3, f32)> {
    let cuboid = match &b.form {
        Facets::Box(cuboid) => cuboid,
        Facets::Poly(poly) => return Rounded::Ball(p, radius, *poly).way_out(),
    };
    let p = b.axes.transpose().mul_vec3(p - cuboid.center);
    let off = p - p.clamp(-cuboid.half, cuboid.half);
    if let Some((distance, normal)) = length_and_direction(off) {
        return (distance <= radius).then(|| (b.axes.mul_vec3(normal), radius - distance));
    }
    // In it: by its nearest face.
    let inside = cuboid.half - p.abs();
    let k = inside.min_position();
    let side = 1.0f32.copysign(p[k]);
    Some((b.axes.col(k) * side, radius + inside[k]))
}

// Any other pair.

/// The one touch of a pair that has no faces to tell more by, through the shapes' support
/// functions: where a cast at rest has them touch, or where they are nearest.
fn one<S1, S2, T1, T2>(
    a: &Collider<'_, S1, T1>,
    b: &Collider<'_, S2, T2>,
    origin: Vec3,
    near: f32,
    each: &mut dyn FnMut(Touch),
) where
    S1: Shape,
    S2: Shape,
    T1: Transformation3d,
    T2: Transformation3d,
{
    let (support_a, support_b) = (support_from(a, origin), own_support(b));
    if let Some(hit) = a.cast(b, Vec3::ZERO) {
        let normal = hit.normal;
        let depth = (support_b(normal) - support_a(-normal)).dot(normal);
        return each(Touch {
            point: hit.point - origin,
            normal,
            depth: depth.max(0.0),
        });
    }
    let nearest = nearest_to_origin(support_a, support_b);
    if let Some((v, on_b)) = nearest
        && let Some((distance, normal)) = length_and_direction(-v)
    {
        if distance <= near {
            each(Touch {
                point: on_b,
                normal,
                depth: -distance,
            });
        }
        return;
    }
    // Apart by the cast and not by GJK: they touch, or are no deeper in each other than the cast's
    // tolerance.
    if let Some((inward, depth)) = epa::touching(support_a, support_b, epa::EPA_MAX_ITERATIONS) {
        // EPA's vector pushes `b` away from `a`.
        let (normal, depth) = (-inward, depth.max(0.0));
        let tolerance = ROUNDING * (support_a(-normal).length() + support_b(normal).length());
        each(Touch {
            point: beside(&support_a, &support_b, normal, depth + 2.0 * tolerance),
            normal,
            depth,
        });
    }
}

/// The point of `b` nearest to `a`, once `a` is moved out of it along the unit vector `normal`, by
/// `apart`, so that they are only just apart.
fn beside(
    support_a: &dyn Fn(Vec3) -> Vec3,
    support_b: &dyn Fn(Vec3) -> Vec3,
    normal: Vec3,
    apart: f32,
) -> Vec3 {
    match nearest_to_origin(|dir| support_a(dir) + normal * apart, support_b) {
        Some((_, on_b)) => on_b,
        None => support_b(normal),
    }
}

/// A list that is on the stack while it is no longer than `N`, as nearly every pair's are.
struct Few<T, const N: usize> {
    first: [T; N],
    len: usize,
    /// All of them, once they are more than that.
    more: Vec<T>,
}

impl<T: Copy + Default, const N: usize> Few<T, N> {
    fn new() -> Self {
        Self {
            first: [T::default(); N],
            len: 0,
            more: Vec::new(),
        }
    }

    fn push(&mut self, item: T) {
        if self.len < N {
            self.first[self.len] = item;
        } else {
            if self.len == N {
                self.more.extend(self.first);
            }
            self.more.push(item);
        }
        self.len += 1;
    }

    /// The same, if it is to be kept, without a branch on that.
    fn push_if(&mut self, item: T, keep: bool) {
        if self.len < N {
            self.first[self.len] = item;
            self.len += usize::from(keep);
        } else if keep {
            self.push(item);
        }
    }

    fn as_slice(&self) -> &[T] {
        if self.len <= N { &self.first[..self.len] } else { &self.more }
    }

    fn as_mut_slice(&mut self) -> &mut [T] {
        if self.len <= N { &mut self.first[..self.len] } else { &mut self.more }
    }
}
