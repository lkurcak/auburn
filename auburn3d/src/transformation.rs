//! What places a shape in the world: a `Vec3`, a [`ScaleTranslate3d`], a [`Transform3d`], with
//! the `bevy` feature bevy's `Transform`, or a transformation of the game's own, which
//! implements [`Transformation3d`].

use crate::sealed::Flag;
use crate::{Quat, Vec3, Vec3A, Vec3Swizzles, Vec4, Vec4Swizzles};

#[cfg(feature = "bevy")]
mod bevy_transform;
mod scale_translate3d;
mod transform3d;
mod vec3;

pub use scale_translate3d::ScaleTranslate3d;
pub use transform3d::Transform3d;

/// The turn by `b` and then by `a`, `a * b`, summed in the same order on every processor: glam's `*`
/// has an order of its own where it takes no SIMD, as on the web. This is the one it has elsewhere.
#[cfg_attr(not(debug_assertions), inline(always))]
pub(crate) fn product(a: Quat, b: Quat) -> Quat {
    let [x, y, z, w] = a.to_array().map(Vec4::splat);
    let b = Vec4::from(b);
    let by_wx = w * b + x * b.wzyx() * Vec4::new(1.0, -1.0, 1.0, -1.0);
    let by_yz = y * b.zwxy() * Vec4::new(1.0, 1.0, -1.0, -1.0)
        + z * b.yxwz() * Vec4::new(-1.0, 1.0, 1.0, -1.0);
    Quat::from_vec4(by_wx + by_yz)
}

/// `v` turned by `q`, `q * v`, rounded the same way on every processor: since 0.33, which bevy takes,
/// glam's `*` leaves out a rounding of its cross product on ARM, and on x86-64 built with FMA.
///
/// As glam's, in four lanes: by `Vec3`s, a segment's queries took up to 2.8 times as long.
#[cfg_attr(not(debug_assertions), inline(always))]
pub(crate) fn turned(q: Quat, v: Vec3) -> Vec3 {
    let (q, v) = (Vec4::from(q), Vec3A::from(v));
    let (axis, w) = (Vec3A::from_vec4(q), Vec3A::from_vec4(q.wwww()));
    let cross = (axis.zxy() * v - v.zxy() * axis).zxy();
    let turned = v * (w * w - axis.dot_into_vec(axis))
        + axis * (v.dot_into_vec(axis) * 2.0)
        + cross * (w * 2.0);
    turned.into()
}

/// Places a shape in the world, as a [`Collider`](crate::prelude::Collider) does: a `Vec3`
/// translates it, a [`ScaleTranslate3d`] scales it too, a [`Transform3d`] turns it as well,
/// and, with the `bevy` feature, bevy's `Transform` can stretch it along its axes.
///
/// A transformation of the game's own implements the three methods without a default, which
/// are all the queries call. The built-in ones also invert and compose, as their own methods
/// and with `*`.
pub trait Transformation3d {
    /// Where the local origin ends up: the translation.
    fn apply_to_origin(&self) -> Vec3;

    /// Where the local point `point` ends up.
    fn apply(&self, point: Vec3) -> Vec3;

    /// Maps a world-space direction to the local-space direction with the same support point:
    /// the transpose of the linear part applied to `dir`, without the translation. Any positive
    /// multiple of it works as well.
    ///
    /// [`Collider`](crate::prelude::Collider)'s support function calls it.
    fn support_direction(&self, dir: Vec3) -> Vec3;

    /// The linear part, if it is a rotation after a scale along the local axes: the rotation,
    /// and the scale along x, y and z, negative to mirror. Then `apply(p)` is
    /// `rotation * (scale * p) + apply_to_origin()`.
    ///
    /// Casts use it to tell when a ball stays a ball, and have exact formulas for some of
    /// those. The default, `None`, is always right: casts then go through the shapes' support
    /// functions, and [`each_touch`](crate::prelude::Collider::each_touch) gives one place, as it knows
    /// no faces.
    ///
    /// Give it wherever the linear part is one: the queries then measure a shape from its own
    /// origin, as precisely far from the world's as near it. With `None`, they round each point
    /// where it is in the world: 10,000 from its origin, one in 14 of the shortest ways out of a
    /// curved shape is turned by more than 0.01 rad, by up to 0.2.
    fn rotation_and_scale(&self) -> Option<(Quat, Vec3)> {
        None
    }

    /// Whether it can turn a shape: `false` only if
    /// [`rotation_and_scale`](Self::rotation_and_scale) always gives no turn, as a `Vec3`'s and a
    /// [`ScaleTranslate3d`]'s do. A game's own transformation keeps `true`, which is always
    /// right: it can't name the constant's type, `sealed::Flag`, to set another.
    ///
    /// Two boxes under transformations that can't turn them are turned the same way. A query
    /// tests two boxes turned different ways only after an `if` on this constant, and on the
    /// shapes' `BOX`, and once it knows the types, rustc leaves the test out before LLVM sees
    /// it, as it leaves out the other pairs' code by the shapes' `BASIC`.
    #[doc(hidden)]
    const TURNS: Flag = Flag(true);

    /// Whether it can stretch a shape, scaling it by more along one axis than along another:
    /// `false` only if [`rotation_and_scale`](Self::rotation_and_scale) always gives a rotation
    /// and a scale, and the scale is the same along every axis, but for its sign, as a `Vec3`'s, a
    /// [`ScaleTranslate3d`]'s and a [`Transform3d`]'s are. A game's own transformation keeps
    /// `true`, which is always right: it can't name the constant's type, `sealed::Flag`, to set
    /// another.
    ///
    /// A ball that isn't stretched stays a ball, and a capsule a capsule, each a polytope rounded
    /// by its radius. Stretched, they are curved with no radius to round them by, as a game's
    /// own shape can be, and only then does a cast through the support functions take its steps
    /// at a curve: after an `if` on this constant, and on the shapes' `CURVED` and `OWN`, and
    /// once it knows the types, rustc leaves the steps out of the code of every pair that can't
    /// be curved, before LLVM sees them.
    #[doc(hidden)]
    const STRETCHES: Flag = Flag(true);
}
