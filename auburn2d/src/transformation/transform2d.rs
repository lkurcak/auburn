use super::*;
use crate::Vec2;
use std::ops::Mul;

#[derive(Debug, Clone, Copy, PartialEq)]
#[cfg_attr(feature = "bevy", derive(bevy::prelude::Component))]
/// Places a shape by a scale, then a turn about its origin, then a move: `apply(p)` is
/// `rotation * (scale * p) + translation`. The scale is the same along both axes, so a ball stays
/// a ball and a box a box.
///
/// # Examples
///
/// ```
/// use auburn2d::prelude::*;
/// use std::f32::consts::FRAC_PI_2;
///
/// // Twice as large, turned by a quarter turn, and moved to (5, 0): the point (1, 0.5) goes to
/// // (2, 1), then to (-1, 2), then to (4, 2).
/// let transform = Transform2d::from_translation(Vec2::new(5.0, 0.0))
///     .with_angle(FRAC_PI_2)
///     .with_scale(2.0);
/// let p = transform.apply(Vec2::new(1.0, 0.5));
/// assert!((p - Vec2::new(4.0, 2.0)).length() < 1e-6);
/// ```
pub struct Transform2d {
    /// Where it moves the shape's origin to.
    pub translation: Vec2,
    /// How far it turns the shape, about its origin.
    pub rotation: Rotation2d,
    /// How many times larger it makes the shape.
    pub scale: f32,
}

impl Default for Transform2d {
    fn default() -> Self {
        Self {
            translation: Vec2::ZERO,
            rotation: Rotation2d::IDENTITY,
            scale: 1.0,
        }
    }
}

impl Transformation2d for Transform2d {
    const STRETCHES: Flag = Flag(false);

    fn apply_to_origin(&self) -> Vec2 {
        self.translation
    }

    fn apply(&self, point: Vec2) -> Vec2 {
        self.rotation * (self.scale * point) + self.translation
    }

    fn support_direction(&self, dir: Vec2) -> Vec2 {
        self.scale * (self.rotation.inverse() * dir)
    }

    fn rotation_and_scale(&self) -> Option<(Rotation2d, Vec2)> {
        Some((self.rotation, Vec2::splat(self.scale)))
    }
}

impl Transform2d {
    /// The transformation that leaves a shape as it is: a scale of 1, no turn and no move.
    pub const IDENTITY: Self = Self {
        translation: Vec2::ZERO,
        rotation: Rotation2d::IDENTITY,
        scale: 1.0,
    };

    /// A move by `translation` alone.
    pub const fn from_translation(translation: Vec2) -> Self {
        Self {
            translation,
            ..Self::IDENTITY
        }
    }

    /// A turn by `angle` alone, in radians from +x toward +y.
    pub fn from_angle(angle: f32) -> Self {
        Self {
            rotation: Rotation2d::from_angle(angle),
            ..Self::IDENTITY
        }
    }

    /// A turn by `rotation` alone.
    pub const fn from_rotation(rotation: Rotation2d) -> Self {
        Self {
            rotation,
            ..Self::IDENTITY
        }
    }

    /// A scale by `scale` alone.
    pub const fn from_scale(scale: f32) -> Self {
        Self {
            scale,
            ..Self::IDENTITY
        }
    }

    /// This transformation with `translation` in place of its own.
    pub const fn with_translation(mut self, translation: Vec2) -> Self {
        self.translation = translation;
        self
    }

    /// This transformation turning by `angle` in place of its own rotation, in radians from +x
    /// toward +y.
    pub fn with_angle(mut self, angle: f32) -> Self {
        self.rotation = Rotation2d::from_angle(angle);
        self
    }

    /// This transformation with `rotation` in place of its own.
    pub const fn with_rotation(mut self, rotation: Rotation2d) -> Self {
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
            translation: (rotation * -self.translation) / self.scale,
            rotation,
            scale: 1.0 / self.scale,
        }
    }

    /// This transformation after `other`: `a.compose(&b).apply(p)` is `a.apply(b.apply(p))`,
    /// as `a * b` is.
    pub fn compose(&self, other: &Self) -> Self {
        // r_a * (s_a * (r_b * (s_b * x) + t_b)) + t_a
        //     = (r_a * r_b) * ((s_a * s_b) * x) + r_a * (s_a * t_b) + t_a
        Self {
            translation: self.rotation * (self.scale * other.translation) + self.translation,
            rotation: self.rotation * other.rotation,
            scale: self.scale * other.scale,
        }
    }
}

impl Mul<Transform2d> for Transform2d {
    type Output = Transform2d;

    /// This transformation after `rhs`, as [`compose`](Self::compose) gives: `a * b` applies `b`
    /// first, then `a`.
    fn mul(self, rhs: Transform2d) -> Self::Output {
        self.compose(&rhs)
    }
}

impl Mul<Vec2> for Transform2d {
    type Output = Vec2;

    /// Where the point `rhs` ends up, as [`apply`](Transformation2d::apply) gives.
    fn mul(self, rhs: Vec2) -> Self::Output {
        self.apply(rhs)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn compose() {
        let a = Transform2d::from_translation(Vec2::new(1.0, 2.0))
            .with_angle(std::f32::consts::FRAC_PI_2)
            .with_scale(2.0);
        let b = Transform2d::from_translation(Vec2::new(3.0, 4.0))
            .with_angle(std::f32::consts::FRAC_PI_4)
            .with_scale(3.0);
        let composed = a.compose(&b);

        // Verify that apply is consistent with compose:
        // a.compose(&b) means apply b first, then a.
        let point = Vec2::new(5.0, 7.0);
        let expected = a.apply(b.apply(point));
        let actual = composed.apply(point);
        assert!(
            (expected - actual).length() < 1e-5,
            "compose does not match sequential apply: expected {:?}, got {:?}",
            expected,
            actual
        );
    }

    #[test]
    fn mul_consistency() {
        let a = Transform2d::from_translation(Vec2::new(1.0, 2.0))
            .with_angle(std::f32::consts::FRAC_PI_2)
            .with_scale(2.0);
        let b = Transform2d::from_translation(Vec2::new(3.0, 4.0))
            .with_angle(std::f32::consts::FRAC_PI_4)
            .with_scale(3.0);
        let point = Vec2::new(5.0, 7.0);

        // * for compose is consistent with apply
        let composed = a.compose(&b);
        assert_eq!(a * b, composed, "a * b != a.compose(&b)");

        let diff = |x: Vec2, y: Vec2| (x - y).length() < 1e-5;
        assert!(
            diff((a * b) * point, a * (b * point)),
            "(a * b) * point != a * (b * point)"
        );
    }
}
