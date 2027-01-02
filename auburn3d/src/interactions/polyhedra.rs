//! A polyhedron against a point, a box, a segment or another polyhedron, by the separating axis
//! test: whether they overlap, the shortest move that parts them, the casts, and where a cast's
//! shapes touch, as for two turned boxes and a segment against a box, in [`separating_axes`].
//! Against a ball and a capsule, whether they overlap and the shortest move that parts them, by
//! the test of the core, a ball's center or a capsule's segment, where it is in the polyhedron,
//! and by GJK's distance where it isn't: see [`rounded_way_out`]. Their casts sweep the core
//! across the slabs of the polyhedron's faces, each widened by the radius, and on to its edges
//! and corners, rounded by it, where it doesn't touch a face as it enters the last slab: see
//! [`RoundedCast`]. `move_and_slide` takes them too, by [`grown`], with the skin on the radius.
//!
//! The axes are the polyhedron's faces' normals, the other shape's, if it has faces, and the cross
//! products of an edge of each, in the polyhedron's frame, or for two polyhedra in `b`'s: a
//! [`Poly3d`] keeps them beside its vertices, each plane and each line once, as
//! [`Features`]. Of the edges' cross products, only those whose edges' arcs cross on the sphere of
//! directions are faces of the set of the moves that put one shape onto the other (Gregorius, "The
//! Separating Axis Test between Convex Polyhedra", GDC 2013), and the others are left out: a box's
//! edges against a rock's, whose arcs cross about one box edge's circle in five, make about 30
//! axes, of about 140.
//!
//! A shape is taken where a uniform scale and a turn put it, and a polyhedron's span along an axis
//! is worked out over all its vertices, [`LANES`] at a time. So the test pays only for a polyhedron
//! no larger than a game's ramps and rocks: [`pays`] says which, and the rest go through the
//! shapes' support functions, as before.
//!
//! It is out of line, as only a polyhedron needs it, and each query takes it after an `if` on
//! [`Shape::POLYHEDRON`], so that rustc leaves it out of every other pair's code.

use crate::algorithm::toi::nearest_to_origin;
use crate::cast::{CastHit, direction_and_speed, from_span, is_at_rest, unit};
use crate::collider::Collider;
use crate::interactions::cast::{Cuboid, Form, Segment};
use crate::interactions::generic::length_and_direction;
use crate::interactions::separating_axes::{self, Axes, Facing, Frame, Placed, TOLERANCE};
use crate::shape::poly3d::{self, Features, LANES};
use crate::shape::{Poly3d, Primitive, Shape};
use crate::transformation::{Transformation3d, product, turned};
use crate::{Mat3, Quat, Vec2, Vec3};

/// Whether shapes `S1` and `S2` can be a polyhedron's pair, by [`Shape::POLYHEDRON`]: whether
/// either can be a polyhedron.
pub(super) const fn can_be_polyhedron<S1: Shape, S2: Shape>() -> bool {
    S1::POLYHEDRON.0 || S2::POLYHEDRON.0
}

/// [`Collider::collides`] for a polyhedron's pair that [`pays`]: `None` for any other pair.
#[inline(never)]
pub(super) fn collides<S1, S2, T1, T2>(a: Collider<'_, S1, T1>, b: Collider<'_, S2, T2>) -> Option<bool>
where
    S1: Shape,
    S2: Shape,
    T1: Transformation3d,
    T2: Transformation3d,
{
    use separating_axes::overlapping;
    if let Some((pair, _)) = rounded(&a, &b) {
        return Some(pair.way_out().is_some());
    }
    let (pair, _) = pair(&a, &b)?;
    Some(match pair {
        Pair::Point(p, b) => overlapping::<InPoly<PointIn>>(&p, &b),
        Pair::Box(c, b) => overlapping::<InPoly<BoxIn>>(&c, &b),
        Pair::Segment(s, b) => overlapping::<InPoly<SegmentIn>>(&s, &b),
        Pair::Polyhedra(p, b) => overlapping::<InPoly<PolyIn>>(&p, &b),
    })
}

/// [`Collider::penetrates`] for a polyhedron's pair that [`pays`]: `None` outside for any other
/// pair.
#[inline(never)]
pub(super) fn penetrates<S1, S2, T1, T2>(
    a: Collider<'_, S1, T1>,
    b: Collider<'_, S2, T2>,
) -> Option<Option<Vec3>>
where
    S1: Shape,
    S2: Shape,
    T1: Transformation3d,
    T2: Transformation3d,
{
    fn way_out<'a, A: InFrame<'a>>(a: &A::World, b: &Polyhedron<'a>) -> Option<Vec3> {
        let (normal, depth) = separating_axes::way_out::<InPoly<'a, A>>(a, b)?;
        Some(b.in_world(normal) * depth)
    }
    let (way_out, swapped) = if let Some((pair, swapped)) = rounded(&a, &b) {
        (pair.way_out().map(|(normal, depth)| normal * depth), swapped)
    } else {
        let (pair, swapped) = pair(&a, &b)?;
        let way_out = match pair {
            Pair::Point(p, b) => way_out::<PointIn>(&p, &b),
            Pair::Box(c, b) => way_out::<BoxIn>(&c, &b),
            Pair::Segment(s, b) => way_out::<SegmentIn>(&s, &b),
            Pair::Polyhedra(p, b) => way_out::<PolyIn>(&p, &b),
        };
        (way_out, swapped)
    };
    // Parting `b` from `a` by a move parts `a` from `b` by the opposite one.
    Some(way_out.map(|v| if swapped { -v } else { v }))
}

/// When `a`, moving at `vel`, overlaps `b`, over all of time, for a polyhedron's pair that
/// [`pays`] but a ball's and a capsule's, which [`Rounded`] casts: from when to when, `None`
/// inside if never, and `None` outside for any other pair.
fn span<S1, S2, T1, T2>(
    a: &Collider<'_, S1, T1>,
    b: &Collider<'_, S2, T2>,
    vel: Vec3,
) -> Option<Option<(f32, f32)>>
where
    S1: Shape,
    S2: Shape,
    T1: Transformation3d,
    T2: Transformation3d,
{
    use separating_axes::slabs;
    let (pair, swapped) = pair(a, b)?;
    // `b` moving at `-vel` is `a` moving at `vel`.
    let vel = if swapped { -vel } else { vel };
    let span = match pair {
        Pair::Point(p, b) => slabs::<InPoly<PointIn>>(&p, &b, vel),
        Pair::Box(c, b) => slabs::<InPoly<BoxIn>>(&c, &b, vel),
        Pair::Segment(s, b) => slabs::<InPoly<SegmentIn>>(&s, &b, vel),
        Pair::Polyhedra(p, b) => slabs::<InPoly<PolyIn>>(&p, &b, vel),
    };
    Some(span.map(|span| (span.entry, span.exit)))
}

/// [`Collider::toi`] for a polyhedron's pair that [`pays`], with `vel` as its three components:
/// `None` outside for any other pair. The casts take `vel` so, as the out-of-line copies in
/// [`cast`](super::cast) do.
#[inline(never)]
pub(super) fn toi<S1, S2, T1, T2>(
    a: Collider<'_, S1, T1>,
    b: Collider<'_, S2, T2>,
    x: f32,
    y: f32,
    z: f32,
) -> Option<Option<f32>>
where
    S1: Shape,
    S2: Shape,
    T1: Transformation3d,
    T2: Transformation3d,
{
    let vel = Vec3::new(x, y, z);
    if let Some((pair, swapped)) = rounded(&a, &b) {
        // `b` moving at `-vel` is `a` moving at `vel`.
        return Some(pair.toi(if swapped { -vel } else { vel }));
    }
    span(&a, &b, vel).map(from_span::toi)
}

/// [`Collider::toi_and_exit`] as [`toi`] has it.
#[inline(never)]
pub(super) fn toi_and_exit<S1, S2, T1, T2>(
    a: Collider<'_, S1, T1>,
    b: Collider<'_, S2, T2>,
    x: f32,
    y: f32,
    z: f32,
) -> Option<Option<(f32, f32)>>
where
    S1: Shape,
    S2: Shape,
    T1: Transformation3d,
    T2: Transformation3d,
{
    let vel = Vec3::new(x, y, z);
    if let Some((pair, swapped)) = rounded(&a, &b) {
        return Some(pair.toi_and_exit(if swapped { -vel } else { vel }));
    }
    span(&a, &b, vel).map(from_span::toi_and_exit)
}

/// [`Collider::cast`] as [`toi`] has it: when `a` and `b` first touch from now on, the normal of
/// the slab that `a` enters last, and where they touch, by [`contact_point`]. If they overlap
/// now, they part by the shortest move instead. A ball's and a capsule's pairs by
/// [`Rounded::hit`].
#[inline(never)]
pub(super) fn hit<S1, S2, T1, T2>(
    a: Collider<'_, S1, T1>,
    b: Collider<'_, S2, T2>,
    x: f32,
    y: f32,
    z: f32,
) -> Option<Option<CastHit>>
where
    S1: Shape,
    S2: Shape,
    T1: Transformation3d,
    T2: Transformation3d,
{
    fn hit_of<'a, A: InFrame<'a>>(
        a: &A::World,
        b: &Polyhedron<'a>,
        vel: Vec3,
    ) -> Option<(CastHit, Vec3)> {
        separating_axes::hit_by_slabs::<InPoly<'a, A>>(a, b, vel, |a, shift, normal| {
            contact_point(&A::new(a, b), b, shift, normal)
        })
    }
    let vel = Vec3::new(x, y, z);
    let (hit, swapped) = if let Some((pair, swapped)) = rounded(&a, &b) {
        (pair.hit(if swapped { -vel } else { vel }), swapped)
    } else {
        let (pair, swapped) = pair(&a, &b)?;
        let vel = if swapped { -vel } else { vel };
        let hit = match pair {
            Pair::Point(p, b) => hit_of::<PointIn>(&p, &b, vel),
            Pair::Box(c, b) => hit_of::<BoxIn>(&c, &b, vel),
            Pair::Segment(s, b) => hit_of::<SegmentIn>(&s, &b, vel),
            Pair::Polyhedra(p, b) => hit_of::<PolyIn>(&p, &b, vel),
        };
        (hit, swapped)
    };
    Some(hit.map(|(hit, shift)| {
        if swapped {
            // The other shape, moving at `-vel`, against the polyhedron, where it is: so the
            // polyhedron has moved the other way where they touch.
            CastHit {
                normal: -hit.normal,
                point: hit.point - shift,
                ..hit
            }
        } else {
            hit
        }
    }))
}

/// A polyhedron where its transformation puts it: where it puts its origin, how it turns it, and
/// how much it scales it, the same along every axis.
#[derive(Clone, Copy)]
pub(super) struct Polyhedron<'a> {
    pub(super) origin: Vec3,
    pub(super) rot: Quat,
    pub(super) scale: f32,
    pub(super) features: &'a Features,
}

impl<'a> Polyhedron<'a> {
    /// The polyhedron `shape` where `transformation` puts it, if it has volume and is scaled the
    /// same along every axis.
    pub(super) fn of<T: Transformation3d>(shape: &'a Poly3d, transformation: &T) -> Option<Self> {
        let features = shape.features()?;
        let (rot, scale) = transformation.rotation_and_scale()?;
        // Compared as bits, as a ball's scale is in `Form::of`.
        let uniform =
            scale.x.to_bits() == scale.y.to_bits() && scale.y.to_bits() == scale.z.to_bits();
        uniform.then(|| Self {
            origin: transformation.apply_to_origin(),
            rot,
            scale: scale.x,
            features,
        })
    }

    /// Whether it doesn't turn.
    #[inline]
    fn upright(&self) -> bool {
        self.rot.to_array() == Quat::IDENTITY.to_array()
    }

    /// The point `p` in its frame: from its origin, turned with it.
    ///
    /// It is inlined, as are [`upright`](Self::upright), [`Frame::turned_in`] and the cores'
    /// [`InFrame::new`]: the queries are monomorphized in a game's crate, which can only call a
    /// function that isn't generic unless it is `#[inline]`, and a point's `collides` stored the
    /// polyhedron for the call, and read it back. Inlined, it is a loop over the faces, which
    /// takes 15.8 ns against a ramp, where it took 31.5.
    #[inline]
    fn local(&self, p: Vec3) -> Vec3 {
        self.turned_in(p - self.origin)
    }

    /// How far it reaches along `axis`, in its frame, times its length: its least and its
    /// greatest.
    fn span(&self, axis: Vec3) -> (f32, f32) {
        let (lo, hi) = self.features.span(axis);
        scaled(self.scale, lo, hi)
    }

    /// Its size: how far it reaches along the axis of its frame it reaches the furthest along.
    fn size(&self) -> f32 {
        self.features.size * self.scale.abs()
    }

    /// How far a rounding of it is, by its size.
    fn tolerance(&self) -> f32 {
        TOLERANCE * self.size()
    }

    /// Its vertex that reaches the furthest along `dir`, in its frame: its support function, for
    /// GJK.
    pub(super) fn support(&self, dir: Vec3) -> Vec3 {
        let f = self.features;
        // Mirrored, the vertex that reaches the furthest the other way.
        let dir = self.scale * dir;
        let mut best = (f.vertex(0), f.vertex(0).dot(dir));
        for i in 1..f.count {
            let v = f.vertex(i);
            let along = v.dot(dir);
            if along > best.1 {
                best = (v, along);
            }
        }
        self.scale * best.0
    }

    /// Its vertices that reach the furthest along the unit vector `dir`, within a rounding: its
    /// face, edge or corner that faces `dir`, in its frame.
    fn facing(&self, dir: Vec3, points: &mut Points) {
        let f = self.features;
        let along = |i: usize| self.scale * f.vertex(i).dot(dir);
        let furthest = (0..f.count).map(along).fold(f32::NEG_INFINITY, f32::max);
        let tolerance = self.tolerance();
        for i in 0..f.count {
            if along(i) >= furthest - tolerance {
                points.push(self.scale * f.vertex(i));
            }
        }
    }
}

impl Placed for Polyhedron<'_> {
    fn moved(&self, shift: Vec3) -> Self {
        Self {
            origin: self.origin + shift,
            ..*self
        }
    }

    fn size(&self) -> f32 {
        Polyhedron::size(self)
    }
}

impl Frame for Polyhedron<'_> {
    #[inline]
    fn turned_in(&self, v: Vec3) -> Vec3 {
        if self.upright() {
            v
        } else {
            turned(self.rot.inverse(), v)
        }
    }

    fn in_world(&self, v: Vec3) -> Vec3 {
        if self.upright() { v } else { turned(self.rot, v) }
    }
}

/// The span from `lo` to `hi` of a shape scaled by `s`: the other way round if `s` mirrors it.
fn scaled(s: f32, lo: f32, hi: f32) -> (f32, f32) {
    let (lo, hi) = (s * lo, s * hi);
    if s < 0.0 { (hi, lo) } else { (lo, hi) }
}

/// A polyhedron's pair, with the polyhedron, or one of two, as `b`.
enum Pair<'a> {
    Point(Vec3, Polyhedron<'a>),
    Box(Cuboid, Polyhedron<'a>),
    Segment(Segment, Polyhedron<'a>),
    Polyhedra(Polyhedron<'a>, Polyhedron<'a>),
}

/// The pair of `a` and `b`, if it is a polyhedron's pair that [`pays`], with the polyhedron as
/// `b`, and whether that swaps them.
fn pair<'a, S1, S2, T1, T2>(
    a: &Collider<'a, S1, T1>,
    b: &Collider<'a, S2, T2>,
) -> Option<(Pair<'a>, bool)>
where
    S1: Shape,
    S2: Shape,
    T1: Transformation3d,
    T2: Transformation3d,
{
    let (pa, pb) = (a.shape.primitive(), b.shape.primitive());
    let (pair, swapped) = match (pa, pb) {
        (Primitive::Poly3d(p), Primitive::Poly3d(q)) => (
            Pair::Polyhedra(
                Polyhedron::of(p, a.transformation)?,
                Polyhedron::of(q, b.transformation)?,
            ),
            false,
        ),
        (_, Primitive::Poly3d(q)) => (with(Form::of(a), Polyhedron::of(q, b.transformation)?)?, false),
        (Primitive::Poly3d(p), _) => (with(Form::of(b), Polyhedron::of(p, a.transformation)?)?, true),
        _ => return None,
    };
    pays(&pair).then_some((pair, swapped))
}

/// The pair of the shape of form `form` and `poly`, if the test takes it: a capsule of no radius as its
/// segment, as [`rounded_with`] leaves it out.
#[cfg_attr(not(debug_assertions), inline(always))]
fn with(form: Form, poly: Polyhedron<'_>) -> Option<Pair<'_>> {
    Some(match form {
        Form::Point(p) => Pair::Point(p, poly),
        Form::Cuboid(c) => Pair::Box(c, poly),
        Form::Segment(s) => Pair::Segment(s, poly),
        Form::Rounded(c, 0.0) => Pair::Segment(core_segment(&c), poly),
        _ => return None,
    })
}

/// A capsule's segment, from its center to either end, as its box `core` has it.
#[cfg_attr(not(debug_assertions), inline(always))]
fn core_segment(core: &Cuboid) -> Segment {
    let end = core.in_world(core.half);
    Segment {
        origin: core.center,
        ends: [-end, end],
    }
}

/// A ball's or a capsule's pair with a polyhedron, `b`: the ball's center or the capsule's
/// segment, its radius, and the polyhedron.
pub(super) enum Rounded<'a> {
    Ball(Vec3, f32, Polyhedron<'a>),
    Capsule(Segment, f32, Polyhedron<'a>),
}

impl Rounded<'_> {
    /// The way out of `b` and how far, by [`rounded_way_out`]: `None` if they don't overlap.
    pub(super) fn way_out(&self) -> Option<(Vec3, f32)> {
        match self {
            Rounded::Ball(p, r, b) => rounded_way_out::<PointIn>(p, *r, b),
            Rounded::Capsule(s, r, b) => rounded_way_out::<SegmentIn>(s, *r, b),
        }
    }

    /// [`Collider::toi`] for the ball or the capsule, moving at `vel`, by [`rounded_toi`].
    fn toi(&self, vel: Vec3) -> Option<f32> {
        match self {
            Rounded::Ball(p, r, b) => rounded_toi::<PointIn>(p, *r, b, vel),
            Rounded::Capsule(s, r, b) => rounded_toi::<SegmentIn>(s, *r, b, vel),
        }
    }

    /// [`Collider::toi_and_exit`] for the ball or the capsule, moving at `vel`, by
    /// [`rounded_toi_and_exit`].
    fn toi_and_exit(&self, vel: Vec3) -> Option<(f32, f32)> {
        match self {
            Rounded::Ball(p, r, b) => rounded_toi_and_exit::<PointIn>(p, *r, b, vel),
            Rounded::Capsule(s, r, b) => rounded_toi_and_exit::<SegmentIn>(s, *r, b, vel),
        }
    }

    /// [`Collider::cast`] for the ball or the capsule, moving at `vel`, by [`rounded_cast`], with
    /// how far it has moved where they touch.
    pub(super) fn hit(&self, vel: Vec3) -> Option<(CastHit, Vec3)> {
        match self {
            Rounded::Ball(p, r, b) => rounded_cast::<PointIn>(p, *r, b, vel),
            Rounded::Capsule(s, r, b) => rounded_cast::<SegmentIn>(s, *r, b, vel),
        }
    }
}

/// The pair of `a` and `b`, if one is a ball or a capsule and the other a polyhedron, and the
/// test pays, with the polyhedron as `b`, and whether that swaps them.
///
/// Each query takes it before [`pair`], and rustc leaves it out of the other pairs' code, as their
/// forms are known by their shapes' types: with a ball and a capsule in [`Pair`], LLVM built a
/// box's forms in pieces before the test, which read them back whole, and box–rock `penetrates`
/// took 335 ns, to 320.
#[cfg_attr(not(debug_assertions), inline(always))]
fn rounded<'a, S1, S2, T1, T2>(
    a: &Collider<'a, S1, T1>,
    b: &Collider<'a, S2, T2>,
) -> Option<(Rounded<'a>, bool)>
where
    S1: Shape,
    S2: Shape,
    T1: Transformation3d,
    T2: Transformation3d,
{
    match (a.shape.primitive(), b.shape.primitive()) {
        (Primitive::Poly3d(_), Primitive::Poly3d(_)) => None,
        (_, Primitive::Poly3d(q)) => {
            Some((rounded_with(Form::of(a), || Polyhedron::of(q, b.transformation))?, false))
        }
        (Primitive::Poly3d(p), _) => {
            Some((rounded_with(Form::of(b), || Polyhedron::of(p, a.transformation))?, true))
        }
        _ => None,
    }
}

/// For `move_and_slide`, the pair of the moving shape, at its form `x`, grown by `skin`, and `b`,
/// if the shape is a point, a ball or a capsule, and `b` a polyhedron that the test takes: a point
/// grown by the skin is a ball of that radius, and a ball and a capsule take it on theirs.
pub(super) fn grown<'a, S: Shape, T: Transformation3d>(
    x: &Form,
    skin: f32,
    b: &Collider<'a, S, T>,
) -> Option<Rounded<'a>> {
    let Primitive::Poly3d(q) = b.shape.primitive() else {
        return None;
    };
    let x = match *x {
        Form::Point(p) => Form::Ball(p, skin),
        Form::Ball(p, r) => Form::Ball(p, r + skin),
        Form::Rounded(c, r) => Form::Rounded(c, r + skin),
        _ => return None,
    };
    rounded_with(x, || Polyhedron::of(q, b.transformation))
}

/// The pair of the shape of form `form`, if it is a ball or a capsule, and the polyhedron that
/// `poly` finds, if the test takes it.
///
/// Not a capsule of no radius: where its side touches an edge, the normal is the way between the two, as
/// long as the radius, and with none a rounding's. A ball of none touches by a face, whose normal it takes.
#[cfg_attr(not(debug_assertions), inline(always))]
fn rounded_with<'a>(
    form: Form,
    poly: impl FnOnce() -> Option<Polyhedron<'a>>,
) -> Option<Rounded<'a>> {
    match form {
        Form::Ball(p, r) => Some(Rounded::Ball(p, r, poly()?)),
        Form::Rounded(c, r) if r > 0.0 => {
            let poly = poly()?;
            // A segment's axes are its crossings with each of the polyhedron's edges.
            (poly.features.edges.len() <= MAX_EDGE_PAIRS).then_some(Rounded::Capsule(
                core_segment(&c),
                r,
                poly,
            ))
        }
        _ => None,
    }
}

/// The most vertices of a polyhedron that is `a` against another, which the test puts in `b`'s
/// frame at once.
const MAX_VERTICES: usize = 64;

/// The most pairs of an edge's direction of each shape that the test takes, a box having 3, a
/// segment and a capsule 1, and a point and a ball none: their cross products are the axes it may
/// test, each across every vertex. Random hulls under a `Transform3d`, against support functions: two of 6 vertices each,
/// about 144 pairs, take 0.4 to 0.8 times their time, two of 8, about 310, 1.1 times in `collides`
/// and 0.6 in the casts, and two of 10, about 550, 2.5 times in `collides`. A box against one of
/// 20 points, about 145 pairs, takes as long in `collides` and 0.3 to 0.5 times in the others, and
/// against one of 32, about 220, 1.3 times in `collides` and 0.4 to 0.6 in the others.
///
/// One limit for every query, so that a cast at rest takes the same test as `collides`, and the
/// two agree.
const MAX_EDGE_PAIRS: usize = 256;

/// Whether the separating axis test is faster than the support functions for `pair`, by
/// [`MAX_EDGE_PAIRS`].
fn pays(pair: &Pair<'_>) -> bool {
    let edges = |p: &Polyhedron<'_>| p.features.edges.len();
    match pair {
        Pair::Point(..) => true,
        Pair::Segment(_, b) => edges(b) <= MAX_EDGE_PAIRS,
        Pair::Box(_, b) => 3 * edges(b) <= MAX_EDGE_PAIRS,
        Pair::Polyhedra(a, b) => {
            a.features.xs.len() <= MAX_VERTICES && edges(a) * edges(b) <= MAX_EDGE_PAIRS
        }
    }
}

/// [`separating_axes::parting`] for box `a` and polyhedron `b`, if the test [`pays`]: `None` outside
/// if it doesn't.
pub(super) fn box_parting(
    a: &Cuboid,
    b: &Polyhedron<'_>,
    near: f32,
    tolerance: f32,
) -> Option<Option<(Vec3, f32)>> {
    pays(&Pair::Box(*a, *b))
        .then(|| separating_axes::parting::<InPoly<BoxIn>>(a, b, near, tolerance))
}

/// [`box_parting`] for polyhedra `a` and `b`.
pub(super) fn polyhedra_parting(
    a: &Polyhedron<'_>,
    b: &Polyhedron<'_>,
    near: f32,
    tolerance: f32,
) -> Option<Option<(Vec3, f32)>> {
    pays(&Pair::Polyhedra(*a, *b))
        .then(|| separating_axes::parting::<InPoly<PolyIn>>(a, b, near, tolerance))
}

/// Two shapes, `a` and polyhedron `b`, in `b`'s frame, with the axes that could separate them.
struct InPoly<'a, A> {
    a: A,
    b: Polyhedron<'a>,
}

impl<'a, A: InFrame<'a>> Axes for InPoly<'a, A> {
    type A = A::World;
    type B = Polyhedron<'a>;

    fn new(a: &A::World, b: &Polyhedron<'a>) -> Self {
        Self { a: A::new(a, b), b: *b }
    }

    /// `b`'s faces come first, then `a`'s, then the cross products of their edges, of those whose
    /// arcs cross.
    fn each_axis(
        &self,
        vel: Vec3,
        mut along: impl FnMut(Vec3, f32, f32, f32) -> Option<()>,
    ) -> Option<()> {
        self.each_face_axis(vel, &mut along)?;
        self.each_other_axis(vel, &mut along)
    }
}

impl<'a, A: InFrame<'a>> InPoly<'a, A> {
    /// The axes of `b`'s faces, unit vectors, as [`Axes::each_axis`] gives them.
    ///
    /// It and [`each_other_axis`](Self::each_other_axis) are inlined, so that `each_axis` is what
    /// it was before a ball's test took its halves apart: two polyhedra's took 494 instructions
    /// otherwise, to 472. Each takes `along` by reference and calls it, not the reference: as an
    /// `impl FnMut`, `each_axis` handed them a `&mut` of its own, which LLVM called out of line
    /// for each of `b`'s faces, and box–rock `penetrates` took 340 ns, to 322.
    #[cfg_attr(not(debug_assertions), inline(always))]
    fn each_face_axis(
        &self,
        vel: Vec3,
        along: &mut impl FnMut(Vec3, f32, f32, f32) -> Option<()>,
    ) -> Option<()> {
        let (a, b) = (&self.a, &self.b);
        for face in &b.features.faces {
            let axis = face.normal;
            let ((a_lo, a_hi), (b_lo, b_hi)) = (a.span(axis), scaled(b.scale, face.lo, face.hi));
            (*along)(axis, b_lo - a_hi, b_hi - a_lo, axis.dot(vel))?;
        }
        Some(())
    }

    /// The other axes, `a`'s faces' and the cross products of their edges, as
    /// [`Axes::each_axis`] gives them.
    #[cfg_attr(not(debug_assertions), inline(always))]
    fn each_other_axis(
        &self,
        vel: Vec3,
        along: &mut impl FnMut(Vec3, f32, f32, f32) -> Option<()>,
    ) -> Option<()> {
        let (a, b) = (&self.a, &self.b);
        let mut test = |axis: Vec3, (a_lo, a_hi): (f32, f32), (b_lo, b_hi): (f32, f32)| {
            (*along)(axis, b_lo - a_hi, b_hi - a_lo, axis.dot(vel))
        };
        a.each_face(|axis, span| test(axis, span, b.span(axis)))?;
        a.each_edge(|dir, arc| {
            for edge in &b.features.edges {
                let crosses = if A::WHOLE_CIRCLES {
                    edge.meets(dir)
                } else {
                    edge.crosses(dir, arc)
                };
                let axis = edge.dir.cross(dir);
                // Two parallel edges' axis, along which the shapes always overlap.
                if crosses && axis != Vec3::ZERO {
                    test(axis, a.span(axis), b.span(axis))?;
                }
            }
            Some(())
        })
    }
}

/// A shape in a polyhedron's frame, as the separating axis test takes it.
trait InFrame<'a>: Sized {
    /// The shape where its transformation puts it.
    type World: Placed;

    /// Whether each of its edges' arcs is the whole circle, as a box's and a segment's are, so
    /// that the other's arc alone says whether they cross.
    const WHOLE_CIRCLES: bool;

    /// Whether it is a point, which touches another shape where it is.
    const POINT: bool = false;

    fn new(a: &Self::World, b: &Polyhedron<'a>) -> Self;

    /// How far it reaches along `axis`, times its length: its least and its greatest.
    fn span(&self, axis: Vec3) -> (f32, f32);

    /// Each of its faces' normals, with its span along it, to `along` until it gives `None`,
    /// which this gives too.
    fn each_face(&self, along: impl FnMut(Vec3, (f32, f32)) -> Option<()>) -> Option<()>;

    /// Each of its edges' directions, with its arc, as [`Edge`](crate::shape::poly3d::Edge) has
    /// them, as [`each_face`](Self::each_face) gives its faces.
    fn each_edge(&self, along: impl FnMut(Vec3, [Vec3; 2]) -> Option<()>) -> Option<()>;

    /// Its points that reach the furthest along the unit vector `dir`, within a rounding: its
    /// face, edge or corner that faces `dir`.
    fn facing(&self, dir: Vec3, points: &mut Points);

    /// Its point that reaches the furthest along `dir`, for GJK.
    fn support(&self, dir: Vec3) -> Vec3;

    /// How far a rounding of it is, by its size.
    fn tolerance(&self) -> f32;
}

/// A point, in a polyhedron's frame.
struct PointIn(Vec3);

impl<'a> InFrame<'a> for PointIn {
    type World = Vec3;
    const WHOLE_CIRCLES: bool = true;
    const POINT: bool = true;

    #[inline]
    fn new(p: &Vec3, b: &Polyhedron<'a>) -> Self {
        Self(b.local(*p))
    }

    fn span(&self, axis: Vec3) -> (f32, f32) {
        let d = self.0.dot(axis);
        (d, d)
    }

    fn each_face(&self, _: impl FnMut(Vec3, (f32, f32)) -> Option<()>) -> Option<()> {
        Some(())
    }

    fn each_edge(&self, _: impl FnMut(Vec3, [Vec3; 2]) -> Option<()>) -> Option<()> {
        Some(())
    }

    fn facing(&self, _: Vec3, points: &mut Points) {
        points.push(self.0);
    }

    fn support(&self, _: Vec3) -> Vec3 {
        self.0
    }

    fn tolerance(&self) -> f32 {
        0.0
    }
}

/// A segment, in a polyhedron's frame: its ends.
struct SegmentIn([Vec3; 2]);

impl<'a> InFrame<'a> for SegmentIn {
    type World = Segment;
    const WHOLE_CIRCLES: bool = true;

    #[inline]
    fn new(s: &Segment, b: &Polyhedron<'a>) -> Self {
        // From `b`'s origin to the segment's first, so that it is as precise far from the world's
        // origin as near it.
        let from = s.origin - b.origin;
        Self(s.ends.map(|p| b.turned_in(from + p)))
    }

    fn span(&self, axis: Vec3) -> (f32, f32) {
        let [p, q] = self.0.map(|p| p.dot(axis));
        (p.min(q), p.max(q))
    }

    fn each_face(&self, _: impl FnMut(Vec3, (f32, f32)) -> Option<()>) -> Option<()> {
        Some(())
    }

    /// Its one edge, whose arc is the whole circle.
    fn each_edge(&self, mut along: impl FnMut(Vec3, [Vec3; 2]) -> Option<()>) -> Option<()> {
        let [p, q] = self.0;
        along(q - p, [Vec3::ZERO; 2])
    }

    fn facing(&self, dir: Vec3, points: &mut Points) {
        let [p, q] = self.0;
        let (dp, dq) = (p.dot(dir), q.dot(dir));
        let tolerance = self.tolerance();
        if dp >= dq - tolerance {
            points.push(p);
        }
        if dq >= dp - tolerance {
            points.push(q);
        }
    }

    fn support(&self, dir: Vec3) -> Vec3 {
        let [p, q] = self.0;
        if (q - p).dot(dir) > 0.0 { q } else { p }
    }

    fn tolerance(&self) -> f32 {
        let [p, q] = self.0;
        TOLERANCE * (q - p).length()
    }
}

/// A box, in a polyhedron's frame: its center, its axes, and its half size along them.
struct BoxIn {
    center: Vec3,
    axes: Mat3,
    half: Vec3,
}

impl<'a> InFrame<'a> for BoxIn {
    type World = Cuboid;
    const WHOLE_CIRCLES: bool = true;

    fn new(c: &Cuboid, b: &Polyhedron<'a>) -> Self {
        Self {
            center: b.local(c.center),
            axes: Mat3::from_quat(product(b.rot.inverse(), c.rot)),
            half: c.half,
        }
    }

    fn span(&self, axis: Vec3) -> (f32, f32) {
        let d = self.center.dot(axis);
        let axes = self.axes;
        let along = Vec3::new(axes.x_axis.dot(axis), axes.y_axis.dot(axis), axes.z_axis.dot(axis));
        let reach = self.half.dot(along.abs());
        (d - reach, d + reach)
    }

    fn each_face(&self, mut along: impl FnMut(Vec3, (f32, f32)) -> Option<()>) -> Option<()> {
        for axis in [self.axes.x_axis, self.axes.y_axis, self.axes.z_axis] {
            along(axis, self.span(axis))?;
        }
        Some(())
    }

    /// Its three directions, each of four edges, whose arcs make the whole circle.
    fn each_edge(&self, mut along: impl FnMut(Vec3, [Vec3; 2]) -> Option<()>) -> Option<()> {
        for axis in [self.axes.x_axis, self.axes.y_axis, self.axes.z_axis] {
            along(axis, [Vec3::ZERO; 2])?;
        }
        Some(())
    }

    fn facing(&self, dir: Vec3, points: &mut Points) {
        let facing = Facing::of(self.half, self.axes.transpose().mul_vec3(dir));
        let (corners, count) = facing.corners(self.half);
        for &corner in &corners[..count] {
            points.push(self.center + self.axes.mul_vec3(corner));
        }
    }

    fn support(&self, dir: Vec3) -> Vec3 {
        let along = self.axes.transpose().mul_vec3(dir);
        let corner = Vec3::select(along.cmpge(Vec3::ZERO), self.half, -self.half);
        self.center + self.axes.mul_vec3(corner)
    }

    fn tolerance(&self) -> f32 {
        TOLERANCE * self.half.max_element()
    }
}

/// A polyhedron that is `a`, in `b`'s frame: its vertices, put there, and what turns its own
/// frame into `b`'s, and moves its origin there.
struct PolyIn<'a> {
    xs: [f32; MAX_VERTICES],
    ys: [f32; MAX_VERTICES],
    zs: [f32; MAX_VERTICES],
    turn: Mat3,
    offset: Vec3,
    a: Polyhedron<'a>,
}

impl PolyIn<'_> {
    fn len(&self) -> usize {
        self.a.features.xs.len()
    }
}

impl<'a> InFrame<'a> for PolyIn<'a> {
    type World = Polyhedron<'a>;
    const WHOLE_CIRCLES: bool = false;

    fn new(a: &Polyhedron<'a>, b: &Polyhedron<'a>) -> Self {
        let f = a.features;
        let turn = Mat3::from_quat(product(b.rot.inverse(), a.rot));
        let offset = b.local(a.origin);
        let mut at = Self {
            xs: [0.0; MAX_VERTICES],
            ys: [0.0; MAX_VERTICES],
            zs: [0.0; MAX_VERTICES],
            turn,
            offset,
            a: *a,
        };
        for i in 0..f.xs.len() {
            let v = turn.mul_vec3(a.scale * f.vertex(i)) + offset;
            (at.xs[i], at.ys[i], at.zs[i]) = (v.x, v.y, v.z);
        }
        at
    }

    fn span(&self, axis: Vec3) -> (f32, f32) {
        let n = self.len();
        poly3d::span(&self.xs[..n], &self.ys[..n], &self.zs[..n], axis)
    }

    fn each_face(&self, mut along: impl FnMut(Vec3, (f32, f32)) -> Option<()>) -> Option<()> {
        for face in &self.a.features.faces {
            let axis = self.turn.mul_vec3(face.normal);
            let (lo, hi) = scaled(self.a.scale, face.lo, face.hi);
            let d = self.offset.dot(axis);
            along(axis, (lo + d, hi + d))?;
        }
        Some(())
    }

    fn each_edge(&self, mut along: impl FnMut(Vec3, [Vec3; 2]) -> Option<()>) -> Option<()> {
        for edge in &self.a.features.edges {
            let arc = edge.arc.map(|m| self.turn.mul_vec3(m));
            along(self.turn.mul_vec3(edge.dir), arc)?;
        }
        Some(())
    }

    fn facing(&self, dir: Vec3, points: &mut Points) {
        let count = self.a.features.count;
        let along = |i: usize| Vec3::new(self.xs[i], self.ys[i], self.zs[i]).dot(dir);
        let furthest = (0..count).map(along).fold(f32::NEG_INFINITY, f32::max);
        let tolerance = self.tolerance();
        for i in 0..count {
            if along(i) >= furthest - tolerance {
                points.push(Vec3::new(self.xs[i], self.ys[i], self.zs[i]));
            }
        }
    }

    fn support(&self, dir: Vec3) -> Vec3 {
        let vertex = |i: usize| Vec3::new(self.xs[i], self.ys[i], self.zs[i]);
        let mut best = (vertex(0), vertex(0).dot(dir));
        for i in 1..self.a.features.count {
            let along = vertex(i).dot(dir);
            if along > best.1 {
                best = (vertex(i), along);
            }
        }
        best.0
    }

    fn tolerance(&self) -> f32 {
        self.a.tolerance()
    }
}

/// The core of a ball or a capsule, its center or its segment, in a polyhedron's frame, which GJK
/// takes by its support function, and [`RoundedCast`] by how far it reaches along the polyhedron's
/// faces' normals, where it meets the polyhedron, and when it reaches its edges and corners.
trait CoreIn<'a>: InFrame<'a> {
    /// The core moved by `shift`.
    fn moved(&self, shift: Vec3) -> Self;

    /// How long it is: 0 for a point, and a segment's length.
    fn length(&self) -> f32;

    /// How far from `b`'s origin it reaches, along the axis of `b`'s frame it reaches the
    /// furthest along: what a rounding of where it is goes by.
    fn far(&self) -> f32;

    /// How far it reaches along `axis`, times its length, as [`InFrame::span`] has it, for
    /// [`LANES`] at a time.
    fn reach(&self, axis: Vec3) -> (f32, f32);

    /// Where it meets polyhedron `b`, if it does, the middle of where: in every face's slab, each
    /// widened by `tolerance`, if `across` is `None`. If it is `b`'s face `face`, whose unit normal
    /// out of `b` is `normal`, where it meets that face: where it is within `tolerance` of the
    /// face's plane, moved onto it, in every other slab, widened by a few roundings on the side
    /// that faces the way the face does ([`widened`]).
    ///
    /// Widened by `tolerance` instead, the other slabs reach past the sharp edge of a sliver,
    /// between the face and the one nearly opposite, by that over the angle between their planes:
    /// a capsule's segment met one 2.4e-3 past such an edge, where the planes are 0.02 rad apart,
    /// and the cast took that for the point, where the capsule touches the edge a little later.
    ///
    /// Inlined into its four calls, as called, it read the core back through memory.
    fn meets(&self, b: &Polyhedron<'a>, tolerance: f32, across: Option<(Vec3, usize)>) -> Option<Vec3>;

    /// How far it goes along the unit vector `dir`, from now on, until it first comes within
    /// `radius` of one of `b`'s edges or corners, or of one of its own with one of `b`'s, but for
    /// their faces: the edges and the corners of the set of the moves that put it onto `b`, and its
    /// faces across a capsule's segment and an edge of `b`. With that, the contact's unit normal out
    /// of `b`, and the point of `b` where they touch. `None` if never.
    fn edges_touch(&self, dir: Vec3, radius: f32, b: &Polyhedron<'a>) -> Option<(f32, Vec3, Vec3)>;
}

impl<'a> CoreIn<'a> for PointIn {
    fn moved(&self, shift: Vec3) -> Self {
        Self(self.0 + shift)
    }

    fn length(&self) -> f32 {
        0.0
    }

    fn far(&self) -> f32 {
        self.0.abs().max_element()
    }

    #[cfg_attr(not(debug_assertions), inline(always))]
    fn reach(&self, axis: Vec3) -> (f32, f32) {
        let d = self.0.dot(axis);
        (d, d)
    }

    #[cfg_attr(not(debug_assertions), inline(always))]
    fn meets(&self, b: &Polyhedron<'a>, tolerance: f32, across: Option<(Vec3, usize)>) -> Option<Vec3> {
        let mut p = self.0;
        if let Some((normal, face)) = across {
            let gap = normal.dot(p) - b.reach(normal, face);
            if gap.abs() > tolerance {
                return None;
            }
            p -= normal * gap;
        }
        let rounding = rounding(self, b);
        let ([nx, ny, nz], lo, hi) = b.faces();
        let s = b.scale;
        let mut inside = [true; LANES];
        for c in 0..lo.len() {
            for k in 0..LANES {
                let n = Vec3::new(nx[c][k], ny[c][k], nz[c][k]);
                let d = n.dot(p);
                let (below, above) = widened(tolerance, rounding, across, n, c * LANES + k);
                inside[k] &= (s * lo[c][k] - below <= d) & (d <= s * hi[c][k] + above);
            }
        }
        inside.iter().all(|&inside| inside).then_some(p)
    }

    fn edges_touch(&self, dir: Vec3, radius: f32, b: &Polyhedron<'a>) -> Option<(f32, Vec3, Vec3)> {
        let (along, near) = point_edges_touch(self.0, dir, radius, b);
        let at = self.0 + dir * along;
        let (on_b, way) = b.way_from(near, at, rounding(self, b));
        along.is_finite().then(|| (along, unit(way).unwrap_or(-dir), on_b))
    }
}

impl<'a> CoreIn<'a> for SegmentIn {
    fn moved(&self, shift: Vec3) -> Self {
        Self(self.0.map(|p| p + shift))
    }

    fn length(&self) -> f32 {
        let [p, q] = self.0;
        (q - p).length()
    }

    fn far(&self) -> f32 {
        let [p, q] = self.0;
        p.abs().max(q.abs()).max_element()
    }

    #[cfg_attr(not(debug_assertions), inline(always))]
    fn reach(&self, axis: Vec3) -> (f32, f32) {
        let [p, q] = self.0.map(|p| p.dot(axis));
        if p < q { (p, q) } else { (q, p) }
    }

    /// The part of it in each of `b`'s faces' slabs, as a box's edge is clipped to a face.
    #[cfg_attr(not(debug_assertions), inline(always))]
    fn meets(&self, b: &Polyhedron<'a>, tolerance: f32, across: Option<(Vec3, usize)>) -> Option<Vec3> {
        let [mut p, mut q] = self.0;
        // From `p`, as a fraction of the way to `q`.
        let (mut from, mut to) = (0.0f32, 1.0f32);
        if let Some((normal, face)) = across {
            // Within `tolerance` of the plane, and moved onto it, which keeps the fractions.
            let plane = b.reach(normal, face);
            let [gap_p, gap_q] = [p, q].map(|p| normal.dot(p) - plane);
            let slope = gap_q - gap_p;
            let (u, w) = ((-tolerance - gap_p) / slope, (tolerance - gap_p) / slope);
            let (u, w) = if u < w { (u, w) } else { (w, u) };
            let (u, w) = if slope == 0.0 {
                let all = if gap_p.abs() <= tolerance { f32::INFINITY } else { f32::NEG_INFINITY };
                (-all, all)
            } else {
                (u, w)
            };
            (from, to) = (from.max(u), to.min(w));
            (p, q) = (p - normal * gap_p, q - normal * gap_q);
        }
        let rounding = rounding(self, b);
        let e = q - p;
        let ([nx, ny, nz], lo, hi) = b.faces();
        let s = b.scale;
        let (mut from, mut to) = ([from; LANES], [to; LANES]);
        for c in 0..lo.len() {
            for k in 0..LANES {
                let n = Vec3::new(nx[c][k], ny[c][k], nz[c][k]);
                let (d, slope) = (n.dot(p), n.dot(e));
                let (below, above) = widened(tolerance, rounding, across, n, c * LANES + k);
                let (lo, hi) = (s * lo[c][k] - below - d, s * hi[c][k] + above - d);
                let (u, w) = (lo / slope, hi / slope);
                let (u, w) = if u < w { (u, w) } else { (w, u) };
                // Square on to the normal, in the slab all along, or nowhere.
                let within = (lo <= 0.0) & (hi >= 0.0);
                let all = if within { f32::INFINITY } else { f32::NEG_INFINITY };
                let (u, w) = if slope == 0.0 { (-all, all) } else { (u, w) };
                from[k] = if u > from[k] { u } else { from[k] };
                to[k] = if w < to[k] { w } else { to[k] };
            }
        }
        let from = from.into_iter().fold(f32::NEG_INFINITY, f32::max);
        let to = to.into_iter().fold(f32::INFINITY, f32::min);
        (from <= to).then(|| p + e * (0.5 * (from + to)))
    }

    /// Its ends against `b`'s edges and corners, as a point's, `b`'s corners against its side, each
    /// moving the other way, against it as it stands, and its side against `b`'s edges'.
    ///
    /// Where its side reaches an edge nearly along it, its nearest point to the edge moves far
    /// along it for a little change in the gap, and the touch of its end, or of the edge's corner,
    /// comes no more than a rounding later, with a normal turned by up to the square root of that
    /// over the radius. Rounding can put it first, and this takes what is first: a cast holds the
    /// normal to what makes it right, by [`RoundedCast::held`].
    fn edges_touch(&self, dir: Vec3, radius: f32, b: &Polyhedron<'a>) -> Option<(f32, Vec3, Vec3)> {
        let [p, q] = self.0;
        let e = q - p;
        let [(at_p, near_p), (at_q, near_q)] = [p, q].map(|end| point_edges_touch(end, dir, radius, b));
        let (by_corner, corner) = corners_touch_side(p, e, -dir, radius, b);
        let (by_side, side) = sides_touch_side(p, e, dir, radius, b);
        let along = at_p.min(at_q).min(by_corner).min(by_side);
        if !along.is_finite() {
            return None;
        }
        let from = p + dir * along;
        let rounding = rounding(self, b);
        let (on_b, way) = if along == by_side {
            let (start, edge) = b.side(side);
            let (on_b, on_core) = nearest_between(start, edge, from, e);
            // Between the ends of both, across both: across the edge, and then across what of
            // the segment is across the edge, which leaves it so. From the edge's end, across
            // the segment alone.
            let way = on_core - on_b;
            let part = part_along(way, edge, rounding);
            let back = if part.is_some() { e.dot(edge) / edge.length_squared() } else { 0.0 };
            let way = way - edge * part.unwrap_or(0.0);
            (on_b, across(way, e - edge * back, rounding))
        } else if along == by_corner {
            let corner = b.corner(corner);
            let u = ((corner - from).dot(e) / e.length_squared()).clamp(0.0, 1.0);
            (corner, across(from + e * u - corner, e, rounding))
        } else {
            let (end, near) = if along == at_p { (p, near_p) } else { (q, near_q) };
            b.way_from(near, end + dir * along, rounding)
        };
        Some((along, unit(way).unwrap_or(-dir), on_b))
    }
}

/// How far [`CoreIn::meets`] widens the slab across face `face`, whose normal is `n`, below and
/// above: by `tolerance` if it is the face of `across`, or if that is `None`. Any other, by
/// `rounding`, on the side of it that faces the way the face of `across` does.
///
/// A wall whose corners were rounded far from its middle has two faces on a side, in one plane but
/// for a rounding. The core, moved onto the plane of the one whose slab it entered last, was up to
/// 9e-8 past the other's, and moved onto the other's, past the first's: it touched neither, and as
/// the edges and corners were nowhere near, a walker went through a tent's side with no hit.
///
/// The slab's other side isn't widened, as a sliver's other face is there: past the sharp edge
/// between the two by the rounding over their angle, the core would be off the sliver by as much.
///
/// A select for each of the two, so that LLVM takes the lanes at once: by a `match` on `across`, a
/// ball's casts took 1.09 to 1.19 times as long, and with one `if` that picked both, a capsule's
/// 1.05 to 1.18 times.
#[cfg_attr(not(debug_assertions), inline(always))]
fn widened(
    tolerance: f32,
    rounding: f32,
    across: Option<(Vec3, usize)>,
    n: Vec3,
    face: usize,
) -> (f32, f32) {
    let (facing, across) = across.unwrap_or((Vec3::ZERO, usize::MAX));
    let wide = (across == usize::MAX) | (across == face);
    let up = n.dot(facing) > 0.0;
    let (below, above) = (if up { 0.0 } else { rounding }, if up { rounding } else { 0.0 });
    (if wide { tolerance } else { below }, if wide { tolerance } else { above })
}

/// How far off a face's plane [`CoreIn::meets`] has the core for having moved it onto the plane,
/// and how much of a way from an edge [`across`] takes for rounding: a few roundings of how far the
/// core and the polyhedron `b` reach from `b`'s origin. Half of one of `b`'s size was enough for a
/// capsule as long as `b`, and 16 did no harm.
#[cfg_attr(not(debug_assertions), inline(always))]
fn rounding<'a>(core: &impl CoreIn<'a>, b: &Polyhedron<'a>) -> f32 {
    4.0 * f32::EPSILON * b.size().max(core.far())
}

/// One of a polyhedron's edges, by its place in [`Features::segments`], or one of its corners, by
/// its vertex's.
#[derive(Clone, Copy)]
enum Near {
    Side(usize),
    Corner(usize),
}

impl Polyhedron<'_> {
    /// Its faces, [`LANES`] at a time, by their normals' x, y and z, and how far it reaches along
    /// each, its least and its greatest, before its scale: the other way round if it mirrors it.
    fn faces(&self) -> ([Lanes<'_>; 3], Lanes<'_>, Lanes<'_>) {
        let faces = &self.features.face_lanes;
        let (lo, hi) = if self.scale < 0.0 {
            (&faces.hi, &faces.lo)
        } else {
            (&faces.lo, &faces.hi)
        };
        (faces.normal.each_ref().map(|v| lanes(v)), lanes(lo), lanes(hi))
    }

    /// How far it reaches along `normal`, one way or the other along face `face`'s, in its frame:
    /// to the face, if that is the face's normal.
    fn reach(&self, normal: Vec3, face: usize) -> f32 {
        let f = self.features.faces[face];
        let (lo, hi) = scaled(self.scale, f.lo, f.hi);
        if normal.dot(f.normal) > 0.0 { hi } else { -lo }
    }

    /// Its vertex `i`, in its frame.
    fn corner(&self, i: usize) -> Vec3 {
        self.scale * self.features.vertex(i)
    }

    /// Its edge `k`, in its frame: its first end, and the vector to its second.
    fn side(&self, k: usize) -> (Vec3, Vec3) {
        let (from, e) = self.features.segments.get(k);
        (self.scale * from, self.scale * e)
    }

    /// The point of its edge or corner `near` nearest to `p`, in its frame, and the way from it to
    /// `p`, [`across`] the edge, for a `rounding` of where they are.
    fn way_from(&self, near: Near, p: Vec3, rounding: f32) -> (Vec3, Vec3) {
        match near {
            Near::Corner(i) => (self.corner(i), p - self.corner(i)),
            Near::Side(k) => {
                let (from, e) = self.side(k);
                let on = from + e * ((p - from).dot(e) / e.length_squared()).clamp(0.0, 1.0);
                (on, across(p - on, e, rounding))
            }
        }
    }

    /// A point `p`, a unit vector `dir` and a `radius` in its frame, in the frame of its features,
    /// which its scale scales: a mirror turns the unit vector round.
    fn unscaled(&self, p: Vec3, dir: Vec3, radius: f32) -> (Vec3, Vec3, f32) {
        let s = self.scale;
        (p / s, dir * s.signum(), radius / s.abs())
    }
}

/// `way`, between a point of a segment along `e` and the point of another shape nearest it, less
/// its part along the segment, if that is no longer than `rounding`.
///
/// Between the segment's ends, the way is square to it, and what it has along it is the rounding
/// of where the two points are. That turns a normal, as long as a ball's radius, by it over the
/// radius, and tips the plane across it by that times the segment's length: for a ball at an edge
/// of a polyhedron 100 times its size, by more than the cast's tolerance in 1 touch of 7. A longer
/// part is the way from the segment's end, and stays.
#[cfg_attr(not(debug_assertions), inline(always))]
fn across(way: Vec3, e: Vec3, rounding: f32) -> Vec3 {
    way - e * part_along(way, e, rounding).unwrap_or(0.0)
}

/// How many times `e`, a segment's vector, `way` has along it, if that part is shorter than
/// `rounding`, which [`across`] takes out: `None` if it is longer, or the segment has no length.
#[cfg_attr(not(debug_assertions), inline(always))]
fn part_along(way: Vec3, e: Vec3, rounding: f32) -> Option<f32> {
    // The part's length, times the segment's.
    let (along, length_squared) = (way.dot(e), e.length_squared());
    (along * along < rounding * rounding * length_squared).then_some(along / length_squared)
}

/// The points nearest each other of the segment from `p` along `e` and the one from `q` along `f`,
/// each kept to its segment, for segments that aren't parallel: the first's and the second's.
///
/// Where they are along the second comes from its part across the first, as [`sides_touch_side`]
/// has it, whatever the angle between them.
fn nearest_between(p: Vec3, e: Vec3, q: Vec3, f: Vec3) -> (Vec3, Vec3) {
    let w = q - p;
    let inverse = 1.0 / e.length_squared();
    let (at, rate) = (e.dot(w) * inverse, e.dot(f) * inverse);
    let (w_across, f_across) = (w - e * at, f - e * rate);
    let v = -w_across.dot(f_across) / f_across.length_squared();
    // Parallel, by rounding here alone, every point between the ends is as near.
    let v = if v.is_finite() { v.clamp(0.0, 1.0) } else { 0.0 };
    // The first's nearest to the second's, and the second's nearest to that.
    let u = (at + v * rate).clamp(0.0, 1.0);
    let v = ((e * u - w).dot(f) / f.length_squared()).clamp(0.0, 1.0);
    (p + e * u, q + f * v)
}

/// How far point `p` goes along the unit vector `dir`, from now on, until it first comes within
/// `radius` of one of polyhedron `b`'s edges or corners, in its frame, and which: infinite if
/// never, and 0 if it is within it now.
///
/// Each edge and corner is a quadratic, [`side_entry`] and [`ball_entry`], with no branch, worked
/// out [`LANES`] at a time, as a polyhedron's span along an axis is, and the first picked by a
/// select. With a branch for each, on random paths, each use took about 0.5 µs for a ball against
/// a ramp.
fn point_edges_touch(p: Vec3, dir: Vec3, radius: f32, b: &Polyhedron<'_>) -> (f32, Near) {
    let (p, dir, radius) = b.unscaled(p, dir, radius);
    let r2 = radius * radius;
    let f = b.features;
    let segments = &f.segments;
    let [fx, fy, fz] = segments.from.each_ref().map(|v| lanes(v));
    let [ex, ey, ez] = segments.along.each_ref().map(|v| lanes(v));
    let inverse = lanes(&segments.inverse_length_squared);
    let mut first = First::new();
    for c in 0..inverse.len() {
        let mut along = [0.0; LANES];
        for k in 0..LANES {
            let rel = p - Vec3::new(fx[c][k], fy[c][k], fz[c][k]);
            let e = Vec3::new(ex[c][k], ey[c][k], ez[c][k]);
            along[k] = side_entry(rel, e, inverse[c][k], dir, r2);
        }
        first.take(c, &along);
    }
    let (side, which_side) = first.of();
    let [xs, ys, zs] = [&f.xs, &f.ys, &f.zs].map(|v| lanes(v));
    let mut first = First::new();
    for c in 0..xs.len() {
        let mut along = [0.0; LANES];
        for k in 0..LANES {
            let rel = p - Vec3::new(xs[c][k], ys[c][k], zs[c][k]);
            along[k] = ball_entry(rel, dir, r2);
        }
        first.take(c, &along);
    }
    let (corner, which_corner) = first.of();
    let scale = b.scale.abs();
    if side <= corner {
        (side * scale, Near::Side(which_side))
    } else {
        (corner * scale, Near::Corner(which_corner))
    }
}

/// How far each of polyhedron `b`'s corners goes along the unit vector `dir`, from now on, until
/// it first comes within `radius` of the segment from `p` along `e`, in its frame, between its
/// ends, and which: infinite if never, and 0 if one is within it now. As [`point_edges_touch`],
/// [`LANES`] at a time.
fn corners_touch_side(p: Vec3, e: Vec3, dir: Vec3, radius: f32, b: &Polyhedron<'_>) -> (f32, usize) {
    let (p, dir, radius) = b.unscaled(p, dir, radius);
    let e = e / b.scale;
    let (r2, inverse) = (radius * radius, 1.0 / e.length_squared());
    let f = b.features;
    let [xs, ys, zs] = [&f.xs, &f.ys, &f.zs].map(|v| lanes(v));
    let mut first = First::new();
    for c in 0..xs.len() {
        let mut along = [0.0; LANES];
        for k in 0..LANES {
            let rel = Vec3::new(xs[c][k], ys[c][k], zs[c][k]) - p;
            along[k] = side_entry(rel, e, inverse, dir, r2);
        }
        first.take(c, &along);
    }
    let (along, which) = first.of();
    (along * b.scale.abs(), which)
}

/// The sine of the angle between a capsule's segment and an edge up to which they count as
/// parallel, in [`sides_touch_side`]: 8 roundings.
const PARALLEL: f32 = 8.0 * f32::EPSILON;

/// How far the segment from `p` along `e` goes along the unit vector `dir`, from now on, until its
/// side first comes within `radius` of one of polyhedron `b`'s edges' sides, in its frame, where
/// they are nearest between the ends of both, and which: infinite if never, and 0 if it is within
/// one now. As [`point_edges_touch`], [`LANES`] at a time.
///
/// Two lines not parallel are nearest across the cross product of their directions, `m`: the
/// segment comes within the radius of the edge where the gap between their lines along it closes
/// to the radius. Where they are nearest then, if between both one's ends, they touch there. The
/// edges parallel to the segment, and their ends, are the corners' and the ends' to touch.
///
/// `m`, and where the lines are nearest, come from the part of `e` across the edge, taken once, so
/// that its rounding only moves the segment's end by as much: a touch found is one, as the points
/// where they are nearest are within the radius then. From `e` itself, `m` was a rounding off in
/// another direction than where the lines are nearest, which was off by a rounding over the square
/// of the angle between them: of the casts of a capsule that lies along a box's face, 3.4% touched
/// it at a wrong time, or where they miss it, or had no point.
///
/// Within [`PARALLEL`] rad of the edge, that part is about all rounding, along the edge too, so
/// the edge counts as parallel: the ends and the corners touch no more than a rounding later.
fn sides_touch_side(p: Vec3, e: Vec3, dir: Vec3, radius: f32, b: &Polyhedron<'_>) -> (f32, usize) {
    let (p, dir, radius) = b.unscaled(p, dir, radius);
    let e = e / b.scale;
    let least_across = PARALLEL * PARALLEL * e.length_squared();
    let segments = &b.features.segments;
    let [fx, fy, fz] = segments.from.each_ref().map(|v| lanes(v));
    let [ex, ey, ez] = segments.along.each_ref().map(|v| lanes(v));
    let inverse = lanes(&segments.inverse_length_squared);
    let mut first = First::new();
    for c in 0..fx.len() {
        let mut along = [0.0; LANES];
        for k in 0..LANES {
            let edge = Vec3::new(ex[c][k], ey[c][k], ez[c][k]);
            let rel = p - Vec3::new(fx[c][k], fy[c][k], fz[c][k]);
            // How far along the edge the segment goes, as a fraction of it, and across it.
            let rate = edge.dot(e) * inverse[c][k];
            let across = e - edge * rate;
            let m = edge.cross(across);
            let mm = m.length_squared();
            // The gap between the lines along `m`, beyond the radius, and how fast it closes, both
            // times `m`'s length.
            let (gap, speed) = (m.dot(rel), m.dot(dir));
            let (gap, closing) = if gap < 0.0 { (-gap, speed) } else { (gap, -speed) };
            let gap = gap - radius * mm.sqrt();
            let time = gap / closing;
            let time = if gap <= 0.0 {
                0.0
            } else if closing > 0.0 {
                time
            } else {
                f32::INFINITY
            };
            // Where the lines are nearest then, along each, as fractions of the segment and the
            // edge.
            let q = rel + dir * time;
            let at = edge.dot(q) * inverse[c][k];
            let squared = across.length_squared();
            let v = -(q - edge * at).dot(across) / squared;
            let u = at + v * rate;
            // Each test as a bool of its own, as `&&`, and `contains`, would branch on each.
            #[allow(clippy::manual_range_contains)]
            let between = (u >= 0.0) & (u <= 1.0) & (v >= 0.0) & (v <= 1.0);
            let between = between & (squared > least_across);
            along[k] = if between { time } else { f32::INFINITY };
        }
        first.take(c, &along);
    }
    let (along, which) = first.of();
    (along * b.scale.abs(), which)
}

/// Numbers, [`LANES`] at a time.
type Lanes<'a> = &'a [[f32; LANES]];

/// The numbers of `v`, of a length that is a multiple of [`LANES`], that many at a time.
fn lanes(v: &[f32]) -> Lanes<'_> {
    v.as_chunks::<LANES>().0
}

/// The least of the numbers that [`take`](Self::take) takes, [`LANES`] at a time, and where it
/// is, lane by lane.
struct First {
    along: [f32; LANES],
    at: [u32; LANES],
}

impl First {
    fn new() -> Self {
        Self {
            along: [f32::INFINITY; LANES],
            at: [0; LANES],
        }
    }

    /// Takes `along`, the numbers of chunk `c`, lane by lane, by a select.
    #[cfg_attr(not(debug_assertions), inline(always))]
    fn take(&mut self, c: usize, along: &[f32; LANES]) {
        for k in 0..LANES {
            let less = along[k] < self.along[k];
            self.along[k] = if less { along[k] } else { self.along[k] };
            self.at[k] = if less { (c * LANES + k) as u32 } else { self.at[k] };
        }
    }

    /// The least, and where it is.
    fn of(&self) -> (f32, usize) {
        let mut first = (self.along[0], self.at[0]);
        for k in 1..LANES {
            if self.along[k] < first.0 {
                first = (self.along[k], self.at[k]);
            }
        }
        (first.0, first.1 as usize)
    }
}

/// How far a point, at `rel` from a segment's first end, goes along the unit vector `dir`, from
/// now on, until it first comes within the radius of the segment, between its ends, whose square
/// is `r2`: infinite if never, and 0 if it is within it now. The segment runs along `e`, one over
/// whose length squared is `inverse`. Its ends are balls of their own, which [`ball_entry`] takes.
///
/// The point is within the capsule round the segment only once it is within the cylinder round
/// its line, so it reaches the capsule's side only there, if it is then between the ends: past an
/// end, it reaches the ball at that end first. Across the line, it is [`entry`] at a speed of
/// less than 1, `a`'s square root. With no branch, for [`LANES`] at a time.
#[cfg_attr(not(debug_assertions), inline(always))]
fn side_entry(rel: Vec3, e: Vec3, inverse: f32, dir: Vec3, r2: f32) -> f32 {
    // Along the segment, as a fraction of it, and how fast.
    let (at, rate) = (rel.dot(e) * inverse, dir.dot(e) * inverse);
    let (across, dir_across) = (rel - e * at, dir - e * rate);
    let a = dir_across.length_squared();
    let along = entry(across, dir_across, a, r2);
    let at = at + rate * along;
    #[allow(clippy::manual_range_contains)]
    let between = (at >= 0.0) & (at <= 1.0);
    if between {
        along
    } else {
        f32::INFINITY
    }
}

/// How far point `p`, relative to the center of a ball the square of whose radius is `r2`, goes
/// along the unit vector `dir`, from now on, until it first comes within it: infinite if never,
/// and 0 if it is within it now. With no branch, for [`LANES`] at a time.
#[cfg_attr(not(debug_assertions), inline(always))]
fn ball_entry(p: Vec3, dir: Vec3, r2: f32) -> f32 {
    entry(p, dir, 1.0, r2)
}

/// How far point `p`, relative to the center of a ball the square of whose radius is `r2`, goes
/// along `v`, of length squared `a`, from now on, until it first comes within it, in units of
/// `v`'s length: infinite if never, and 0 if it is within it now.
///
/// It is within it while `a s² + 2 b s + c <= 0`, for `b = p · v` and `c = |p|² - r2`. The
/// discriminant over 4 is `a r2 - |p × v|²`, from the cross product, as in `chord_times`, which
/// stays precise however far away the point starts, and the entry is `c` over the larger root
/// times `a`, a form that doesn't cancel, and no later than that root, the exit, as `chord_times`
/// has it too. From outside, moving away from the center, or across, or on a path that misses, it
/// never comes nearer.
#[cfg_attr(not(debug_assertions), inline(always))]
fn entry(p: Vec3, v: Vec3, a: f32, r2: f32) -> f32 {
    let (b, c) = (p.dot(v), p.length_squared() - r2);
    let discriminant = a * r2 - p.cross(v).length_squared();
    let far = discriminant.sqrt() - b;
    let (along, exit) = (c / far, far / a);
    let along = if exit < along { exit } else { along };
    let ahead = (b < 0.0) & (discriminant >= 0.0);
    if c <= 0.0 {
        0.0
    } else if ahead {
        along
    } else {
        f32::INFINITY
    }
}

/// When a core, rounded by a radius and moving, is in each slab across one of a polyhedron's
/// faces, widened by the radius: from when to when, over all of time, and the unit normals, out of
/// the polyhedron, of the slab it enters last and of the one it leaves first. With them, the unit
/// normal, out of the polyhedron, of the one that has them the furthest apart now, and how far: 0
/// or less if none has them apart. All in its frame.
///
/// Each slab comes with its face's place in [`Features::faces`], so that [`CoreIn::meets`] can take
/// a core moved back across it by the radius, which is on the face's plane within a rounding, onto
/// the plane, where it is over the face only if it is in each other face's slab as it is. Widened
/// too, the slab of a face nearly in the same plane as this one let a ball's center 2.4e-3 past
/// the edge between them, by 7e-5 across it, and the cast took the face's normal for the edge's,
/// 4e-3 rad from it.
#[derive(Clone, Copy)]
struct Slabs {
    entry: f32,
    exit: f32,
    entry_face: (Vec3, usize),
    exit_face: (Vec3, usize),
    apart: (Vec3, f32, usize),
}

/// [`Slabs`] for `core`, rounded by `radius`, moving at `vel`, against polyhedron `b`, all in its
/// frame: `None` if it is never in all of them. They are worked out [`LANES`] at a time, with no
/// branch, and which is the last to enter, the first to leave and the furthest apart is picked by
/// a select.
///
/// Inlined into its two callers, the cast's start and its start again from nearby: with two,
/// LLVM left it a call, whose slabs came back through memory, and a ball's `toi` against a ramp
/// took 1.05 times as long.
#[cfg_attr(not(debug_assertions), inline(always))]
fn rounded_slabs<'a, A: CoreIn<'a>>(
    core: &A,
    radius: f32,
    b: &Polyhedron<'a>,
    vel: Vec3,
) -> Option<Slabs> {
    let ([nx, ny, nz], lo, hi) = b.faces();
    let s = b.scale;
    // The latest entry and the greatest gap, as the least of their opposites.
    let (mut entry, mut exit, mut apart) = (First::new(), First::new(), First::new());
    for c in 0..lo.len() {
        let (mut late, mut soon, mut gap) = ([0.0; LANES], [0.0; LANES], [0.0; LANES]);
        for k in 0..LANES {
            let n = Vec3::new(nx[c][k], ny[c][k], nz[c][k]);
            let (a_lo, a_hi) = core.reach(n);
            // How far the core can move along `n` and still overlap the polyhedron.
            let (lo, hi) = (s * lo[c][k] - a_hi, s * hi[c][k] - a_lo);
            gap[k] = if lo > -hi { -lo } else { hi };
            let (lo, hi) = (lo - radius, hi + radius);
            // A speed too small for its reciprocal to be finite counts as not moving, as in
            // `slab`: in the slab for all of time, or never.
            let inv = 1.0 / n.dot(vel);
            let (t, u) = (lo * inv, hi * inv);
            let (t, u) = if t < u { (t, u) } else { (u, t) };
            let all = if (lo <= 0.0) & (hi >= 0.0) {
                f32::INFINITY
            } else {
                f32::NEG_INFINITY
            };
            let moving = inv.abs() < f32::INFINITY;
            late[k] = if moving { -t } else { all };
            soon[k] = if moving { u } else { all };
        }
        entry.take(c, &late);
        exit.take(c, &soon);
        apart.take(c, &gap);
    }
    let ((entry, i), (exit, j), (apart, l)) = (entry.of(), exit.of(), apart.of());
    let (entry, apart) = (-entry, -apart);
    // Never in all of them, or not a number, from a velocity that isn't.
    if entry.partial_cmp(&exit).is_none_or(|order| order.is_gt()) {
        return None;
    }
    let normal = |i: usize| b.features.faces[i].normal;
    // It enters through the side of the slab that it moves away from, and leaves through the other.
    let entering = |n: Vec3| if n.dot(vel) > 0.0 { -n } else { n };
    let (n, l_lo) = (normal(l), s * lo[l / LANES][l % LANES]);
    let (a_lo, a_hi) = core.reach(n);
    let below = l_lo - a_hi > a_lo - s * hi[l / LANES][l % LANES];
    Some(Slabs {
        entry,
        exit,
        entry_face: (entering(normal(i)), i),
        exit_face: (-entering(normal(j)), j),
        apart: (if below { -n } else { n }, apart, l),
    })
}

/// A ball's or a capsule's cast against a polyhedron: its core, a point or a segment, rounded by
/// its radius, moving at a velocity.
///
/// The core is within the radius of the polyhedron while it is in the set of the moves that put it
/// onto the polyhedron, rounded by the radius. That set is in the slabs across the polyhedron's
/// faces, each widened by the radius, [`Slabs`]: across a face of the set that is one of the
/// polyhedron's, rounded, they are its surface, and beside an edge or a corner, they are a little
/// way out from it. So the core touches the polyhedron no sooner than it enters the widened slabs,
/// and it does then if it touches across the slab it enters last: if the core, moved back across
/// it by the radius, meets the polyhedron. That is a walker that comes down onto a slope. Otherwise
/// it touches the rounded set first at an edge or a corner of the set, or at a face across a
/// capsule's segment and one of the polyhedron's edges, by [`CoreIn::edges_touch`], a quadratic for
/// each, as a ball's formula against a box meets its rounded edges.
///
/// Its path reaches a face of the set that is one of the polyhedron's only as it enters that face's
/// widened slab, but for a path along the slab's side, a graze, which rounding decides anyway. So
/// it is exact but for those, as the randomized suite checks. Overlapping now, it takes
/// `collides`' test of whether they do, but for a core outside the polyhedron, where the face that
/// has them furthest apart, and then the edges and corners, say so without GJK, but where only the
/// tolerance has them touch, and `cast` takes the way out by [`rounded_way_out`], with GJK's
/// distance, as the core may be nearest the edge of the face it is furthest from.
///
/// A core that starts more than twice the shapes' size from where it enters the slabs goes on to
/// that size from there first, and the slabs are worked out again from where it is then, so that
/// a cast from far away is as precise as one from nearby. Where a path enters each slab is good
/// only to a rounding of how far it came, so the tolerance takes 16 of those (#162): from 1e5
/// away, that took a capsule's segment 0.18 above the face whose slab it entered last as on it, as
/// the part of it that near the plane was over the face, and it hit 0.26 early along its path.
///
/// Through the support functions, by GJK and the ray cast, a ball's `toi` against a ramp took 791
/// ns at `Vec3`, and an upright capsule's 1154, and they take 123 and 214. Against a rock, of 18
/// vertices on average, they take 202 and 421, from 768 and 1274.
struct RoundedCast<'a, A> {
    /// In `b`'s frame, at `start`.
    core: A,
    radius: f32,
    b: Polyhedron<'a>,
    /// The velocity's direction, a unit vector in `b`'s frame, and how fast.
    dir: Vec3,
    speed: f32,
    /// When the core is where `core` has it: now, or, from far away, a little before it enters
    /// the slabs.
    start: f32,
    /// From `start`.
    slabs: Slabs,
    /// How far within a rounding of each other the core and the polyhedron count as touching.
    tolerance: f32,
}

impl<'a, A: CoreIn<'a>> RoundedCast<'a, A> {
    /// The cast of `a`, rounded by `radius`, moving at `vel`, not at rest, against `b`: `None` if
    /// it is never in the slabs from now on, so that it never touches `b`.
    fn new(a: &A::World, radius: f32, b: &Polyhedron<'a>, vel: Vec3) -> Option<Self> {
        let (core, in_world, vel) = (A::new(a, b), vel, b.turned_in(vel));
        let slabs = rounded_slabs(&core, radius, b, vel).filter(|slabs| slabs.exit >= 0.0)?;
        let (dir, speed) = direction_and_speed(vel);
        // The shapes' size short of where it enters the slabs, which is off by a rounding of how
        // far it came over the cosine of the angle the path meets the face at: behind it, but
        // for a path nearly along the face's plane, a graze, which rounding decides anyway.
        let size = b.size() + core.length() + 2.0 * radius;
        let ahead = slabs.entry * speed - size;
        let (core, start, slabs) = if ahead > size {
            Self::from_nearby(a, radius, b, in_world, ahead)?
        } else {
            (core, 0.0, slabs)
        };
        // A rounding of the shapes' sizes, and of where the core is, which is within a few of
        // their sizes of the polyhedron now: of a capsule's ends, if it is far longer than that.
        let tolerance = b.tolerance() + TOLERANCE * radius + 16.0 * f32::EPSILON * core.far();
        Some(Self {
            core,
            radius,
            b: *b,
            dir,
            speed,
            start,
            slabs,
            tolerance,
        })
    }

    /// The core of `a` moved `ahead` along `vel`, from far away to near where it enters the slabs,
    /// when it gets there, and the slabs worked out again from there: out of line, so that the
    /// casts that start nearby, which a game makes most, keep one copy of the slabs' work.
    ///
    /// `a` moves in the world, before `b`'s frame takes it: in that, from far away, each end of a
    /// capsule's segment is good only to a rounding of how far it is, which turns the segment.
    #[cold]
    #[inline(never)]
    fn from_nearby(
        a: &A::World,
        radius: f32,
        b: &Polyhedron<'a>,
        vel: Vec3,
        ahead: f32,
    ) -> Option<(A, f32, Slabs)> {
        let (dir, speed) = direction_and_speed(vel);
        let core = A::new(&a.moved(dir * ahead), b);
        let slabs = rounded_slabs(&core, radius, b, b.turned_in(vel))?;
        Some((core, ahead / speed, slabs))
    }

    fn tolerance(&self) -> f32 {
        self.tolerance
    }

    /// Whether the core, at `time`, touches the polyhedron across the slab of face `face`, whose
    /// unit normal out of the polyhedron is `normal`, with the radius, and where: its point on the
    /// face that the core meets, moved back across the slab by the radius.
    fn touches_across(&self, time: f32, face: (Vec3, usize)) -> Option<Vec3> {
        let shift = self.dir * (time * self.speed) - face.0 * self.radius;
        self.core.moved(shift).meets(&self.b, self.tolerance(), Some(face))
    }

    /// Whether the core, at `time`, touches the polyhedron across the slab of a face other than
    /// `face` that it crosses then too, within the tolerance, as it enters the slabs if `entering`
    /// and leaves them if not, and across which, and where, as
    /// [`touches_across`](Self::touches_across) has it: where it doesn't across `face`, the slab
    /// that it crosses at `time` by rounding.
    ///
    /// Rounding decides which of two faces nearly in one plane, or two parallel within a rounding,
    /// the core crosses the slab of first, and in the plane of the one it didn't, it can be past
    /// the other's by a rounding, and past the edge between them by that over the angle between
    /// them. So it touched neither, and the cast went on to the edges and corners. From 1e4 away, a
    /// ball's center entered last the slab of a face 1.2e-3 rad from the one it is over, and came
    /// 0.21 late along its path. And where a prism's two long sides were parallel within 1e-6 rad,
    /// a capsule left the slab of the side it came in by first, whose side there is no face, only a
    /// corner, 1.6e-6 past the face it leaves by: it left while still 0.049 into the prism.
    ///
    /// The other face's slab, widened by a few roundings alone ([`widened`]), holds the core only
    /// where it is on that face: across two faces further from one plane, the core, moved back
    /// across one by the radius, is outside the other's slab, and the cast goes on to their edge,
    /// which is where they touch, as only faces nearly in one plane or parallel can tie so
    /// (`may_tie`). Widened by the tolerance on the side that faces the way the crossed face does,
    /// as #159 widened the crossed slab, the slab of a face 2.5e-3 rad from that held a ball's
    /// center past their edge, and took the crossed face's normal and the center's point in its
    /// plane for the contact: 2.6e-3 from where they touch, in 22 of 3 million casts in 3D's
    /// randomized suite.
    #[inline(never)]
    fn touches_across_tied(
        &self,
        time: f32,
        face: usize,
        entering: bool,
    ) -> Option<((Vec3, usize), Vec3)> {
        for c in 0..self.b.faces().1.len() {
            let mut tied = self.tied(time, face, entering, c);
            while tied != 0 {
                let i = c * LANES + tied.trailing_zeros() as usize;
                tied &= tied - 1;
                let n = self.b.features.faces[i].normal;
                let below = (n.dot(self.dir) > 0.0) == entering;
                let crossed = (if below { -n } else { n }, i);
                if let Some(point) = self.touches_across(time, crossed) {
                    return Some((crossed, point));
                }
            }
        }
        None
    }

    /// Whether the core can touch across another face's slab where it doesn't across face `face`'s,
    /// by [`touches_across_tied`](Self::touches_across_tied): a point as far out from another
    /// face's plane as from this one's, by the radius, within the tolerance, is over the other
    /// face only if, by convexity, the radius times one less the cosine of the angle between
    /// them, the face's [`bend`](crate::shape::poly3d::Face::bend), is within the tolerance too.
    /// Otherwise it is beside their edge, which the edges and corners find. A capsule's segment
    /// can touch the other face elsewhere along it, but at the very moment it crosses this one's
    /// slab only by chance, as on `main`, where the faces aren't nearly in one plane or parallel.
    /// With the slabs scanned on each path that goes on to the edges and corners, a third of a
    /// ball's against a ramp, its `toi` took 1.04 times as long, and its `toi_and_exit` against a
    /// rock 1.11.
    #[cfg_attr(not(debug_assertions), inline(always))]
    fn may_tie(&self, face: usize) -> bool {
        self.radius * self.b.features.faces[face].bend <= 2.0 * self.tolerance
    }

    /// The slabs among the [`LANES`] of chunk `c` that the core crosses at `time` within the
    /// tolerance, as it enters the slabs if `entering` and leaves them if not, but face `face`'s,
    /// as a bitmask, with no branch, so that LLVM takes the lanes at once: not those it moves
    /// along, which it never crosses, nor the padding's, of no normal.
    #[cfg_attr(not(debug_assertions), inline(always))]
    fn tied(&self, time: f32, face: usize, entering: bool, c: usize) -> u32 {
        let at = self.core.moved(self.dir * (time * self.speed));
        let ([nx, ny, nz], lo, hi) = self.b.faces();
        let s = self.b.scale;
        let mut tied = 0;
        for k in 0..LANES {
            let n = Vec3::new(nx[c][k], ny[c][k], nz[c][k]);
            let along = n.dot(self.dir);
            // How far past the side it crosses, moved out by the radius, it reaches: below if it
            // enters moving up along `n`, or leaves moving down.
            let (a_lo, a_hi) = at.reach(n);
            let below = (along > 0.0) == entering;
            let past = if below {
                a_hi - (s * lo[c][k] - self.radius)
            } else {
                s * hi[c][k] + self.radius - a_lo
            };
            let crossed = (along != 0.0) & (c * LANES + k != face);
            tied |= u32::from(crossed & (past.abs() <= self.tolerance)) << k;
        }
        tied
    }

    /// When the core first touches the polyhedron from now on, and how: `None` if never. With the
    /// normal and the point of a touch by an edge or a corner [`held`](Self::held), if `held`: a
    /// cast's, as a time needs neither.
    fn entry(&self, held: bool) -> Option<RoundedTouch> {
        let touch = self.entry_from_start(held)?;
        if self.start == 0.0 {
            return Some(touch);
        }
        // From far away, it enters the slabs after `start`, but for a graze, whose entry the
        // rounding of how far it came can put before it: if it touches the polyhedron at
        // `start` then, it does by about that rounding.
        Some(match touch {
            RoundedTouch::Now(normal, point) => RoundedTouch::At(self.start, normal, point),
            RoundedTouch::At(time, normal, point) => {
                RoundedTouch::At(self.start + time, normal, point)
            }
        })
    }

    /// When the core first touches the polyhedron from `start` on, and how, from `start`.
    fn entry_from_start(&self, held: bool) -> Option<RoundedTouch> {
        let Slabs {
            entry, entry_face, ..
        } = self.slabs;
        if entry > 0.0 {
            if let Some(point) = self.touches_across(entry, entry_face) {
                return Some(RoundedTouch::At(entry, entry_face.0, point));
            }
            if self.may_tie(entry_face.1)
                && let Some((face, point)) = self.touches_across_tied(entry, entry_face.1, true)
            {
                return Some(RoundedTouch::At(entry, face.0, point));
            }
            let shift = self.dir * (entry * self.speed);
            let touch = self.core.moved(shift).edges_touch(self.dir, self.radius, &self.b)?;
            let (along, normal, point) = if held { self.held(shift, touch) } else { touch };
            return Some(RoundedTouch::At(entry + along / self.speed, normal, point));
        }
        // In the slabs now: in the polyhedron, or within the radius of it across the face that has
        // them the furthest apart, or of an edge or a corner. It reaches it otherwise only at an
        // edge or a corner.
        if let Some((normal, point)) = self.meets_now(0.0) {
            return Some(RoundedTouch::Now(normal, point));
        }
        // By the tolerance alone, which reaches past a sharp edge by itself over the edge's angle,
        // whether it is, and which way, goes by their distance. Taken for touching, a capsule with
        // the skin of a move hit a tetrahedron 1500 across, 0.41 off its edge, by a normal of the
        // face beside it, and slid along that into the edge.
        if let Some((normal, point)) = self.meets_now(self.tolerance()) {
            let nearest = self.nearest_at(Vec3::ZERO);
            let (distance, normal, point) = nearest.unwrap_or((0.0, normal, point));
            if distance <= self.radius + self.tolerance() {
                return Some(RoundedTouch::Now(normal, point));
            }
        }
        let touch = self.core.edges_touch(self.dir, self.radius, &self.b)?;
        let (along, normal, point) = if held { self.held(Vec3::ZERO, touch) } else { touch };
        Some(if along > 0.0 {
            RoundedTouch::At(along / self.speed, normal, point)
        } else {
            RoundedTouch::Now(normal, point)
        })
    }

    /// A touch by an edge or a corner, as [`CoreIn::edges_touch`] has it of the core moved by
    /// `shift`, with its normal held to what makes it right, how far apart it has the two: at the
    /// touch, the right one has them the radius apart, and any other less.
    ///
    /// Where two touches come within a rounding of each other, as a ball's with an edge and with
    /// the corner at its end, or a capsule's end's and its side's with an edge nearly along it,
    /// rounding can put first the one whose normal is turned from the other's, by up to the square
    /// root of that over the radius, and the plane across it cuts into the two by that times the
    /// edge's length: a ball 4e-3 along an edge 339 long from its corner had the corner's normal,
    /// 1.8e-3 rad off, whose plane cut 88 of its skins into the polyhedron. Which is first is no
    /// test of that, as a path that grazes has them a rounding over its slant apart. So short of
    /// the radius by more than an eighth of the tolerance, which no rounding leaves it now that an
    /// edge's normal is [`across`] it, the touch is by the way between their nearest points there,
    /// GJK's, if that has them further apart: 1 touch in 2600 of the randomized suite's.
    #[cfg_attr(not(debug_assertions), inline(always))]
    fn held(&self, shift: Vec3, (along, normal, point): (f32, Vec3, Vec3)) -> (f32, Vec3, Vec3) {
        let shift = shift + self.dir * along;
        let apart = self.apart(shift, normal);
        if along > 0.0
            && apart < self.radius - 0.125 * self.tolerance()
            && let Some((normal, point)) = self.further_apart(shift, apart)
        {
            return (along, normal, point);
        }
        (along, normal, point)
    }

    /// How far apart along the unit vector `normal`, out of the polyhedron, the core moved by
    /// `shift` is from it.
    #[cfg_attr(not(debug_assertions), inline(always))]
    fn apart(&self, shift: Vec3, normal: Vec3) -> f32 {
        self.core.span(normal).0 + shift.dot(normal) - self.b.span(normal).1
    }

    /// The unit normal out of the polyhedron along the way between its nearest point and that of
    /// the core moved by `shift`, and the polyhedron's, if it has the two further apart than
    /// `apart`, as a touch's normal did that fell short of what they are. Out of line and cold.
    #[cold]
    #[inline(never)]
    fn further_apart(&self, shift: Vec3, apart: f32) -> Option<(Vec3, Vec3)> {
        let (_, normal, point) = self.nearest_at(shift)?;
        (self.apart(shift, normal) > apart).then_some((normal, point))
    }

    /// Whether the core is in the polyhedron now, or within the radius of it across the face that
    /// has them the furthest apart, each within `tolerance`: that face's normal, and where.
    ///
    /// Where it is nearest the polyhedron across a face, no other face has them as far apart
    /// as that one does: a point on it, that far along its normal, is within that of any other
    /// face's plane. That decides whether they overlap, but isn't the way out for a segment: if
    /// it is nearly square on to the face, and overhangs it, the way out turns towards the
    /// edge it overhangs.
    fn meets_now(&self, tolerance: f32) -> Option<(Vec3, Vec3)> {
        let (normal, apart, face) = self.slabs.apart;
        if let Some(point) = self.core.meets(&self.b, tolerance, None) {
            return Some((normal, point));
        }
        if apart <= 0.0 {
            return None;
        }
        // Moved onto the face, it is off the face's plane by a rounding.
        let tolerance = tolerance.max(rounding(&self.core, &self.b));
        let onto = self.core.moved(-normal * apart);
        let point = onto.meets(&self.b, tolerance, Some((normal, face)))?;
        Some((normal, point))
    }

    /// How far the core, moved by `shift`, is from the polyhedron, the unit normal out of the
    /// polyhedron there, and its nearest point, by GJK: `None` if they touch.
    #[cold]
    #[inline(never)]
    fn nearest_at(&self, shift: Vec3) -> Option<(f32, Vec3, Vec3)> {
        let core = self.core.moved(shift);
        let (near, on_b) = nearest_to_origin(|dir| core.support(dir), |dir| self.b.support(dir))?;
        let (distance, normal) = length_and_direction(-near)?;
        Some((distance, normal, on_b))
    }

    /// When the core last touches the polyhedron, if it first touches it at `entry`: where it
    /// leaves the slabs, if it touches across the slab it leaves first, or else back from there to
    /// the last edge or corner it touches, as [`entry`](Self::entry) has it the other way round.
    fn exit(&self, entry: f32) -> f32 {
        let Slabs {
            exit, exit_face, ..
        } = self.slabs;
        if !exit.is_finite()
            || self.touches_across(exit, exit_face).is_some()
            || (self.may_tie(exit_face.1)
                && self.touches_across_tied(exit, exit_face.1, false).is_some())
        {
            return self.start + exit;
        }
        let at = self.core.moved(self.dir * (exit * self.speed));
        // A graze, which it enters and leaves at once, that rounding has it miss on the way back.
        (at.edges_touch(-self.dir, self.radius, &self.b))
            .map_or(entry, |(back, ..)| (self.start + (exit - back / self.speed)).max(entry))
    }
}

/// How a ball or a capsule first touches a polyhedron from now on, as [`RoundedCast::entry`] finds
/// it: with the contact's unit normal out of the polyhedron, and the point of it where they touch,
/// both in its frame.
enum RoundedTouch {
    /// They overlap now: `cast` parts them by the shortest move, by [`rounded_way_out`], which
    /// takes GJK's distance where the core isn't in the polyhedron. If that finds them apart, by a
    /// rounding, they touch where this has it.
    Now(Vec3, Vec3),
    /// At a time.
    At(f32, Vec3, Vec3),
}

impl RoundedTouch {
    fn time(&self) -> f32 {
        match self {
            RoundedTouch::Now(..) => 0.0,
            RoundedTouch::At(time, ..) => *time,
        }
    }
}

/// [`Collider::toi`] for `a`, the core of a ball or a capsule, rounded by `radius`, moving at `vel`,
/// against polyhedron `b`, by [`RoundedCast`]. At rest, `collides`' answer, by [`rounded_way_out`],
/// so that the two agree.
fn rounded_toi<'a, A: CoreIn<'a>>(
    a: &A::World,
    radius: f32,
    b: &Polyhedron<'a>,
    vel: Vec3,
) -> Option<f32> {
    if is_at_rest(vel) {
        return rounded_way_out::<A>(a, radius, b).map(|_| 0.0);
    }
    let cast = RoundedCast::<A>::new(a, radius, b, vel)?;
    Some(cast.entry(false)?.time())
}

/// [`Collider::toi_and_exit`] as [`rounded_toi`] has it.
fn rounded_toi_and_exit<'a, A: CoreIn<'a>>(
    a: &A::World,
    radius: f32,
    b: &Polyhedron<'a>,
    vel: Vec3,
) -> Option<(f32, f32)> {
    if is_at_rest(vel) {
        return rounded_way_out::<A>(a, radius, b).map(|_| (0.0, f32::INFINITY));
    }
    let cast = RoundedCast::<A>::new(a, radius, b, vel)?;
    let entry = cast.entry(false)?.time();
    Some((entry, cast.exit(entry)))
}

/// [`Collider::cast`] as [`rounded_toi`] has it, with how far `a` has moved where they touch: if
/// they overlap now, they part by the shortest move, by [`rounded_hit`].
fn rounded_cast<'a, A: CoreIn<'a>>(
    a: &A::World,
    radius: f32,
    b: &Polyhedron<'a>,
    vel: Vec3,
) -> Option<(CastHit, Vec3)> {
    if is_at_rest(vel) {
        return rounded_hit::<A>(a, radius, b);
    }
    let cast = RoundedCast::<A>::new(a, radius, b, vel)?;
    let (time, normal, point) = match cast.entry(true)? {
        RoundedTouch::Now(normal, point) => match rounded_way_out::<A>(a, radius, b) {
            Some(way_out) => return Some(rounded_hit_by::<A>(a, radius, b, way_out)),
            None => (0.0, normal, point),
        },
        RoundedTouch::At(time, normal, point) => (time, normal, point),
    };
    let hit = CastHit {
        time,
        normal: b.in_world(normal),
        point: b.origin + b.in_world(point),
    };
    Some((hit, time * vel))
}

/// How to part `a`, the core of a ball or a capsule, rounded by `radius`, from polyhedron `b` by
/// the shortest move, if it overlaps it (touching counts): the unit normal out of `b`, in the
/// world, and how far.
///
/// Where the core is in `b`, it is the core's way out, by the separating axis test, as
/// [`least_overlap`](separating_axes::least_overlap) has it, and the radius more: the distance
/// from a point in a convex polytope to the edge of it grown by a radius is the distance to the
/// plane of its nearest face, and the radius. Where it isn't, it is out from `b`'s nearest point,
/// by GJK's distance between the core and `b`, which is exact for two polytopes up to rounding,
/// as for a capsule against a turned box.
///
/// The test's spans are the core's, so an axis that has the core apart by more than the radius
/// has the ball or the capsule apart too: the test ends there, and GJK isn't needed. It takes
/// `b`'s faces first, whose normals need no dividing by their lengths, and that is the whole test
/// for a point. A segment's other axes, the cross products of its edge with `b`'s, are each
/// across every vertex of `b`, so it takes them only if each face's slab holds the segment: where
/// one has it apart, GJK says how far, and they can't say more.
///
/// Where the core touches `b` but for a rounding, as that of a ball centered on a corner, the way
/// between their nearest points is that rounding, and points anywhere. So within [`TOLERANCE`] of
/// how far they reach, as of two segments that meet, the way out is along the test's axis, which is
/// longer than the shortest by how near they are at most.
fn rounded_way_out<'a, A: CoreIn<'a>>(
    a: &A::World,
    radius: f32,
    b: &Polyhedron<'a>,
) -> Option<(Vec3, f32)> {
    let pair = InPoly::<A>::new(a, b);
    let mut best = (Vec3::X, f32::INFINITY);
    pair.each_face_axis(Vec3::ZERO, &mut |axis, lo, hi, _| {
        least(&mut best, axis, lo, hi, radius)
    })?;
    if best.1 >= 0.0 {
        pair.each_other_axis(Vec3::ZERO, &mut |axis, lo, hi, _| {
            // An axis too short to have a direction is that of two parallel edges.
            let Some((length, axis)) = length_and_direction(axis) else {
                return Some(());
            };
            least(&mut best, axis, lo / length, hi / length, radius)
        })?;
    }
    let (normal, depth) = best;
    if depth >= 0.0 {
        return Some((b.in_world(normal), depth + radius));
    }
    let core = &pair.a;
    // `near` is from the core's nearest point to `b`'s, in `b`'s frame.
    let near = nearest_to_origin(|dir| core.support(dir), |dir| b.support(dir));
    let touching = TOLERANCE * b.size().max(core.far());
    match near.and_then(|(near, _)| length_and_direction(-near)) {
        Some((distance, _)) if distance > radius => None,
        Some((distance, way)) if distance > touching => Some((b.in_world(way), radius - distance)),
        _ => Some((b.in_world(normal), radius + depth)),
    }
}

/// Takes the ways out of a core along the unit vector `axis`, along which it overlaps a polyhedron
/// while it moves by from `lo` to `hi`, into `best`, the least way out so far: `None` if they have
/// it apart from the polyhedron by more than `radius`.
///
/// By `hi` along `axis`, or by `-lo` back along it, the core leaves the polyhedron, and a way of
/// less than 0 has it apart already, by as much. So the least way out over every axis is the way
/// out, if it is at least 0, and how far the axis that has them the furthest apart has them so if
/// not.
fn least(best: &mut (Vec3, f32), axis: Vec3, lo: f32, hi: f32, radius: f32) -> Option<()> {
    for way in [(axis, hi), (-axis, -lo)] {
        if way.1 < best.1 {
            *best = way;
        }
    }
    (best.1 >= -radius).then_some(())
}

/// [`Collider::cast`] at rest for `a`, the core of a ball or a capsule, rounded by `radius`,
/// against polyhedron `b`: as [`rounded_way_out`] parts them, if they overlap, and where the core,
/// moved out by that and back towards `b` by the radius, touches it, with how far `a` has moved.
fn rounded_hit<'a, A: CoreIn<'a>>(
    a: &A::World,
    radius: f32,
    b: &Polyhedron<'a>,
) -> Option<(CastHit, Vec3)> {
    let way_out = rounded_way_out::<A>(a, radius, b)?;
    Some(rounded_hit_by::<A>(a, radius, b, way_out))
}

/// [`rounded_hit`], for `a` and `b`, which overlap, and `way_out`, the unit normal out of `b`, in
/// the world, and how far, by which [`rounded_way_out`] parts them.
fn rounded_hit_by<'a, A: CoreIn<'a>>(
    a: &A::World,
    radius: f32,
    b: &Polyhedron<'a>,
    (normal, depth): (Vec3, f32),
) -> (CastHit, Vec3) {
    let shift = depth * normal;
    let point = contact_point(&A::new(a, b), b, shift - radius * normal, normal);
    let hit = CastHit {
        time: 0.0,
        normal,
        point,
    };
    (hit, shift)
}

/// Points of a face, an edge or a corner, as many as [`MAX_VERTICES`]: those past it are left
/// out, so that the face they make is a little smaller, but still in the shape.
struct Points {
    at: [Vec3; MAX_VERTICES],
    len: usize,
}

impl Points {
    fn new() -> Self {
        Self {
            at: [Vec3::ZERO; MAX_VERTICES],
            len: 0,
        }
    }

    fn push(&mut self, p: Vec3) {
        if self.len < MAX_VERTICES {
            self.at[self.len] = p;
            self.len += 1;
        }
    }

    fn as_slice(&self) -> &[Vec3] {
        &self.at[..self.len]
    }
}

/// A point where `a`, moved by `shift`, touches polyhedron `b`, with `normal` the contact's unit
/// normal, out of `b`, in the world: where the face, edge or corner of each that faces the other
/// overlap, as [`touching`] finds it, on `b`'s, or where they are nearest, by [`nearest`], if
/// those miss each other, and failing that, the middle of `b`'s. A point touches where it is.
fn contact_point<'a, A: InFrame<'a>>(a: &A, b: &Polyhedron<'a>, shift: Vec3, normal: Vec3) -> Vec3 {
    let n = b.turned_in(normal);
    let shift = b.turned_in(shift);
    let (mut on_a, mut on_b) = (Points::new(), Points::new());
    a.facing(-n, &mut on_a);
    for p in &mut on_a.at[..on_a.len] {
        *p += shift;
    }
    if A::POINT {
        return b.origin + b.in_world(on_a.at[0]);
    }
    b.facing(n, &mut on_b);
    let tolerance = a.tolerance().max(b.tolerance());
    let p = touching(on_a.as_slice(), on_b.as_slice(), n, tolerance)
        .or_else(|| nearest(a, b, shift, n, tolerance))
        .unwrap_or_else(|| {
            let on_b = on_b.as_slice();
            on_b.iter().sum::<Vec3>() / on_b.len() as f32
        });
    b.origin + b.in_world(p)
}

/// Where `a`, moved by `shift`, touches polyhedron `b`, across the unit vector `n`, where the
/// face, edge or corner of each that faces the other miss each other: `b`'s point nearest to `a`,
/// moved along `n` until it is `tolerance` apart from it, by GJK, in `b`'s frame. `None` if they
/// overlap even so.
///
/// Rounding can make the slab that `a` enters last one whose axis is only nearly that of where
/// they touch. Where an edge beside one's face, edge or corner lies nearly in the plane across
/// that axis, but too far out of it to be in it within a rounding, the two miss each other by a
/// rounding over the edge's slope: a box's edge and a polyhedron's crossed 1.4e-4 past the box's
/// corner, where its other edge runs at 8.8e-4 rad to the plane, and a polyhedron's corner was
/// 3.4e-2 past the other's face, at the end of an edge that runs nearly along it. The middle of
/// the two edges, as it was, put the point 0.81 outside the box, and the corner, 3.4e-2 outside
/// the other polyhedron.
#[cold]
#[inline(never)]
fn nearest<'a, A: InFrame<'a>>(
    a: &A,
    b: &Polyhedron<'a>,
    shift: Vec3,
    n: Vec3,
    tolerance: f32,
) -> Option<Vec3> {
    // From where they are, and not `tolerance` further on: the way out of a capsule's segment beside
    // a face it lies along to 1e-4 rad is by GJK's distance, whose normal is off by as much, so that
    // the segment was still deeper in than that, and the point was 3 off the capsule.
    let gap = (a.support(-n) + shift).dot(n) - b.support(n).dot(n);
    let apart = shift + (tolerance - gap) * n;
    let support_a = |dir: Vec3| a.support(dir) + apart;
    nearest_to_origin(support_a, |dir| b.support(dir)).map(|(_, on_b)| on_b)
}

/// Where the face, edge or corner of `a` through `on_a` overlaps `b`'s, through `on_b`, which
/// touch across the unit vector `n`, within `tolerance`, or `None` if they miss each other by
/// more than that.
///
/// Where either is a corner, it is that corner, if it is in the other. Otherwise it is the mean
/// of the corners of where they overlap, in the plane across `n`, on `b`'s: of the points of each
/// that are in the other, and of where their sides cross, which are those corners, but that one
/// at a side of both is counted twice, as far along `n` as `b`'s.
fn touching(on_a: &[Vec3], on_b: &[Vec3], n: Vec3, tolerance: f32) -> Option<Vec3> {
    let (u, w) = n.any_orthonormal_pair();
    let (mut a, mut b) = ([Vec2::ZERO; MAX_VERTICES], [Vec2::ZERO; MAX_VERTICES]);
    for (flat, points) in [(&mut a, on_a), (&mut b, on_b)] {
        for (q, p) in flat.iter_mut().zip(points) {
            *q = Vec2::new(p.dot(u), p.dot(w));
        }
        in_order(&mut flat[..points.len()]);
    }
    let (a, b) = (&a[..on_a.len()], &b[..on_b.len()]);
    match (on_a, on_b) {
        ([p], _) => return holds(b, &side_lengths(b), a[0], tolerance).then_some(*p),
        (_, [p]) => return holds(a, &side_lengths(a), b[0], tolerance).then_some(*p),
        _ => {}
    }
    let (mut sum, mut count) = (Vec2::ZERO, 0.0);
    let mut add = |p: Vec2| {
        sum += p;
        count += 1.0;
    };
    for (inside, of) in [(a, b), (b, a)] {
        let lengths = side_lengths(of);
        for &p in inside {
            if holds(of, &lengths, p, tolerance) {
                add(p);
            }
        }
    }
    for (p, q) in sides(a) {
        for (r, s) in sides(b) {
            if let Some(x) = crossing(p, q, r, s, tolerance) {
                add(x);
            }
        }
    }
    if count == 0.0 {
        return None;
    }
    let middle = sum / count;
    let height = on_b.iter().map(|p| p.dot(n)).sum::<f32>() / on_b.len() as f32;
    Some(u * middle.x + w * middle.y + n * height)
}

/// Puts the corners of a convex polygon in order, counterclockwise around their mean, by a
/// measure of the angle that grows with it, from 0 to 4, as `atan2` does, but costs a division.
fn in_order(polygon: &mut [Vec2]) {
    if polygon.len() <= 2 {
        return;
    }
    let middle = polygon.iter().sum::<Vec2>() / polygon.len() as f32;
    let angle = |p: &Vec2| {
        let d = *p - middle;
        let along = d.x / (d.x.abs() + d.y.abs());
        if d.y < 0.0 { 3.0 + along } else { 1.0 - along }
    };
    polygon.sort_unstable_by(|p, q| angle(p).total_cmp(&angle(q)));
}

/// The sides of the polygon through `corners`, in order: one for two corners, a segment.
fn sides(corners: &[Vec2]) -> impl Iterator<Item = (Vec2, Vec2)> + '_ {
    let n = corners.len();
    let count = if n == 2 { 1 } else { n };
    (0..count).map(move |i| (corners[i], corners[(i + 1) % n]))
}

/// The lengths of the sides of the polygon through `corners`, in order, as [`sides`] has them.
fn side_lengths(corners: &[Vec2]) -> [f32; MAX_VERTICES] {
    let mut lengths = [0.0; MAX_VERTICES];
    for (length, (p, q)) in lengths.iter_mut().zip(sides(corners)) {
        *length = (q - p).length();
    }
    lengths
}

/// Whether the convex polygon through `corners`, in order, holds `p`, within `tolerance`: for two
/// corners, whether `p` is on the segment between them, and for one, whether it is that corner.
/// `lengths` are its sides'.
fn holds(corners: &[Vec2], lengths: &[f32], p: Vec2, tolerance: f32) -> bool {
    if let [c] = *corners {
        return p.distance(c) <= tolerance;
    }
    if let [a, b] = *corners {
        let (d, length) = (b - a, lengths[0]);
        // A segment of one point.
        if length <= tolerance {
            return p.distance(a) <= tolerance;
        }
        let along = (p - a).dot(d);
        return (d.perp_dot(p - a)).abs() <= tolerance * length
            && along >= -tolerance * length
            && along <= length * (length + tolerance);
    }
    (sides(corners).zip(lengths)).all(|((a, b), &length)| (b - a).perp_dot(p - a) >= -tolerance * length)
}

/// Where the segments from `p` to `q` and from `r` to `s` cross, if they do: `None` for parallel
/// ones, whose overlap's ends are each the end of one in the other, and for those so nearly
/// parallel that the gap between them changes by no more than `tolerance` along the longer.
/// Rounding turns two sides that are parallel, as a capsule's segment beside a polyhedron's edge,
/// by a little, and the point where their lines cross is then anywhere along them.
fn crossing(p: Vec2, q: Vec2, r: Vec2, s: Vec2, tolerance: f32) -> Option<Vec2> {
    let (d, e) = (q - p, s - r);
    let denominator = d.perp_dot(e);
    let (dd, ee) = (d.length_squared(), e.length_squared());
    if denominator * denominator * dd.max(ee) <= tolerance * tolerance * dd * ee {
        return None;
    }
    // Along each, from 0 to 1, times the denominator, without dividing by it.
    let (t, u) = ((r - p).perp_dot(e), (r - p).perp_dot(d));
    let within = |x: f32| {
        if denominator > 0.0 {
            0.0 <= x && x <= denominator
        } else {
            denominator <= x && x <= 0.0
        }
    };
    (denominator != 0.0 && within(t) && within(u)).then(|| p + d * (t / denominator))
}
