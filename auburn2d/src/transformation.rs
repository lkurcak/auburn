use crate::Vec2;
use crate::rotor2d::Rotor2d;

#[cfg(feature = "bevy")]
pub mod bevy_transform;
pub mod scale_translate2d;
pub mod transform2d;
pub mod vec2;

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
    fn rotation_and_scale(&self) -> Option<(Rotor2d, Vec2)> {
        None
    }
}
