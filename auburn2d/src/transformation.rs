//! What places a shape in the world: a `Vec2`, a [`ScaleTranslate2d`], a [`Transform2d`], with
//! the `bevy` feature bevy's `Transform`, or a transformation of the game's own, which
//! implements [`Transformation2d`].

use crate::Rotation2d;
use crate::Vec2;
use crate::sealed::Flag;

#[cfg(feature = "bevy")]
mod bevy_transform;
mod scale_translate2d;
mod transform2d;
mod vec2;

pub use scale_translate2d::ScaleTranslate2d;
pub use transform2d::Transform2d;

/// Places a shape in the world, as a [`Collider`](crate::prelude::Collider) does: a `Vec2`
/// translates it, a [`ScaleTranslate2d`] scales it too, a [`Transform2d`] turns it as well,
/// and, with the `bevy` feature, bevy's `Transform` can stretch it along its axes.
///
/// A transformation of the game's own implements the three methods without a default, which
/// are all the queries call. The built-in ones also invert and compose, as their own methods
/// and with `*`.
pub trait Transformation2d {
    /// Where the local origin ends up: the translation.
    fn apply_to_origin(&self) -> Vec2;

    /// Where the local point `point` ends up.
    fn apply(&self, point: Vec2) -> Vec2;

    /// Maps a world-space direction to the local-space direction with the same support point:
    /// the transpose of the linear part applied to `dir`, without the translation. Any positive
    /// multiple of it works as well.
    ///
    /// [`Collider`](crate::prelude::Collider)'s support function calls it.
    fn support_direction(&self, dir: Vec2) -> Vec2;

    /// The linear part, if it is a rotation after a scale along the local axes: the rotation,
    /// and the scale along x and y, negative to mirror. Then `apply(p)` is
    /// `rotation * (scale * p) + apply_to_origin()`.
    ///
    /// Casts use it to tell when a ball stays a ball and a box stays a box, and have exact
    /// formulas for some of those. The default, `None`, is always right: casts then go
    /// through the shapes' support functions.
    ///
    /// Give it wherever the linear part is one: the queries then measure a shape from its own
    /// origin, as precisely far from the world's as near it. With `None`, they round each point
    /// where it is in the world: 10,000 from its origin, one in 15 of the shortest ways out of a
    /// curved shape is turned by more than 0.01 rad, by up to 0.5.
    fn rotation_and_scale(&self) -> Option<(Rotation2d, Vec2)> {
        None
    }

    /// Whether it can turn a shape: `false` only if
    /// [`rotation_and_scale`](Self::rotation_and_scale) always gives no turn, as a `Vec2`'s and a
    /// [`ScaleTranslate2d`]'s do. A game's own transformation keeps `true`, which is always
    /// right: it can't name the constant's type, `sealed::Flag`, to set another.
    ///
    /// Two boxes under transformations that can't turn them are turned the same way. A query
    /// tests two boxes turned different ways only after an `if` on this constant, and on the
    /// shapes' `BOX`, and once it knows the types, rustc leaves the test out before LLVM sees
    /// it, as it leaves out the other pairs' code by the shapes' `BASIC`.
    #[doc(hidden)]
    const TURNS: Flag = Flag(true);

    /// Whether it can stretch a shape, scaling it by more along one axis than along the other:
    /// `false` only if [`rotation_and_scale`](Self::rotation_and_scale) always gives a rotation
    /// and a scale, and the scale is the same along both axes, but for its sign, as a `Vec2`'s, a
    /// [`ScaleTranslate2d`]'s and a [`Transform2d`]'s are. A game's own transformation keeps
    /// `true`, which is always right: it can't name the constant's type, `sealed::Flag`, to set
    /// another.
    ///
    /// A ball that isn't stretched stays a ball, and a capsule a capsule, each a polygon rounded
    /// by its radius. Stretched, they are curved with no radius to round them by, as a game's
    /// own shape can be, and only then does a cast through the support functions take its steps
    /// at a curve: after an `if` on this constant, and on the shapes' `CURVED` and `OWN`, and
    /// once it knows the types, rustc leaves the steps out of the code of every pair that can't
    /// be curved, before LLVM sees them.
    #[doc(hidden)]
    const STRETCHES: Flag = Flag(true);
}
