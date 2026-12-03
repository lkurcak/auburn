use super::*;
use crate::{Quat, Vec3};
use std::ops::Mul;

#[derive(Debug, Clone, Copy, PartialEq)]
#[cfg_attr(feature = "bevy", derive(bevy::prelude::Component))]
/// Apply translation, rotation, and scale in this order:
/// 1. Scale
/// 2. Rotate
/// 3. Translate
pub struct Transform3d {
    pub translation: Vec3,
    pub rotation: Quat,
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
    fn apply_to_origin(&self) -> Vec3 {
        self.translation
    }

    fn apply(&self, point: Vec3) -> Vec3 {
        self.rotation * (self.scale * point) + self.translation
    }

    fn support_direction(&self, dir: Vec3) -> Vec3 {
        self.scale * (self.rotation.inverse() * dir)
    }

    fn rotation_and_scale(&self) -> Option<(Quat, Vec3)> {
        Some((self.rotation, Vec3::splat(self.scale)))
    }
}

impl Transform3d {
    pub const IDENTITY: Self = Self {
        translation: Vec3::ZERO,
        rotation: Quat::IDENTITY,
        scale: 1.0,
    };

    pub const fn from_translation(translation: Vec3) -> Self {
        Self {
            translation,
            rotation: Quat::IDENTITY,
            scale: 1.0,
        }
    }

    pub const fn from_rotation(rotation: Quat) -> Self {
        Self {
            translation: Vec3::ZERO,
            rotation,
            scale: 1.0,
        }
    }

    pub const fn from_scale(scale: f32) -> Self {
        Self {
            translation: Vec3::ZERO,
            rotation: Quat::IDENTITY,
            scale,
        }
    }

    pub const fn with_translation(mut self, translation: Vec3) -> Self {
        self.translation = translation;
        self
    }

    pub const fn with_rotation(mut self, rotation: Quat) -> Self {
        self.rotation = rotation;
        self
    }

    pub const fn with_scale(mut self, scale: f32) -> Self {
        self.scale = scale;
        self
    }

    /// The transformation that undoes this one. It needs a nonzero scale.
    pub fn inverse(&self) -> Self {
        let rotation = self.rotation.inverse();
        Self {
            translation: rotation * -self.translation / self.scale,
            rotation,
            scale: 1.0 / self.scale,
        }
    }

    /// This transformation after `other`: `a.compose(&b).apply(p)` is `a.apply(b.apply(p))`,
    /// as `a * b` is.
    pub fn compose(&self, other: &Self) -> Self {
        Self {
            translation: self.rotation * (self.scale * other.translation) + self.translation,
            rotation: self.rotation * other.rotation,
            scale: self.scale * other.scale,
        }
    }
}

impl Mul<Transform3d> for Transform3d {
    type Output = Transform3d;

    /// Compose two transformations.
    /// `a * b` applies `b` first, then `a`.
    fn mul(self, rhs: Transform3d) -> Self::Output {
        self.compose(&rhs)
    }
}

impl Mul<Vec3> for Transform3d {
    type Output = Vec3;

    /// Apply the transformation to a point.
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
