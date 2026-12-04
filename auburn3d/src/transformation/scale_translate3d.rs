use crate::sealed::Flag;
use crate::{Quat, Vec3};
use std::ops::Mul;

use super::Transformation3d;

#[derive(Debug, Clone, Copy, PartialEq)]
/// A transformation representing a uniform scale followed by a translation.
///
/// This transformation is defined by `x' = scale * x + translation`.
pub struct ScaleTranslate3d {
    pub translation: Vec3,
    pub scale: f32,
}

impl Transformation3d for ScaleTranslate3d {
    const TURNS: Flag = Flag(false);

    fn apply_to_origin(&self) -> Vec3 {
        self.translation
    }

    fn apply(&self, point: Vec3) -> Vec3 {
        point * self.scale + self.translation
    }

    fn support_direction(&self, dir: Vec3) -> Vec3 {
        dir * self.scale
    }

    fn rotation_and_scale(&self) -> Option<(Quat, Vec3)> {
        Some((Quat::IDENTITY, Vec3::splat(self.scale)))
    }
}

impl Default for ScaleTranslate3d {
    fn default() -> Self {
        Self::IDENTITY
    }
}

impl ScaleTranslate3d {
    /// The identity transformation (scale 1.0, translation zero).
    pub const IDENTITY: Self = Self {
        translation: Vec3::ZERO,
        scale: 1.0,
    };

    /// Creates a transformation with the given uniform scale and zero translation.
    pub const fn from_scale(scale: f32) -> Self {
        Self {
            translation: Vec3::ZERO,
            scale,
        }
    }

    /// Creates a transformation with the given translation and scale 1.0.
    pub const fn from_translation(translation: Vec3) -> Self {
        Self {
            translation,
            scale: 1.0,
        }
    }

    /// Returns a new transformation with the same translation but a new scale.
    pub const fn with_scale(mut self, scale: f32) -> Self {
        self.scale = scale;
        self
    }

    /// Returns a new transformation with the same scale but a new translation.
    pub const fn with_translation(mut self, translation: Vec3) -> Self {
        self.translation = translation;
        self
    }

    /// Creates a new transformation with the given translation and scale.
    pub const fn new(translation: Vec3, scale: f32) -> Self {
        Self { translation, scale }
    }

    /// The transformation that undoes this one. It needs a nonzero scale.
    pub fn inverse(&self) -> Self {
        Self {
            translation: -self.translation / self.scale,
            scale: 1.0 / self.scale,
        }
    }

    /// This transformation after `other`: `a.compose(&b).apply(p)` is `a.apply(b.apply(p))`,
    /// as `a * b` is.
    pub fn compose(&self, other: &Self) -> Self {
        Self {
            translation: self.scale * other.translation + self.translation,
            scale: self.scale * other.scale,
        }
    }
}

impl Mul<ScaleTranslate3d> for ScaleTranslate3d {
    type Output = ScaleTranslate3d;

    /// Compose two transformations.
    /// `a * b` applies `b` first, then `a`.
    fn mul(self, rhs: ScaleTranslate3d) -> Self::Output {
        self.compose(&rhs)
    }
}

impl Mul<Vec3> for ScaleTranslate3d {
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
    fn apply_to_origin() {
        let transform = ScaleTranslate3d::from_translation(Vec3::new(1.0, 2.0, 3.0));
        assert_eq!(transform.apply_to_origin(), Vec3::new(1.0, 2.0, 3.0));
    }

    #[test]
    fn apply() {
        let transform = ScaleTranslate3d::from_translation(Vec3::new(1.0, 2.0, 3.0));
        assert_eq!(transform.apply(Vec3::ONE), Vec3::new(2.0, 3.0, 4.0));
    }

    #[test]
    fn inverse() {
        let transform = ScaleTranslate3d::new(Vec3::new(1.0, 2.0, 3.0), 2.0);
        assert_eq!(
            transform.inverse(),
            ScaleTranslate3d::new(Vec3::new(-0.5, -1.0, -1.5), 0.5)
        );
    }

    #[test]
    fn compose() {
        let a = ScaleTranslate3d::new(Vec3::new(1.0, 2.0, 3.0), 2.0);
        let b = ScaleTranslate3d::new(Vec3::new(3.0, 4.0, 5.0), 3.0);
        let composed = a.compose(&b);
        assert_eq!(composed.scale, 6.0);
        assert_eq!(composed.translation, Vec3::new(7.0, 10.0, 13.0));
    }
}
