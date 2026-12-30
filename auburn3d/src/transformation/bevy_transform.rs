use super::*;
use bevy::prelude::Transform;

impl Transformation3d for Transform {
    fn apply_to_origin(&self) -> Vec3 {
        self.translation
    }

    /// As its `transform_point`, but rounded the same way on every processor.
    fn apply(&self, point: Vec3) -> Vec3 {
        turned(self.rotation, self.scale * point) + self.translation
    }

    /// Uses the real per-axis scale, like [`apply`](Transformation3d::apply).
    fn support_direction(&self, dir: Vec3) -> Vec3 {
        self.scale * turned(self.rotation.inverse(), dir)
    }

    fn rotation_and_scale(&self) -> Option<(crate::Quat, Vec3)> {
        Some((self.rotation, self.scale))
    }
}

impl From<Transform3d> for Transform {
    fn from(transform: Transform3d) -> Self {
        Transform {
            translation: transform.translation,
            rotation: transform.rotation,
            scale: crate::Vec3::splat(transform.scale),
        }
    }
}

/// [`Transform3d`] has one scale, so this is exact only when the scale is the same on every
/// axis. Otherwise it keeps the largest magnitude, which still covers a [`Ball`] or a
/// [`Box3d`] but drops a mirror.
///
/// [`Ball`]: crate::shape::Ball
/// [`Box3d`]: crate::shape::Box3d
impl From<Transform> for Transform3d {
    fn from(transform: Transform) -> Self {
        let s = transform.scale;
        Self {
            translation: transform.translation,
            rotation: transform.rotation,
            scale: if s.x == s.y && s.y == s.z {
                s.x
            } else {
                s.abs().max_element()
            },
        }
    }
}
