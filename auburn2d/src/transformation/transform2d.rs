use super::*;
use crate::Vec2;
use std::ops::Mul;

#[derive(Debug, Clone, Copy, PartialEq)]
#[cfg_attr(feature = "bevy", derive(bevy::prelude::Component))]
/// Apply translation, rotation, and scale in this order:
/// 1. Scale
/// 1. Rotate
/// 1. Translate
pub struct Transform2d {
    pub translation: Vec2,
    pub rotation: Rotor2d,
    pub scale: f32,
}

impl Default for Transform2d {
    fn default() -> Self {
        Self {
            translation: Vec2::ZERO,
            rotation: Rotor2d::IDENTITY,
            scale: 1.0,
        }
    }
}

impl Transformation2d for Transform2d {
    fn apply_to_origin(&self) -> Vec2 {
        self.translation
    }

    fn apply(&self, point: Vec2) -> Vec2 {
        self.rotation * (self.scale * point) + self.translation
    }

    fn support_direction(&self, dir: Vec2) -> Vec2 {
        self.scale * (self.rotation.inverse() * dir)
    }

    fn rotation_and_scale(&self) -> Option<(Rotor2d, Vec2)> {
        Some((self.rotation, Vec2::splat(self.scale)))
    }
}

#[cfg(feature = "bevy")]
impl From<Transform2d> for bevy::prelude::Isometry2d {
    fn from(value: Transform2d) -> Self {
        let (cos, sin) = value.rotation.to_cos_sin();
        Self {
            rotation: bevy::math::Rot2::from_sin_cos(sin, cos),
            translation: value.translation,
        }
    }
}

impl Transform2d {
    pub const IDENTITY: Self = Self {
        translation: Vec2::ZERO,
        rotation: Rotor2d::IDENTITY,
        scale: 1.0,
    };

    pub fn from_translation(translation: Vec2) -> Self {
        Self {
            translation,
            ..Default::default()
        }
    }

    pub fn from_angle(angle: f32) -> Self {
        Self {
            rotation: Rotor2d::radians(angle),
            ..Default::default()
        }
    }

    pub fn from_rotation(rotation: Rotor2d) -> Self {
        Self {
            rotation,
            ..Default::default()
        }
    }

    pub fn from_scale(scale: f32) -> Self {
        Self {
            scale,
            ..Default::default()
        }
    }

    pub fn with_translation(mut self, translation: Vec2) -> Self {
        self.translation = translation;
        self
    }

    pub fn with_angle(mut self, angle: f32) -> Self {
        self.rotation = Rotor2d::radians(angle);
        self
    }

    pub fn with_rotation(mut self, rotation: Rotor2d) -> Self {
        self.rotation = rotation;
        self
    }

    pub fn with_scale(mut self, scale: f32) -> Self {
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

    /// Compose two transformations.
    /// `a * b` applies `b` first, then `a`.
    fn mul(self, rhs: Transform2d) -> Self::Output {
        self.compose(&rhs)
    }
}

impl Mul<&Transform2d> for Transform2d {
    type Output = Transform2d;

    /// Compose two transformations.
    /// `a * b` applies `b` first, then `a`.
    fn mul(self, rhs: &Transform2d) -> Self::Output {
        self.compose(rhs)
    }
}

impl Mul<Transform2d> for &Transform2d {
    type Output = Transform2d;

    /// Compose two transformations.
    /// `a * b` applies `b` first, then `a`.
    fn mul(self, rhs: Transform2d) -> Self::Output {
        self.compose(&rhs)
    }
}

impl Mul<&Transform2d> for &Transform2d {
    type Output = Transform2d;

    /// Compose two transformations.
    /// `a * b` applies `b` first, then `a`.
    fn mul(self, rhs: &Transform2d) -> Self::Output {
        self.compose(rhs)
    }
}

impl Mul<Vec2> for Transform2d {
    type Output = Vec2;

    /// Apply the transformation to a point.
    fn mul(self, rhs: Vec2) -> Self::Output {
        self.apply(rhs)
    }
}

impl Mul<&Vec2> for Transform2d {
    type Output = Vec2;

    /// Apply the transformation to a point.
    fn mul(self, rhs: &Vec2) -> Self::Output {
        self.apply(*rhs)
    }
}

impl Mul<Vec2> for &Transform2d {
    type Output = Vec2;

    /// Apply the transformation to a point.
    fn mul(self, rhs: Vec2) -> Self::Output {
        self.apply(rhs)
    }
}

impl Mul<&Vec2> for &Transform2d {
    type Output = Vec2;

    /// Apply the transformation to a point.
    fn mul(self, rhs: &Vec2) -> Self::Output {
        self.apply(*rhs)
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
    // The references are what is tested: `*` takes them as well.
    #[allow(clippy::op_ref)]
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
        assert_eq!(a * &b, composed, "a * &b != a.compose(&b)");
        assert_eq!(&a * b, composed, "&a * b != a.compose(&b)");
        assert_eq!(&a * &b, composed, "&a * &b != a.compose(&b)");

        let diff = |x: Vec2, y: Vec2| (x - y).length() < 1e-5;
        assert!(
            diff((a * b) * point, a * (b * point)),
            "(a * b) * point != a * (b * point)"
        );
    }
}
