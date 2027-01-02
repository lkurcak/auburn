/// Gilbert-Johnson-Keerthi (GJK) algorithm for collision detection.
/// This is a general-purpose collision detection algorithm that works with any convex shape
/// that has a support function.
use crate::Vec2;

/// The most support points GJK takes, in [`gjk`] and where the ray cast settles on the nearest
/// point of a set, before it gives up.
pub(super) const GJK_MAX_ITERATIONS: usize = 30;

/// A simplex is a set of up to 3 points that we use to determine if the origin is contained
/// in the Minkowski difference of two shapes.
#[derive(Debug, Clone)]
pub struct Simplex {
    points: [Vec2; 3],
    count: usize,
}

impl Simplex {
    fn new() -> Self {
        Self {
            points: [Vec2::ZERO; 3],
            count: 0,
        }
    }

    fn push(&mut self, point: Vec2) {
        self.points[self.count] = point;
        self.count += 1;
    }

    pub fn get(&self, index: usize) -> Vec2 {
        self.points[index]
    }

    pub fn count(&self) -> usize {
        self.count
    }

    fn set(&mut self, points: &[Vec2]) {
        self.count = points.len();
        for (i, &point) in points.iter().enumerate() {
            self.points[i] = point;
        }
    }
}

/// Check if the simplex contains the origin and update the search direction.
/// Returns true if the origin is contained in the simplex (collision detected).
///
/// It is forced inline, with both its cases, as in 3D: a call hands the simplex and the direction
/// back through memory, and took a game's own shapes up to 1.15 times as long in `collides`.
#[cfg_attr(not(debug_assertions), inline(always))]
fn handle_simplex(simplex: &mut Simplex, direction: &mut Vec2) -> bool {
    if simplex.count() == 2 {
        handle_line_simplex(simplex, direction)
    } else {
        handle_triangle_simplex(simplex, direction)
    }
}

/// Handle the case where the simplex is a line segment.
#[cfg_attr(not(debug_assertions), inline(always))]
fn handle_line_simplex(simplex: &mut Simplex, direction: &mut Vec2) -> bool {
    let a = simplex.get(1);
    let b = simplex.get(0);

    let ab = b - a;
    let ao = -a;

    // Check if the origin is in the direction of b
    if ab.dot(ao) > 0.0 {
        // Search perpendicular to ab, towards the origin. If the origin is on the line, either
        // side will do.
        *direction = perp_towards(ab, ao);
    } else {
        // The origin is closest to a
        simplex.set(&[a]);
        *direction = ao;
    }

    false
}

/// Handle the case where the simplex is a triangle.
#[cfg_attr(not(debug_assertions), inline(always))]
fn handle_triangle_simplex(simplex: &mut Simplex, direction: &mut Vec2) -> bool {
    let a = simplex.get(2);
    let b = simplex.get(1);
    let c = simplex.get(0);

    let ab = b - a;
    let ac = c - a;
    let ao = -a;

    let ab_perp = -perp_towards(ab, ac);
    let ac_perp = -perp_towards(ac, ab);

    if ab_perp.dot(ao) > 0.0 {
        // Origin is closest to edge ab
        simplex.set(&[b, a]);
        *direction = ab_perp;
    } else if ac_perp.dot(ao) > 0.0 {
        // Origin is closest to edge ac
        simplex.set(&[c, a]);
        *direction = ac_perp;
    } else {
        // Origin is inside the triangle
        return true;
    }

    false
}

/// The perpendicular of `edge` on the side of `towards`, or either one if `towards` is
/// parallel to `edge`.
///
/// It is as long as `edge`, so it neither underflows for tiny shapes nor overflows for huge
/// ones, and the only threshold is the exact sign of a dot product.
fn perp_towards(edge: Vec2, towards: Vec2) -> Vec2 {
    let perp = edge.perp();
    if perp.dot(towards) < 0.0 { -perp } else { perp }
}

/// Whether two shapes, given by their support functions, overlap, by GJK: the simplex that holds
/// the origin if they do, for EPA. `None` if they don't, or if it hasn't found that simplex
/// after [`GJK_MAX_ITERATIONS`] support points.
pub fn gjk<F1, F2>(support_a: F1, support_b: F2) -> Option<Simplex>
where
    F1: Fn(Vec2) -> Vec2,
    F2: Fn(Vec2) -> Vec2,
{
    // Minkowski difference support function
    let support = |dir: Vec2| -> Vec2 { support_a(dir) - support_b(-dir) };

    let mut simplex = Simplex::new();
    let mut direction = Vec2::new(1.0, 0.0);

    // Get the first point
    let first_point = support(direction);
    simplex.push(first_point);
    if first_point == Vec2::ZERO {
        // The origin is on the Minkowski difference: the shapes touch.
        return Some(simplex);
    }
    direction = -first_point;

    for _ in 0..GJK_MAX_ITERATIONS {
        let a = support(direction);

        // If we didn't pass the origin, there's no collision
        if a.dot(direction) < 0.0 {
            return None;
        }

        simplex.push(a);

        if handle_simplex(&mut simplex, &mut direction) {
            return Some(simplex);
        }
    }

    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_gjk_circles_colliding() {
        // Two circles at distance 2, each with radius 1.5 -> should collide
        let center_a = Vec2::new(0.0, 0.0);
        let radius_a = 1.5;
        let center_b = Vec2::new(2.0, 0.0);
        let radius_b = 1.5;

        let support_a = |dir: Vec2| center_a + dir.normalize_or_zero() * radius_a;
        let support_b = |dir: Vec2| center_b + dir.normalize_or_zero() * radius_b;

        let result = gjk(support_a, support_b);
        assert!(result.is_some());
    }

    #[test]
    fn test_gjk_circles_not_colliding() {
        // Two circles at distance 4, each with radius 1.5 -> should not collide
        let center_a = Vec2::new(0.0, 0.0);
        let radius_a = 1.5;
        let center_b = Vec2::new(4.0, 0.0);
        let radius_b = 1.5;

        let support_a = |dir: Vec2| center_a + dir.normalize_or_zero() * radius_a;
        let support_b = |dir: Vec2| center_b + dir.normalize_or_zero() * radius_b;

        let result = gjk(support_a, support_b);
        assert!(result.is_none());
    }
}
