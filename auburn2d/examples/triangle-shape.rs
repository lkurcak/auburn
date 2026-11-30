//! A shape of the game's own: a triangle.
//!
//! A shape implements one trait, `Shape`, and one method of it, `support`: the point of the
//! shape furthest along a direction. Every query works with it through that alone, against any
//! other shape. A triangle is also a `Poly2d`, which has exact formulas against the built-in
//! shapes as well: a shape of the game's own is for what the built-in ones aren't.
//!
//! `cargo run -p auburn2d --example triangle-shape`
use auburn2d::prelude::*;

/// A triangle, by its corners in its own frame.
#[derive(Debug, Clone, Copy)]
pub struct Triangle {
    pub corners: [Vec2; 3],
}

impl Triangle {
    /// An equilateral triangle whose corners are `radius` from its center, one of them along +x.
    pub fn equilateral(radius: f32) -> Self {
        let corner = |i: f32| {
            let angle = i * std::f32::consts::TAU / 3.0;
            radius * Vec2::new(angle.cos(), angle.sin())
        };
        Self {
            corners: [corner(0.0), corner(1.0), corner(2.0)],
        }
    }
}

impl Shape for Triangle {
    /// The corner furthest along `dir`.
    fn support(&self, dir: Vec2) -> Vec2 {
        let [a, b, c] = self.corners;
        let further = |p: Vec2, q: Vec2| if q.dot(dir) > p.dot(dir) { q } else { p };
        further(further(a, b), c)
    }
}

/// Whether the triangle overlaps `other`, and the shortest way out if it does. A function over
/// any collider bounds its shape and its transformation.
fn overlap<S: Shape, T: Transformation2d>(
    triangle: &Collider<'_, Triangle, Vec2>,
    name: &str,
    other: &Collider<'_, S, T>,
) {
    match triangle.penetrates(other) {
        Some(out) => println!(
            "The triangle overlaps {name}. The shortest way out is {out:.2}, {:.2} long.",
            out.length()
        ),
        None => println!("The triangle doesn't overlap {name}."),
    }
}

fn main() {
    let triangle = Triangle::equilateral(1.0);
    let ball = Ball::new(0.5);
    let square = Box2d::square(0.8);
    let small = Triangle::equilateral(0.8);
    let square_at = Vec2::new(0.5, 0.5);

    let at = triangle.at(&Vec2::ZERO);
    overlap(&at, "a ball", &ball.at(&Vec2::new(1.2, 0.0)));
    overlap(&at, "a ball further off", &ball.at(&Vec2::new(2.0, 0.0)));
    overlap(&at, "a square", &square.at(&square_at));
    overlap(&at, "a smaller triangle", &small.at(&Vec2::new(0.3, 0.3)));

    // The casts too: moving right at 1, the triangle's corner on +x meets the square's left
    // side, at x = -0.3.
    let start = Vec2::new(-4.0, 0.5);
    let hit = triangle.at(&start).cast(&square.at(&square_at), Vec2::X);
    match hit {
        Some(hit) => println!(
            "Moving right from {start}, the triangle meets the square at t = {:.2}, at {:.2}, \
             where the square's normal is {:.2}.",
            hit.time, hit.point, hit.normal
        ),
        None => println!("Moving right from {start}, the triangle misses the square."),
    }
}
