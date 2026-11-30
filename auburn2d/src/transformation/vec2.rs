use super::Transformation2d;
use crate::Vec2;
use crate::rotor2d::Rotor2d;

/// A translation alone. Its inverse is `-v`, and two compose as `a + b`.
impl Transformation2d for Vec2 {
    fn apply_to_origin(&self) -> Vec2 {
        *self
    }

    fn apply(&self, point: Vec2) -> Vec2 {
        self + point
    }

    fn support_direction(&self, dir: Vec2) -> Vec2 {
        dir
    }

    fn rotation_and_scale(&self) -> Option<(Rotor2d, Vec2)> {
        Some((Rotor2d::IDENTITY, Vec2::ONE))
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
