use super::*;
use bevy::prelude::{Quat, Transform, Vec3};

/// How much `quat` turns about z, which it does by `(w + z k)` normalized, once what turns off
/// the z axis is taken out. `quat` need not be of unit length. A half turn about an axis in the
/// plane, which mirrors it, turns about z by none.
fn turn_about_z(quat: Quat) -> Rotation2d {
    let (w, z) = (quat.w, quat.z);
    let length_squared = w * w + z * z;
    if length_squared == 0.0 {
        return Rotation2d::IDENTITY;
    }
    let cos = (w * w - z * z) / length_squared;
    let sin = 2.0 * w * z / length_squared;
    Rotation2d::from_cos_sin(cos, sin)
}

/// The quaternion of `rotation`, about z, by its half angle, with no trigonometry.
fn quaternion(rotation: Rotation2d) -> Quat {
    let (cos, sin) = rotation.to_cos_sin();
    let w = ((1.0 + cos) / 2.0).max(0.0).sqrt();
    if w > 0.1 {
        Quat::from_xyzw(0.0, 0.0, sin / (2.0 * w), w)
    } else {
        // Near a half turn, w is small, so z comes from the cosine instead.
        let z = ((1.0 - cos) / 2.0).max(0.0).sqrt();
        Quat::from_xyzw(0.0, 0.0, z, sin / (2.0 * z))
    }
}

/// Places a shape where the [`Transform2d`] does, in the plane `z = 0`: the rotation is about
/// z, and the scale is the same along x and y, and 1 along z, so that a half turn by a negative
/// scale stays a turn.
impl From<Transform2d> for Transform {
    fn from(transform: Transform2d) -> Self {
        let scale = transform.scale;
        Transform {
            translation: transform.translation.extend(0.0),
            rotation: quaternion(transform.rotation),
            scale: Vec3::new(scale, scale, 1.0),
        }
    }
}

/// Keeps the translation and the rotation about z.
///
/// [`Transform2d`] has one scale, so this is exact only when `scale.x == scale.y`. Otherwise
/// it keeps the larger of `|scale.x|` and `|scale.y|`, which still covers a [`Ball`] or a
/// [`Box2d`] but drops a mirror. The z translation, the z scale and any rotation off the z
/// axis are dropped.
///
/// [`Ball`]: crate::shape::Ball
/// [`Box2d`]: crate::shape::Box2d
impl From<Transform> for Transform2d {
    fn from(transform: Transform) -> Self {
        let (x, y) = (transform.scale.x, transform.scale.y);
        Self {
            translation: transform.translation.truncate(),
            rotation: turn_about_z(transform.rotation),
            scale: if x == y { x } else { x.abs().max(y.abs()) },
        }
    }
}

/// A bevy [`Transform`] places a 2D shape in the plane `z = 0` and is seen down the z axis,
/// as a 2D camera shows it: its x and y scale stretch and mirror the shape, and its z
/// translation and z scale don't move it.
impl Transformation2d for Transform {
    fn apply_to_origin(&self) -> Vec2 {
        self.translation.truncate()
    }

    fn apply(&self, point: Vec2) -> Vec2 {
        self.transform_point(point.extend(0.0)).truncate()
    }

    /// Uses the real per-axis scale, like [`apply`](Transformation2d::apply).
    fn support_direction(&self, dir: Vec2) -> Vec2 {
        (self.scale * (self.rotation.inverse() * dir.extend(0.0))).truncate()
    }

    /// `None` unless it rotates only about the z axis, so that it keeps the plane `z = 0`.
    fn rotation_and_scale(&self) -> Option<(Rotation2d, Vec2)> {
        let about_z = self.rotation.x == 0.0 && self.rotation.y == 0.0;
        about_z.then(|| (turn_about_z(self.rotation), self.scale.truncate()))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Every whole degree, and within a few ulps of a half turn, where the half angle's cosine
    /// is near 0.
    fn angles() -> impl Iterator<Item = f32> {
        let half_turn = std::f32::consts::PI;
        let near_half_turn = (1..4).flat_map(move |ulps| {
            let off = ulps as f32 * f32::EPSILON;
            [half_turn - off, half_turn + off]
        });
        (0..360)
            .map(|degrees| (degrees as f32).to_radians())
            .chain(near_half_turn)
    }

    fn assert_turns(rotation: Rotation2d, angle: f32) {
        let (cos, sin) = rotation.to_cos_sin();
        let off = (Vec2::new(cos, sin) - Vec2::from_angle(angle)).length();
        assert!(off < 1e-6, "at {angle}: off by {off}");
    }

    #[test]
    fn turn_about_z_of_a_turn_about_z() {
        for angle in angles() {
            assert_turns(turn_about_z(Quat::from_rotation_z(angle)), angle);
        }
        // Of any length.
        assert_turns(turn_about_z(Quat::from_rotation_z(1.0) * 3.0), 1.0);
    }

    #[test]
    fn turn_about_z_drops_what_turns_off_the_z_axis() {
        let tilt = Quat::from_rotation_x(0.3);
        for angle in angles() {
            let turn = Quat::from_rotation_z(angle);
            assert_turns(turn_about_z(turn * tilt), angle);
            assert_turns(turn_about_z(tilt * turn), angle);
        }
        // By what rounding leaves of its cosine, and by none.
        let half_turn = Quat::from_rotation_x(std::f32::consts::PI);
        for mirror in [half_turn, Quat::from_xyzw(1.0, 0.0, 0.0, 0.0)] {
            assert_eq!(turn_about_z(mirror), Rotation2d::IDENTITY);
        }
    }

    #[test]
    fn quaternion_turns_back_to_the_rotation() {
        for angle in angles() {
            let rotation = Rotation2d::from_angle(angle);
            let quat = quaternion(rotation);
            assert!(quat.is_normalized(), "at {angle}: {quat:?}");
            let (cos, sin) = turn_about_z(quat).to_cos_sin();
            let (want_cos, want_sin) = rotation.to_cos_sin();
            let off = Vec2::new(cos - want_cos, sin - want_sin).length();
            assert!(off < 1e-6, "at {angle}: off by {off}");
        }
    }
}
