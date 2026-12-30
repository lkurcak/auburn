use super::*;
use crate::{Quat, Vec3};
use std::ops::Mul;

#[derive(Debug, Clone, Copy, PartialEq)]
#[cfg_attr(feature = "bevy", derive(bevy::prelude::Component))]
/// Places a shape by a scale, then a turn about its origin, then a move: `apply(p)` is
/// `rotation * (scale * p) + translation`. The scale is the same along every axis, so a ball stays
/// a ball and a box a box.
///
/// # Examples
///
/// ```
/// use auburn3d::prelude::*;
/// use std::f32::consts::FRAC_PI_2;
///
/// // Twice as large, turned by a quarter turn about z, and moved to (5, 0, 0): the point
/// // (1, 0.5, 1) goes to (2, 1, 2), then to (-1, 2, 2), then to (4, 2, 2).
/// let transform = Transform3d::from_translation(Vec3::new(5.0, 0.0, 0.0))
///     .with_rotation(Quat::from_rotation_z(FRAC_PI_2))
///     .with_scale(2.0);
/// let p = transform.apply(Vec3::new(1.0, 0.5, 1.0));
/// assert!((p - Vec3::new(4.0, 2.0, 2.0)).length() < 1e-6);
/// ```
pub struct Transform3d {
    /// Where it moves the shape's origin to.
    pub translation: Vec3,
    /// How it turns the shape, about its origin: a quaternion of unit length.
    pub rotation: Quat,
    /// How many times larger it makes the shape.
    pub scale: f32,
}

impl Default for Transform3d {
    fn default() -> Self {
        Self {
            translation: Vec3::ZERO,
            rotation: Quat::IDENTITY,
            scale: 1.0,
        }
    }
}

impl Transformation3d for Transform3d {
    const STRETCHES: Flag = Flag(false);

    fn apply_to_origin(&self) -> Vec3 {
        self.translation
    }

    fn apply(&self, point: Vec3) -> Vec3 {
        turned(self.rotation, self.scale * point) + self.translation
    }

    fn support_direction(&self, dir: Vec3) -> Vec3 {
        self.scale * turned(self.rotation.inverse(), dir)
    }

    fn rotation_and_scale(&self) -> Option<(Quat, Vec3)> {
        Some((self.rotation, Vec3::splat(self.scale)))
    }
}

impl Transform3d {
    /// The transformation that leaves a shape as it is: a scale of 1, no turn and no move.
    pub const IDENTITY: Self = Self {
        translation: Vec3::ZERO,
        rotation: Quat::IDENTITY,
        scale: 1.0,
    };

    /// A move by `translation` alone.
    pub const fn from_translation(translation: Vec3) -> Self {
        Self {
            translation,
            rotation: Quat::IDENTITY,
            scale: 1.0,
        }
    }

    /// A turn by `rotation` alone.
    pub const fn from_rotation(rotation: Quat) -> Self {
        Self {
            translation: Vec3::ZERO,
            rotation,
            scale: 1.0,
        }
    }

    /// A scale by `scale` alone.
    pub const fn from_scale(scale: f32) -> Self {
        Self {
            translation: Vec3::ZERO,
            rotation: Quat::IDENTITY,
            scale,
        }
    }

    /// This transformation with `translation` in place of its own.
    pub const fn with_translation(mut self, translation: Vec3) -> Self {
        self.translation = translation;
        self
    }

    /// This transformation with `rotation` in place of its own.
    pub const fn with_rotation(mut self, rotation: Quat) -> Self {
        self.rotation = rotation;
        self
    }

    /// This transformation with `scale` in place of its own.
    pub const fn with_scale(mut self, scale: f32) -> Self {
        self.scale = scale;
        self
    }

    /// The transformation that undoes this one. It needs a nonzero scale.
    pub fn inverse(&self) -> Self {
        let rotation = self.rotation.inverse();
        Self {
            translation: turned(rotation, -self.translation) / self.scale,
            rotation,
            scale: 1.0 / self.scale,
        }
    }

    /// This transformation after `other`: `a.compose(&b).apply(p)` is `a.apply(b.apply(p))`,
    /// as `a * b` is.
    pub fn compose(&self, other: &Self) -> Self {
        Self {
            translation: turned(self.rotation, self.scale * other.translation) + self.translation,
            rotation: product(self.rotation, other.rotation),
            scale: self.scale * other.scale,
        }
    }
}

impl Mul<Transform3d> for Transform3d {
    type Output = Transform3d;

    /// This transformation after `rhs`, as [`compose`](Self::compose) gives: `a * b` applies `b`
    /// first, then `a`.
    fn mul(self, rhs: Transform3d) -> Self::Output {
        self.compose(&rhs)
    }
}

impl Mul<Vec3> for Transform3d {
    type Output = Vec3;

    /// Where the point `rhs` ends up, as [`apply`](Transformation3d::apply) gives.
    fn mul(self, rhs: Vec3) -> Self::Output {
        self.apply(rhs)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn compose() {
        let a = Transform3d::from_translation(Vec3::new(1.0, 2.0, 3.0))
            .with_rotation(Quat::from_rotation_y(std::f32::consts::FRAC_PI_2));
        let b = Transform3d::from_translation(Vec3::new(3.0, 4.0, 5.0))
            .with_rotation(Quat::from_rotation_z(std::f32::consts::FRAC_PI_4));
        let composed = a.compose(&b);

        let point = Vec3::new(5.0, 7.0, 9.0);
        let expected = a.apply(b.apply(point));
        let actual = composed.apply(point);
        assert!(
            (expected - actual).length() < 1e-5,
            "compose does not match sequential apply"
        );
    }
}
