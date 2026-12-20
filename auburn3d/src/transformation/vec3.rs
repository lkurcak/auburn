use crate::sealed::Flag;
use crate::{Quat, Vec3};

use super::Transformation3d;

/// A translation alone. Its inverse is `-v`, and two compose as `a + b`.
impl Transformation3d for Vec3 {
    const TURNS: Flag = Flag(false);
    const STRETCHES: Flag = Flag(false);

    fn apply_to_origin(&self) -> Vec3 {
        *self
    }

    fn apply(&self, point: Vec3) -> Vec3 {
        point + *self
    }

    fn support_direction(&self, dir: Vec3) -> Vec3 {
        dir
    }

    fn rotation_and_scale(&self) -> Option<(Quat, Vec3)> {
        Some((Quat::IDENTITY, Vec3::ONE))
    }
}
