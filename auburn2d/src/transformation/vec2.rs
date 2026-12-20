use super::Transformation2d;
use crate::Rotation2d;
use crate::Vec2;
use crate::sealed::Flag;

/// A translation alone. Its inverse is `-v`, and two compose as `a + b`.
impl Transformation2d for Vec2 {
    const TURNS: Flag = Flag(false);
    const STRETCHES: Flag = Flag(false);

    fn apply_to_origin(&self) -> Vec2 {
        *self
    }

    fn apply(&self, point: Vec2) -> Vec2 {
        self + point
    }

    fn support_direction(&self, dir: Vec2) -> Vec2 {
        dir
    }

    fn rotation_and_scale(&self) -> Option<(Rotation2d, Vec2)> {
        Some((Rotation2d::IDENTITY, Vec2::ONE))
    }
}

#[cfg(test)]
mod tests {
    use super::Transformation2d;
    use crate::Vec2;

    #[test]
    fn apply_to_origin() {
        let translation = Vec2::new(1.0, 2.0);
        assert_eq!(translation.apply_to_origin(), Vec2::new(1.0, 2.0));
    }

    #[test]
    fn apply() {
        let translation = Vec2::new(1.0, 2.0);
        assert_eq!(translation.apply(Vec2::ONE), Vec2::new(2.0, 3.0));
    }
}
