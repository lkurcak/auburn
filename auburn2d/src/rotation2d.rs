use crate::Vec2;
use std::ops::Mul;

#[derive(Debug, Clone, Copy, PartialEq)]
/// A turn in the plane, about the origin: what a [`Transform2d`](crate::prelude::Transform2d)
/// turns a shape by.
///
/// It keeps the cosine and the sine of its angle, so it turns a vector by `*` with no
/// trigonometry, and two turns make one, also by `*`. It is made from an angle by
/// [`from_angle`](Self::from_angle), or from where it turns +x to by
/// [`from_cos_sin`](Self::from_cos_sin).
///
/// # Examples
///
/// ```
/// use auburn2d::prelude::*;
/// use std::f32::consts::FRAC_PI_2;
///
/// // A quarter turn takes +x to +y, and two take it to -x.
/// let quarter = Rotation2d::from_angle(FRAC_PI_2);
/// assert!((quarter * Vec2::X - Vec2::Y).length() < 1e-6);
/// assert!((quarter * quarter * Vec2::X - Vec2::NEG_X).length() < 1e-6);
/// ```
pub struct Rotation2d {
    a: Vec2,
}

impl Default for Rotation2d {
    fn default() -> Self {
        Self {
            a: Vec2::new(1.0, 0.0),
        }
    }
}

impl Rotation2d {
    /// No turn at all.
    pub const IDENTITY: Self = Self {
        a: Vec2::new(1.0, 0.0),
    };

    /// The rotation by `angle`, in radians, from +x toward +y. The counterpart of
    /// [`angle`](Self::angle).
    ///
    /// # Examples
    ///
    /// ```
    /// use auburn2d::Rotation2d;
    /// use std::f32::consts::PI;
    ///
    /// let rotation = Rotation2d::from_angle(PI / 2.0);
    /// assert!((rotation.angle() - PI / 2.0).abs() < 1e-6);
    /// ```
    pub fn from_angle(angle: f32) -> Self {
        let (sin, cos) = angle.sin_cos();
        Self {
            a: Vec2::new(cos, sin),
        }
    }

    /// The rotation by the angle whose cosine is `cos` and whose sine is `sin`, with no
    /// trigonometry: the one that turns +x onto the unit vector `(cos, sin)`. The counterpart of
    /// [`to_cos_sin`](Self::to_cos_sin).
    ///
    /// `(cos, sin)` is of unit length, as glam's `is_normalized` has it: a debug build checks.
    ///
    /// # Examples
    ///
    /// ```
    /// use auburn2d::prelude::*;
    ///
    /// // The rotation that turns +x to (0.6, 0.8).
    /// let dir = Vec2::new(3.0, 4.0).normalize();
    /// let rotation = Rotation2d::from_cos_sin(dir.x, dir.y);
    /// assert!((rotation * Vec2::X - dir).length() < 1e-6);
    /// assert_eq!(rotation.to_cos_sin(), (dir.x, dir.y));
    /// ```
    pub const fn from_cos_sin(cos: f32, sin: f32) -> Self {
        debug_assert!(
            (cos * cos + sin * sin - 1.0).abs() <= 2e-4,
            "a rotation's cosine and sine are of unit length"
        );
        Self {
            a: Vec2::new(cos, sin),
        }
    }

    /// The angle of the rotation, in radians from +x toward +y, from -π to π. The counterpart of
    /// [`from_angle`](Self::from_angle).
    pub fn angle(&self) -> f32 {
        self.a.y.atan2(self.a.x)
    }

    /// The turn that undoes this one: by the same angle, the other way.
    ///
    /// # Examples
    ///
    /// ```
    /// use auburn2d::prelude::*;
    /// use std::f32::consts::FRAC_PI_2;
    ///
    /// // A quarter turn takes +x to +y, and its inverse takes +y back to +x.
    /// let quarter = Rotation2d::from_angle(FRAC_PI_2);
    /// assert!((quarter.inverse() * Vec2::Y - Vec2::X).length() < 1e-6);
    /// ```
    pub fn inverse(&self) -> Self {
        Self {
            a: Vec2::new(self.a.x, -self.a.y),
        }
    }

    /// The cosine and sine of the angle: where it turns +x to. The counterpart of
    /// [`from_cos_sin`](Self::from_cos_sin).
    pub const fn to_cos_sin(&self) -> (f32, f32) {
        (self.a.x, self.a.y)
    }
}

impl Mul<Rotation2d> for Rotation2d {
    type Output = Rotation2d;

    /// This turn after `rhs`: `a * b` turns by `b` first, then by `a`, as by the sum of their
    /// angles.
    fn mul(self, rhs: Rotation2d) -> Self::Output {
        Self::Output {
            a: Vec2::new(
                self.a.x * rhs.a.x - self.a.y * rhs.a.y,
                self.a.x * rhs.a.y + self.a.y * rhs.a.x,
            ),
        }
    }
}

impl Mul<Vec2> for Rotation2d {
    type Output = Vec2;

    /// The vector `rhs`, turned by this rotation.
    fn mul(self, rhs: Vec2) -> Self::Output {
        Self::Output {
            x: self.a.x * rhs.x - self.a.y * rhs.y,
            y: self.a.x * rhs.y + self.a.y * rhs.x,
        }
    }
}

#[cfg(test)]
mod tests {
    use approx::assert_relative_eq;

    use super::*;

    #[test_log::test]
    fn test_rotation2d_x_0deg() {
        let rotation = Rotation2d::from_angle(0.0);
        let point = Vec2::X;
        let rotated = rotation * point;
        assert_relative_eq!(rotated, Vec2::X);
    }

    #[test_log::test]
    fn test_rotation2d_x_90deg() {
        let rotation = Rotation2d::from_angle(core::f32::consts::FRAC_PI_2);
        let point = Vec2::X;
        let rotated = rotation * point;
        assert_relative_eq!(rotated, Vec2::Y);
    }

    #[test_log::test]
    fn test_rotation2d_x_180deg() {
        let rotation = Rotation2d::from_angle(core::f32::consts::PI);
        let point = Vec2::X;
        let rotated = rotation * point;
        assert_relative_eq!(rotated, -Vec2::X);
    }

    #[test_log::test]
    fn test_rotation2d_x_270deg() {
        let rotation = Rotation2d::from_angle(core::f32::consts::PI + core::f32::consts::FRAC_PI_2);
        let point = Vec2::X;
        let rotated = rotation * point;
        assert_relative_eq!(rotated, -Vec2::Y);
    }

    #[test_log::test]
    fn test_rotation2d_x_0deg_inverse() {
        let rotation = Rotation2d::from_angle(0.0);
        let rotation = rotation.inverse();
        let point = Vec2::X;
        let rotated = rotation * point;
        assert_relative_eq!(rotated, Vec2::X);
    }

    #[test_log::test]
    fn test_rotation2d_x_90deg_inverse() {
        let rotation = Rotation2d::from_angle(core::f32::consts::FRAC_PI_2);
        let rotation = rotation.inverse();
        let point = Vec2::X;
        let rotated = rotation * point;
        assert_relative_eq!(rotated, -Vec2::Y);
    }

    #[test_log::test]
    fn test_rotation2d_x_180deg_inverse() {
        let rotation = Rotation2d::from_angle(core::f32::consts::PI);
        let rotation = rotation.inverse();
        let point = Vec2::X;
        let rotated = rotation * point;
        assert_relative_eq!(rotated, -Vec2::X);
    }

    #[test_log::test]
    fn test_rotation2d_x_270deg_inverse() {
        let rotation = Rotation2d::from_angle(core::f32::consts::PI + core::f32::consts::FRAC_PI_2);
        let rotation = rotation.inverse();
        let point = Vec2::X;
        let rotated = rotation * point;
        assert_relative_eq!(rotated, Vec2::Y);
    }

    #[test_log::test]
    fn test_rotation2d_x1_y1_90deg() {
        let rotation = Rotation2d::from_angle(core::f32::consts::FRAC_PI_2);
        let point = Vec2::new(1.0, 1.0);
        let rotated = rotation * point;
        assert_relative_eq!(rotated, Vec2::new(-1.0, 1.0));
    }

    #[test_log::test]
    fn from_cos_sin_is_from_angle() {
        for angle in 0..360 {
            let angle = angle as f32 * core::f32::consts::PI / 180.0;
            let (sin, cos) = angle.sin_cos();
            assert_eq!(
                Rotation2d::from_cos_sin(cos, sin),
                Rotation2d::from_angle(angle)
            );
        }
    }

    #[test_log::test]
    #[cfg(debug_assertions)]
    #[should_panic = "unit length"]
    fn from_cos_sin_of_a_longer_vector() {
        Rotation2d::from_cos_sin(3.0, 4.0);
    }

    #[test_log::test]
    fn test_mul_consistency() {
        let r1 = Rotation2d::from_angle(core::f32::consts::FRAC_PI_2);
        let r2 = Rotation2d::from_angle(core::f32::consts::FRAC_PI_4);
        let v = Vec2::new(1.0, 1.0);

        // * for compose is consistent with apply
        assert_relative_eq!(r1 * r2 * v, r1 * (r2 * v));
    }
}
