//! Two boxes turned different ways, which go through a separating axis test of their own, with
//! the answers worked out by hand: the cases that the randomized suites' turns hardly ever
//! draw, where a corner meets a side square on, sides lie flat on each other, and the way out
//! is along either box's axes.
//!
//! Each case is worked out in the lower box's frame, turned by [`TURN`] in the world, so that
//! neither box is turned as the world is.

use auburn2d::Vec2;
use auburn2d::prelude::*;
use std::f32::consts::{FRAC_1_SQRT_2, FRAC_PI_2, FRAC_PI_4};

/// How the lower box is turned in the world.
const TURN: f32 = 0.3;

#[track_caller]
fn assert_near(got: Vec2, want: Vec2) {
    assert!((got - want).length() < 1e-4, "got {got}, want {want}");
}

#[track_caller]
fn assert_time(got: f32, want: f32) {
    assert!((got - want).abs() < 1e-4, "got {got}, want {want}");
}

/// A point or a vector of the lower box's frame, in the world.
fn world(v: Vec2) -> Vec2 {
    Vec2::from_angle(TURN).rotate(v)
}

/// A box of half size `half`, turned by `angle` in the lower box's frame, at `at` in it.
fn turned(half: Vec2, at: Vec2, angle: f32) -> (Box2d, Transform2d) {
    let at = Transform2d::from_translation(world(at)).with_angle(TURN + angle);
    (Box2d::new(half), at)
}

/// The lower box: a square of half size 1 at the origin of its frame.
fn lower() -> (Box2d, Transform2d) {
    turned(Vec2::ONE, Vec2::ZERO, 0.0)
}

/// A square of half size 1/2 turned an eighth, a diamond, falls onto the lower box's top side,
/// a corner first.
mod corner_onto_a_side {
    use super::*;

    const FALL: Vec2 = Vec2::new(0.0, -2.0);

    /// The diamond's lowest corner is `FRAC_1_SQRT_2` below its center.
    fn diamond(height: f32) -> (Box2d, Transform2d) {
        turned(Vec2::splat(0.5), Vec2::new(0.2, height), FRAC_PI_4)
    }

    #[test]
    fn lands_on_its_corner() {
        let ((a, at_a), (b, at_b)) = (diamond(3.0), lower());
        let (a, b) = (a.at(&at_a), b.at(&at_b));
        let hit = a.cast(&b, world(FALL)).expect("a hit");
        let time = (3.0 - 1.0 - FRAC_1_SQRT_2) / 2.0;
        assert_time(hit.time, time);
        assert_near(hit.normal, world(Vec2::Y));
        assert_near(hit.point, world(Vec2::new(0.2, 1.0)));
        assert_eq!(a.toi(&b, world(FALL)), Some(hit.time));
        let (entry, exit) = a.toi_and_exit(&b, world(FALL)).expect("a span");
        assert_eq!(entry, hit.time);
        // Out through the bottom side, its highest corner last.
        assert_time(exit, (3.0 + 1.0 + FRAC_1_SQRT_2) / 2.0);
    }

    #[test]
    fn parts_straight_up() {
        // A tenth deep, a tenth up parts them: across the diamond's sides, they overlap further.
        let ((a, at_a), (b, at_b)) = (diamond(1.0 + FRAC_1_SQRT_2 - 0.1), lower());
        let (a, b) = (a.at(&at_a), b.at(&at_b));
        assert!(a.collides(&b) && b.collides(&a));
        assert_near(
            a.penetrates(&b).expect("a way out"),
            world(Vec2::new(0.0, 0.1)),
        );
        assert_near(
            b.penetrates(&a).expect("a way out"),
            world(Vec2::new(0.0, -0.1)),
        );
        // Overlapping, the cast parts them the same way, now.
        let hit = a.cast(&b, world(Vec2::X)).expect("a hit");
        assert_eq!(hit.time, 0.0);
        assert_near(hit.normal, world(Vec2::Y));
        assert_near(hit.point, world(Vec2::new(0.2, 1.0)));
    }

    #[test]
    fn overlaps_and_then_misses() {
        // √½ is not a float, so a thousandth in, and then a thousandth out.
        let ((a, at_a), (b, at_b)) = (diamond(1.0 + FRAC_1_SQRT_2 - 1e-3), lower());
        assert!(a.at(&at_a).collides(&b.at(&at_b)));
        let ((a, at_a), (b, at_b)) = (diamond(1.0 + FRAC_1_SQRT_2 + 1e-3), lower());
        let (a, b) = (a.at(&at_a), b.at(&at_b));
        assert!(!a.collides(&b));
        assert_eq!(a.penetrates(&b), None);
        // Falling past the lower box's side, beyond its reach of 1 and the diamond's of √½.
        let ((a, mut at_a), (b, at_b)) = (diamond(3.0), lower());
        at_a.translation = world(Vec2::new(1.0 + FRAC_1_SQRT_2 + 1e-3, 3.0));
        let (a, b) = (a.at(&at_a), b.at(&at_b));
        assert_eq!(a.toi(&b, world(FALL)), None);
        assert_eq!(a.cast(&b, world(FALL)), None);
        assert_eq!(a.toi_and_exit(&b, world(FALL)), None);
    }
}

/// A box of half size 1 by 1/2, turned a quarter, so that it stands upright, falls flat onto
/// the lower box: their sides are parallel, though the boxes are turned different ways.
mod flat_sides {
    use super::*;

    const FALL: Vec2 = Vec2::new(0.0, -2.0);

    /// Upright, the box reaches 1/2 along x and 1 along y.
    fn upright(height: f32) -> (Box2d, Transform2d) {
        turned(Vec2::new(1.0, 0.5), Vec2::new(0.7, height), FRAC_PI_2)
    }

    #[test]
    fn meet_where_they_overlap() {
        let ((a, at_a), (b, at_b)) = (upright(3.0), lower());
        let (a, b) = (a.at(&at_a), b.at(&at_b));
        let hit = a.cast(&b, world(FALL)).expect("a hit");
        assert_time(hit.time, 0.5);
        assert_near(hit.normal, world(Vec2::Y));
        // The bottom side, from x = 0.2 to 1.2, over the top one, to x = 1.
        assert_near(hit.point, world(Vec2::new(0.6, 1.0)));
        let (entry, exit) = a.toi_and_exit(&b, world(FALL)).expect("a span");
        assert_eq!(entry, hit.time);
        assert_time(exit, 2.5);
    }

    #[test]
    fn part_straight_up() {
        let ((a, at_a), (b, at_b)) = (upright(1.9), lower());
        let p = a.at(&at_a).penetrates(&b.at(&at_b)).expect("a way out");
        assert_near(p, world(Vec2::new(0.0, 0.1)));
    }

    #[test]
    fn touch_side_by_side() {
        // Beside the lower box, its side on the lower box's right side: touching counts.
        let at = Vec2::new(1.5, 0.3);
        let (a, at_a) = turned(Vec2::new(1.0, 0.5), at, FRAC_PI_2);
        let (b, at_b) = lower();
        let (a, b) = (a.at(&at_a), b.at(&at_b));
        assert!(a.collides(&b));
        assert_near(a.penetrates(&b).expect("touching"), Vec2::ZERO);
        let apart = at_a.with_translation(world(at + Vec2::new(1e-3, 0.0)));
        assert!(!a.shape.at(&apart).collides(&b));
    }
}

/// A large square turned an eighth, a diamond, meets the lower box's top right corner with one
/// of its own sides: the way out is along the diamond's axis, not the lower box's.
mod corner_into_a_side {
    use super::*;

    /// Along the diamond's axis that points down and left, out of its lower left side.
    const OUT: Vec2 = Vec2::new(-FRAC_1_SQRT_2, -FRAC_1_SQRT_2);

    /// The diamond, of half size 2, with the lower box's corner `depth` deep through its side.
    fn diamond(depth: f32) -> (Box2d, Transform2d) {
        let at = Vec2::ONE - OUT * (2.0 - depth);
        turned(Vec2::splat(2.0), at, FRAC_PI_4)
    }

    #[test]
    fn parts_along_the_diamonds_axis() {
        // Across the lower box's sides, the diamond reaches 2√2 and overlaps it far further.
        let ((a, at_a), (b, at_b)) = (diamond(0.1), lower());
        let (a, b) = (a.at(&at_a), b.at(&at_b));
        assert_near(a.penetrates(&b).expect("a way out"), world(-OUT * 0.1));
        assert_near(b.penetrates(&a).expect("a way out"), world(OUT * 0.1));
    }

    #[test]
    fn meets_the_corner() {
        // Moving down and left, the diamond's side meets the lower box's corner.
        let ((a, at_a), (b, at_b)) = (diamond(-1.0), lower());
        let (a, b) = (a.at(&at_a), b.at(&at_b));
        let vel = world(OUT * 2.0);
        let hit = a.cast(&b, vel).expect("a hit");
        assert_time(hit.time, 0.5);
        assert_near(hit.normal, world(-OUT));
        assert_near(hit.point, world(Vec2::ONE));
        assert_eq!(a.toi(&b, vel), Some(hit.time));
        // The other way round, the lower box's corner meets the diamond's side, which stands
        // still, once the corner has moved one along the diamond's axis.
        let hit = b.cast(&a, -vel).expect("a hit");
        assert_time(hit.time, 0.5);
        assert_near(hit.normal, world(OUT));
        assert_near(hit.point, world(Vec2::ONE - OUT));
    }
}
