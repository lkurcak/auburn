//! A polyhedron against a point, a box, a segment or another polyhedron, by the separating axis
//! test: whether they overlap, the shortest move that parts them, the casts, and where a cast's
//! shapes touch, as for two turned boxes and a segment against a box, in [`separating_axes`].
//! Against a ball and a capsule, whether they overlap and the shortest move that parts them, by
//! the test of the core, a ball's center or a capsule's segment, where it is in the polyhedron,
//! and by GJK's distance where it isn't, as for a capsule against a turned box: see
//! [`rounded_way_out`].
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
use crate::cast::{CastHit, from_span, is_at_rest};
use crate::collider::Collider;
use crate::interactions::cast::{Cuboid, Form, Segment};
use crate::interactions::generic::length_and_direction;
use crate::interactions::separating_axes::{self, Axes, Facing, Frame, TOLERANCE};
use crate::shape::poly3d::{self, Features};
use crate::shape::{Poly3d, Primitive, Shape};
use crate::transformation::Transformation3d;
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

/// When `a`, moving at `vel`, given as its three components, overlaps `b`, over all of time, for
/// a polyhedron's pair that [`pays`]: from when to when, `None` inside if never, and `None`
/// outside for any other pair. The casts take `vel` so, as the out-of-line copies in
/// [`cast`](super::cast) do.
///
/// A ball's and a capsule's pairs are `None` outside too, and go through support functions, but
/// at rest, where they take `collides`' answer, so that the two agree.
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
    if let Some((pair, _)) = rounded(a, b) {
        // Overlapping at rest is overlapping over all of time.
        let all_of_time = (f32::NEG_INFINITY, f32::INFINITY);
        return is_at_rest(vel).then(|| pair.way_out().map(|_| all_of_time));
    }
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
/// `None` outside for any other pair.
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
    span(&a, &b, Vec3::new(x, y, z)).map(from_span::toi)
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
    span(&a, &b, Vec3::new(x, y, z)).map(from_span::toi_and_exit)
}

/// [`Collider::cast`] as [`toi`] has it: when `a` and `b` first touch from now on, the normal of
/// the slab that `a` enters last, and where they touch, by [`contact_point`]. If they overlap
/// now, they part by the shortest move instead. A ball's and a capsule's pairs at rest, as
/// [`span`] has them, by [`rounded_hit`].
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
        separating_axes::hit_by_slabs::<InPoly<'a, A>>(a, b, vel, |shift, normal| {
            contact_point(&A::new(a, b), b, shift, normal)
        })
    }
    let vel = Vec3::new(x, y, z);
    let (hit, swapped) = if let Some((pair, swapped)) = rounded(&a, &b) {
        if !is_at_rest(vel) {
            return None;
        }
        (pair.hit(), swapped)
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
    origin: Vec3,
    rot: Quat,
    scale: f32,
    features: &'a Features,
}

impl<'a> Polyhedron<'a> {
    /// The polyhedron `shape` where `transformation` puts it, if it has volume and is scaled the
    /// same along every axis.
    fn of<T: Transformation3d>(shape: &'a Poly3d, transformation: &T) -> Option<Self> {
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

    /// How far a rounding of it is, by its size.
    fn tolerance(&self) -> f32 {
        TOLERANCE * self.features.size * self.scale.abs()
    }

    /// Its vertex that reaches the furthest along `dir`, in its frame: its support function, for
    /// GJK.
    fn support(&self, dir: Vec3) -> Vec3 {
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

impl Frame for Polyhedron<'_> {
    #[inline]
    fn turned_in(&self, v: Vec3) -> Vec3 {
        if self.upright() {
            v
        } else {
            self.rot.inverse() * v
        }
    }

    fn in_world(&self, v: Vec3) -> Vec3 {
        if self.upright() { v } else { self.rot * v }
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

/// The pair of the shape of form `form` and `poly`, if the test takes it.
fn with(form: Form, poly: Polyhedron<'_>) -> Option<Pair<'_>> {
    Some(match form {
        Form::Point(p) => Pair::Point(p, poly),
        Form::Cuboid(c) => Pair::Box(c, poly),
        Form::Segment(s) => Pair::Segment(s, poly),
        _ => return None,
    })
}

/// A ball's or a capsule's pair with a polyhedron, `b`: the ball's center or the capsule's
/// segment, its radius, and the polyhedron.
enum Rounded<'a> {
    Ball(Vec3, f32, Polyhedron<'a>),
    Capsule(Segment, f32, Polyhedron<'a>),
}

impl Rounded<'_> {
    /// The way out of `b` and how far, by [`rounded_way_out`]: `None` if they don't overlap.
    fn way_out(&self) -> Option<(Vec3, f32)> {
        match self {
            Rounded::Ball(p, r, b) => rounded_way_out::<PointIn>(p, *r, b),
            Rounded::Capsule(s, r, b) => rounded_way_out::<SegmentIn>(s, *r, b),
        }
    }

    /// Where they touch at rest, by [`rounded_hit`].
    fn hit(&self) -> Option<(CastHit, Vec3)> {
        match self {
            Rounded::Ball(p, r, b) => rounded_hit::<PointIn>(p, *r, b),
            Rounded::Capsule(s, r, b) => rounded_hit::<SegmentIn>(s, *r, b),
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

/// The pair of the shape of form `form`, if it is a ball or a capsule, and the polyhedron that
/// `poly` finds, if the test takes it.
#[cfg_attr(not(debug_assertions), inline(always))]
fn rounded_with<'a>(
    form: Form,
    poly: impl FnOnce() -> Option<Polyhedron<'a>>,
) -> Option<Rounded<'a>> {
    match form {
        Form::Ball(p, r) => Some(Rounded::Ball(p, r, poly()?)),
        Form::Rounded(c, r) => {
            let poly = poly()?;
            // Its segment, from its center to either end, as its box has it.
            let end = c.in_world(c.half);
            let segment = Segment {
                origin: c.center,
                ends: [-end, end],
            };
            // A segment's axes are its crossings with each of the polyhedron's edges.
            (poly.features.edges.len() <= MAX_EDGE_PAIRS).then_some(Rounded::Capsule(
                segment, r, poly,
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
    type World;

    /// Whether each of its edges' arcs is the whole circle, as a box's and a segment's are, so
    /// that the other's arc alone says whether they cross.
    const WHOLE_CIRCLES: bool;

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

    /// How far a rounding of it is, by its size.
    fn tolerance(&self) -> f32;
}

/// A point, in a polyhedron's frame.
struct PointIn(Vec3);

impl<'a> InFrame<'a> for PointIn {
    type World = Vec3;
    const WHOLE_CIRCLES: bool = true;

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
            axes: Mat3::from_quat(b.rot.inverse() * c.rot),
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
        let turn = Mat3::from_quat(b.rot.inverse() * a.rot);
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

    fn tolerance(&self) -> f32 {
        self.a.tolerance()
    }
}

/// The core of a ball or a capsule, its center or its segment, in a polyhedron's frame, which GJK
/// takes by its support function.
trait CoreIn<'a>: InFrame<'a> {
    /// Its point that reaches the furthest along `dir`.
    fn support(&self, dir: Vec3) -> Vec3;
}

impl CoreIn<'_> for PointIn {
    fn support(&self, _: Vec3) -> Vec3 {
        self.0
    }
}

impl CoreIn<'_> for SegmentIn {
    fn support(&self, dir: Vec3) -> Vec3 {
        let [p, q] = self.0;
        if (q - p).dot(dir) > 0.0 { q } else { p }
    }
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
    let Some((distance, normal)) = near.and_then(|(near, _)| length_and_direction(-near)) else {
        // In it by rounding, where the test has them apart: touching, across the axis that has
        // them apart the most.
        return Some((b.in_world(normal), radius));
    };
    (distance <= radius).then(|| (b.in_world(normal), radius - distance))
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
    let (normal, depth) = rounded_way_out::<A>(a, radius, b)?;
    let shift = depth * normal;
    let point = contact_point(&A::new(a, b), b, shift - radius * normal, normal);
    let hit = CastHit {
        time: 0.0,
        normal,
        point,
    };
    Some((hit, shift))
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
/// normal, out of `b`: where the face, edge or corner of each that faces the other overlap, as
/// [`touching`] finds it, on `b`'s, in the world.
fn contact_point<'a, A: InFrame<'a>>(a: &A, b: &Polyhedron<'a>, shift: Vec3, normal: Vec3) -> Vec3 {
    let n = b.turned_in(normal);
    let shift = b.turned_in(shift);
    let (mut on_a, mut on_b) = (Points::new(), Points::new());
    a.facing(-n, &mut on_a);
    for p in &mut on_a.at[..on_a.len] {
        *p += shift;
    }
    b.facing(n, &mut on_b);
    let tolerance = a.tolerance().max(b.tolerance());
    b.origin + b.in_world(touching(on_a.as_slice(), on_b.as_slice(), n, tolerance))
}

/// Where the face, edge or corner of `a` through `on_a` overlaps `b`'s, through `on_b`, which
/// touch across the unit vector `n`, within `tolerance`.
///
/// Where either is a corner, it is that corner. Otherwise it is the mean of the corners of where
/// they overlap, in the plane across `n`, on `b`'s: of the points of each that are in the other,
/// and of where their sides cross, which are those corners, but that one at a side of both is
/// counted twice. Where rounding leaves none, it is between the two, and in either case, as
/// far along `n` as `b`'s.
fn touching(on_a: &[Vec3], on_b: &[Vec3], n: Vec3, tolerance: f32) -> Vec3 {
    match (on_a, on_b) {
        ([p], _) | (_, [p]) => return *p,
        _ => {}
    }
    let (u, w) = n.any_orthonormal_pair();
    let (mut a, mut b) = ([Vec2::ZERO; MAX_VERTICES], [Vec2::ZERO; MAX_VERTICES]);
    for (flat, points) in [(&mut a, on_a), (&mut b, on_b)] {
        for (q, p) in flat.iter_mut().zip(points) {
            *q = Vec2::new(p.dot(u), p.dot(w));
        }
        in_order(&mut flat[..points.len()]);
    }
    let (a, b) = (&a[..on_a.len()], &b[..on_b.len()]);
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
            if let Some(x) = crossing(p, q, r, s) {
                add(x);
            }
        }
    }
    let middle = if count > 0.0 {
        sum / count
    } else {
        let mean = |points: &[Vec2]| points.iter().sum::<Vec2>() / points.len() as f32;
        0.5 * (mean(a) + mean(b))
    };
    let height = on_b.iter().map(|p| p.dot(n)).sum::<f32>() / on_b.len() as f32;
    u * middle.x + w * middle.y + n * height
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
/// corners, whether `p` is on the segment between them. `lengths` are its sides'.
fn holds(corners: &[Vec2], lengths: &[f32], p: Vec2, tolerance: f32) -> bool {
    if let [a, b] = *corners {
        let (d, length) = (b - a, lengths[0]);
        let along = (p - a).dot(d);
        return (d.perp_dot(p - a)).abs() <= tolerance * length
            && along >= -tolerance * length
            && along <= length * (length + tolerance);
    }
    (sides(corners).zip(lengths)).all(|((a, b), &length)| (b - a).perp_dot(p - a) >= -tolerance * length)
}

/// Where the segments from `p` to `q` and from `r` to `s` cross, if they do: `None` for parallel
/// ones, whose overlap's ends are each the end of one in the other.
fn crossing(p: Vec2, q: Vec2, r: Vec2, s: Vec2) -> Option<Vec2> {
    let (d, e) = (q - p, s - r);
    let denominator = d.perp_dot(e);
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
