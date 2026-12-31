//! A cylinder against a flat face of a box or a polyhedron, by the face: a wheel on a road, or a
//! barrel on a floor. A cylinder's furthest point along a face's normal is one formula, so when it
//! comes to the face's plane is too, as exact as the shapes' places are, however large the face is.
//!
//! The faces' planes, each moved out by how far the cylinder reaches along its normal, are the faces of
//! a hull that holds the set of the moves that put the one shape onto the other. So where the path
//! misses the hull, the shapes miss, and where it enters it, by the last face whose plane the cylinder
//! comes to, is as early as they can touch. They do touch there if what the cylinder comes to the plane
//! with is on the face: the lowest point of a rim, the line along its side, or a flat side. Beside the
//! face, over an edge or a corner, the pair goes on through the shapes' support functions.
//!
//! Where they overlap now, the way out by the face that the cylinder is the least deep in is the shortest
//! if what of it is the deepest there is as far in from every other face: a ball of that radius around it
//! is in the shape then, and no shorter move takes it out. See [`FacePair::now`].
//!
//! It is out of line, as only a cylinder needs it, and each query takes it after an `if` on
//! [`can_be_pair`], in the code that goes through the support functions.

use crate::collider::Collider;
use crate::cast::{CastHit, is_at_rest};
use crate::interactions::bounding_box::is_even;
use crate::interactions::polyhedra::Polyhedron;
use crate::interactions::separating_axes::TOLERANCE;
use crate::shape::poly3d::Features;
use crate::shape::{Primitive, Shape};
use crate::transformation::{Transformation3d, turned};
use crate::{Quat, Vec3};

/// Whether shapes `S1` and `S2` can be a cylinder and a shape with flat faces, one each.
pub(super) const fn can_be_pair<S1: Shape, S2: Shape>() -> bool {
    const fn has_faces<S: Shape>() -> bool {
        S::BOX.0 || S::POLYHEDRON.0
    }
    (S1::CYLINDER.0 && has_faces::<S2>()) || (has_faces::<S1>() && S2::CYLINDER.0)
}

/// A cylinder where its transformation puts it: its middle, from where that puts its origin, so that it is
/// as precise far from the world's origin as near it, the unit vector along its axis, half its length and
/// its radius.
#[derive(Clone, Copy)]
struct Cylinder {
    middle: Vec3,
    axis: Vec3,
    half: f32,
    radius: f32,
}

impl Cylinder {
    /// `None` for any other shape, and for a cylinder that isn't scaled the same along every axis, or
    /// that has no axis.
    fn of<S: Shape, T: Transformation3d>(collider: &Collider<'_, S, T>) -> Option<Self> {
        let Primitive::Cylinder3d(cylinder) = collider.shape.primitive() else {
            return None;
        };
        let (rot, scale) = collider.transformation.rotation_and_scale()?;
        if !is_even(scale) {
            return None;
        }
        let along = turned(rot, scale * (cylinder.b - cylinder.a));
        let length = along.length();
        (length > 0.0 && length.is_finite()).then(|| Self {
            middle: turned(rot, scale * (0.5 * (cylinder.a + cylinder.b))),
            axis: along / length,
            half: 0.5 * length,
            radius: cylinder.radius * scale.x.abs(),
        })
    }

    /// How far it reaches from its middle along the unit vector `n`.
    fn reach(&self, n: Vec3) -> f32 {
        // By the cross product, which has the sine to a rounding where they are nearly parallel too.
        self.half * self.axis.dot(n).abs() + self.radius * self.axis.cross(n).length()
    }

    /// What of it is the furthest along the unit vector `n`, from its middle: a point, or the middle of
    /// a line or a flat side, within [`TOLERANCE`] of square on.
    fn furthest(&self, n: Vec3) -> Part {
        let along = self.axis.dot(n);
        let across = n - self.axis * along;
        let sine = across.length();
        let end = self.axis * self.half.copysign(along);
        if sine <= TOLERANCE {
            return Part::Side(end);
        }
        let rim = across * (self.radius / sine);
        if along.abs() <= TOLERANCE {
            Part::Line(rim)
        } else {
            Part::Point(end + rim)
        }
    }
}

/// What of a cylinder touches a plane, from the cylinder's middle.
enum Part {
    /// A point of a rim.
    Point(Vec3),
    /// A line along its side, by its middle.
    Line(Vec3),
    /// A flat side, by its middle.
    Side(Vec3),
}

/// The slabs between a box's or a polyhedron's opposite faces' planes, in its own frame.
#[derive(Clone, Copy)]
enum Slabs<'a> {
    Box(Vec3),
    /// A polyhedron's, and how much it is scaled.
    Poly(&'a Features, f32),
}

impl Slabs<'_> {
    fn count(&self) -> usize {
        match self {
            Slabs::Box(_) => 3,
            Slabs::Poly(features, _) => features.faces.len(),
        }
    }

    /// A slab's unit normal, and its least and greatest along it.
    fn get(&self, i: usize) -> (Vec3, f32, f32) {
        match self {
            Slabs::Box(half) => {
                let mut normal = Vec3::ZERO;
                normal[i] = 1.0;
                (normal, -half[i], half[i])
            }
            Slabs::Poly(features, scale) => {
                let face = &features.faces[i];
                let (lo, hi) = (scale * face.lo, scale * face.hi);
                (face.normal, lo.min(hi), lo.max(hi))
            }
        }
    }
}

/// A face: the slab it is of, its unit normal out of the shape, and how far along that it is, in the
/// shape's frame.
#[derive(Clone, Copy)]
struct Face {
    slab: usize,
    normal: Vec3,
    at: f32,
}

/// A cylinder and a shape with flat faces, in that one's frame. The cylinder is grown by a `skin`, 0 in
/// a query.
#[derive(Clone, Copy)]
pub(super) struct FacePair<'a> {
    cylinder: Cylinder,
    slabs: Slabs<'a>,
    skin: f32,
    /// Where the shape with the faces is, and how it is turned.
    origin: Vec3,
    rot: Quat,
    /// Where the cylinder's transformation puts its origin, and its middle from there.
    at: Vec3,
    middle: Vec3,
    /// Whether the cylinder is `b`.
    swapped: bool,
}

/// How a cast goes, by the faces.
pub(super) enum Faced {
    /// They never touch from now on.
    Never,
    /// They first touch on a face, or overlap now, touching counts.
    On(CastHit),
    /// The faces don't say: they touch beside a face, if at all.
    Unsure,
}

/// The way out of a face: how far, the contact's unit normal out of `b`, and a point of `b` where they
/// touch then, in the world.
#[derive(Clone, Copy)]
pub(super) struct WayOut {
    pub(super) depth: f32,
    pub(super) normal: Vec3,
    pub(super) point: Vec3,
}

impl<'a> FacePair<'a> {
    /// `a`, moved by `shift`, and `b`, with the cylinder grown by `skin`, or `None` if they aren't such a
    /// pair.
    pub(super) fn of<S1, S2, T1, T2>(
        a: &Collider<'a, S1, T1>,
        b: &Collider<'a, S2, T2>,
        shift: Vec3,
        skin: f32,
    ) -> Option<Self>
    where
        S1: Shape,
        S2: Shape,
        T1: Transformation3d,
        T2: Transformation3d,
    {
        if let Some(cylinder) = Cylinder::of(a) {
            let at = a.transformation.apply_to_origin();
            Some(Self::new((at, cylinder), flat(b)?, shift, skin, false))
        } else {
            let (at, cylinder) = (b.transformation.apply_to_origin(), Cylinder::of(b)?);
            Some(Self::new((at, cylinder), flat(a)?, -shift, skin, true))
        }
    }

    fn new(
        (at, cylinder): (Vec3, Cylinder),
        (origin, rot, slabs): (Vec3, Quat, Slabs<'a>),
        shift: Vec3,
        skin: f32,
        swapped: bool,
    ) -> Self {
        let back = rot.conjugate();
        Self {
            cylinder: Cylinder {
                middle: turned(back, at - origin + shift + cylinder.middle),
                axis: turned(back, cylinder.axis).normalize(),
                ..cylinder
            },
            slabs,
            skin,
            origin,
            rot,
            at,
            middle: cylinder.middle,
            swapped,
        }
    }

    /// The face that the cylinder is the least deep in, or the furthest out of, and how deep: less than
    /// 0 where it is out of it, so that they don't touch.
    fn least_deep(&self) -> (Face, f32) {
        let mut best = (Face { slab: 0, normal: Vec3::ZERO, at: 0.0 }, f32::INFINITY);
        for slab in 0..self.slabs.count() {
            let (n, lo, hi) = self.slabs.get(slab);
            let (reach, d) = (self.cylinder.reach(n) + self.skin, n.dot(self.cylinder.middle));
            let (over, under) = (hi + reach - d, d - (lo - reach));
            if over < best.1 {
                best = (Face { slab, normal: n, at: hi }, over);
            }
            if under < best.1 {
                best = (Face { slab, normal: -n, at: -lo }, under);
            }
        }
        best
    }

    /// The shortest way out for `a`, if they overlap now, touching counts, and `Some(None)` if a face's
    /// plane parts them. `None` where the faces don't say.
    pub(super) fn now(&self) -> Option<Option<WayOut>> {
        let (face, depth) = self.least_deep();
        if depth < 0.0 {
            return Some(None);
        }
        // What is the deepest in the face is as far in from every other.
        let (_, lo, hi) = self.slabs.get(face.slab);
        if 2.0 * depth > hi - lo {
            return None;
        }
        let deepest = |p: Vec3| self.cylinder.middle + p - self.skin * face.normal;
        self.part_on(face, deepest, depth)?;
        let (normal, point) = self.on_face(face, depth * face.normal)?;
        Some(Some(WayOut { depth, normal, point }))
    }

    /// How `a`, moving at `vel`, first touches `b` from now on, by the faces.
    pub(super) fn cast(&self, vel: Vec3) -> Faced {
        let now = || match self.now() {
            Some(None) => Faced::Never,
            Some(Some(WayOut { normal, point, .. })) => Faced::On(CastHit { time: 0.0, normal, point }),
            None => Faced::Unsure,
        };
        if is_at_rest(vel) {
            return now();
        }
        // `b` moving at `-vel` is `a` moving at `vel`.
        let vel = turned(self.rot.conjugate(), if self.swapped { -vel } else { vel });
        let (mut enter, mut leave) = (0.0f32, f32::INFINITY);
        let mut into = None;
        for slab in 0..self.slabs.count() {
            let (n, lo, hi) = self.slabs.get(slab);
            let reach = self.cylinder.reach(n) + self.skin;
            let (d, speed) = (n.dot(self.cylinder.middle), n.dot(vel));
            let (over, under) = (hi + reach - d, lo - reach - d);
            if speed == 0.0 {
                if over < 0.0 || under > 0.0 {
                    return Faced::Never;
                }
                continue;
            }
            let (first, last, face) = if speed < 0.0 {
                (over / speed, under / speed, Face { slab, normal: n, at: hi })
            } else {
                (under / speed, over / speed, Face { slab, normal: -n, at: -lo })
            };
            if first > enter {
                (enter, into) = (first, Some(face));
            }
            leave = leave.min(last);
        }
        if leave < enter {
            return Faced::Never;
        }
        let Some(face) = into else {
            return now();
        };
        // Not so far ahead that no number says when.
        if !enter.is_finite() {
            return Faced::Unsure;
        }
        match self.on_face(face, enter * vel) {
            Some((normal, point)) => Faced::On(CastHit { time: enter, normal, point }),
            None => Faced::Unsure,
        }
    }

    /// The contact's normal, out of `b`, and point, once the cylinder, moved by `shift` in the faces'
    /// frame, touches the plane of `face`: `None` if it doesn't touch it on the face.
    fn on_face(&self, face: Face, shift: Vec3) -> Option<(Vec3, Vec3)> {
        // Straight onto the plane of the face, past the skin, and but for a rounding of how far the
        // cylinder came.
        let onto = |p: Vec3| {
            let p = self.cylinder.middle + shift + p;
            p + face.normal * (face.at - face.normal.dot(p))
        };
        let from_middle = self.part_on(face, onto, 0.0)?;
        let normal = turned(self.rot, face.normal);
        Some(if self.swapped {
            (-normal, self.at + (self.middle + turned(self.rot, from_middle)))
        } else {
            (normal, self.origin + turned(self.rot, onto(from_middle)))
        })
    }

    /// The middle, from the cylinder's, of what of it is the furthest into `face` and in from every other
    /// face by `inset` or more, once `place` puts it, as from the cylinder's middle, on the face or in the
    /// shape: `None` if none of it is.
    fn part_on(&self, face: Face, place: impl Fn(Vec3) -> Vec3, inset: f32) -> Option<Vec3> {
        let Cylinder { axis, half, radius, .. } = self.cylinder;
        let clip = |p: Vec3, along: Vec3, far: f32| self.clip(face, place(p), along, far, inset);
        Some(match self.cylinder.furthest(-face.normal) {
            Part::Point(p) => {
                clip(p, Vec3::ZERO, 0.0)?;
                p
            }
            Part::Line(p) => p + axis * clip(p, axis, half)?,
            // The middle of a chord of the side across the middle of another, each as far as it is on
            // the face: the side's own middle, if all of it is.
            Part::Side(p) => {
                let u = face.normal.any_orthonormal_vector();
                let w = face.normal.cross(u);
                let chord = |u: Vec3, w: Vec3| {
                    let s = clip(p, u, radius)?;
                    let rest = (radius * radius - s * s).max(0.0).sqrt();
                    Some(p + u * s + w * clip(p + u * s, w, rest)?)
                };
                chord(u, w).or_else(|| chord(w, u))?
            }
        })
    }

    /// How far along the unit vector `along` from `p` the middle is of what is in from every face but
    /// `face` by `inset` or more, of the segment that reaches `far` from `p` both ways: `None` if none of it
    /// is.
    fn clip(&self, face: Face, p: Vec3, along: Vec3, far: f32, inset: f32) -> Option<f32> {
        let (mut from, mut to) = (-far, far);
        for slab in (0..self.slabs.count()).filter(|&slab| slab != face.slab) {
            let (n, lo, hi) = self.slabs.get(slab);
            let (lo, hi) = (lo + inset, hi - inset);
            // Drawn in by more than half its width, a slab holds nothing: a line that crosses it would
            // be clipped to what lies between its bounds, swapped.
            if lo > hi {
                return None;
            }
            let (d, slope) = (n.dot(p), n.dot(along));
            if slope == 0.0 {
                if d < lo || d > hi {
                    return None;
                }
                continue;
            }
            let (s, t) = ((lo - d) / slope, (hi - d) / slope);
            (from, to) = (from.max(s.min(t)), to.min(s.max(t)));
        }
        (from <= to).then_some(0.5 * (from + to))
    }
}

/// Where a box or a polyhedron is, how it is turned, and its slabs: `None` for any other shape, for a
/// polyhedron with no volume, and for one that isn't scaled the same along every axis.
fn flat<'a, S: Shape, T: Transformation3d>(
    collider: &Collider<'a, S, T>,
) -> Option<(Vec3, Quat, Slabs<'a>)> {
    match collider.shape.primitive() {
        Primitive::Box3d(shape) => {
            let (rot, scale) = collider.transformation.rotation_and_scale()?;
            let half = shape.half_size * scale.abs();
            Some((collider.transformation.apply_to_origin(), rot, Slabs::Box(half)))
        }
        Primitive::Poly3d(poly) => {
            let poly = Polyhedron::of(poly, collider.transformation)?;
            Some((poly.origin, poly.rot, Slabs::Poly(poly.features, poly.scale)))
        }
        _ => None,
    }
}
