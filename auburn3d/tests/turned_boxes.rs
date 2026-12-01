//! Two boxes turned different ways, which go through the separating axis test, with the answers
//! worked out by hand: the cases that the randomized suites' turns hardly ever draw, where edges
//! cross, faces lie flat on each other and edges run side by side.

use auburn3d::Quat;
use auburn3d::prelude::*;
use std::f32::consts::{FRAC_1_SQRT_2, FRAC_PI_4, SQRT_2};

#[track_caller]
fn assert_near(got: Vec3, want: Vec3) {
    assert!((got - want).length() < 1e-4, "got {got}, want {want}");
}

#[track_caller]
fn assert_time(got: f32, want: f32) {
    assert!((got - want).abs() < 1e-4, "got {got}, want {want}");
}

/// A cube of half size 1 turned by `angle` about `axis`, at `at`.
fn cube(at: Vec3, axis: Vec3, angle: f32) -> (Box3d, Transform3d) {
    let turned =
        Transform3d::from_translation(at).with_rotation(Quat::from_axis_angle(axis, angle));
    (Box3d::cube(1.0), turned)
}

/// `p` in the frame of a box placed by `at`.
fn local(p: Vec3, at: &Transform3d) -> Vec3 {
    at.rotation.inverse() * (p - at.translation)
}

/// One cube turned an eighth about z, its lowest edge along z, falls onto one turned an eighth
/// about x, its highest edge along x: they cross. The cubes are 2√2 apart when the edges touch,
/// and again when they part.
mod crossed_edges {
    use super::*;

    const FALL: Vec3 = Vec3::new(0.0, -2.0, 0.0);

    fn cubes(height: f32) -> ((Box3d, Transform3d), (Box3d, Transform3d)) {
        let falling = cube(Vec3::new(0.0, height, 0.0), Vec3::Z, FRAC_PI_4);
        let below = cube(Vec3::ZERO, Vec3::X, FRAC_PI_4);
        (falling, below)
    }

    #[test]
    fn meet_where_they_cross() {
        let ((a, at_a), (b, at_b)) = cubes(3.0);
        let (a, b) = (a.at(&at_a), b.at(&at_b));
        let hit = a.cast(&b, FALL).expect("a hit");
        assert_time(hit.time, (3.0 - 2.0 * SQRT_2) / 2.0);
        assert_near(hit.normal, Vec3::Y);
        assert_near(hit.point, Vec3::new(0.0, SQRT_2, 0.0));
        let (entry, exit) = a.toi_and_exit(&b, FALL).expect("a span");
        assert_eq!(Some(entry), a.toi(&b, FALL));
        assert_time(entry, hit.time);
        assert_time(exit, (3.0 + 2.0 * SQRT_2) / 2.0);
    }

    #[test]
    fn part_along_the_edges_cross_product() {
        // A tenth deep, a tenth along y parts them: across each face, they overlap further.
        let ((a, at_a), (b, at_b)) = cubes(2.0 * SQRT_2 - 0.1);
        let (a, b) = (a.at(&at_a), b.at(&at_b));
        assert!(a.collides(&b) && b.collides(&a));
        assert_near(
            a.penetrates(&b).expect("a way out"),
            Vec3::new(0.0, 0.1, 0.0),
        );
        assert_near(
            b.penetrates(&a).expect("a way out"),
            Vec3::new(0.0, -0.1, 0.0),
        );
        let hit = a.cast(&b, Vec3::X).expect("a hit");
        assert_eq!(hit.time, 0.0);
        assert_near(hit.normal, Vec3::Y);
        assert_near(hit.point, Vec3::new(0.0, SQRT_2, 0.0));
    }

    #[test]
    fn miss_beside_each_other() {
        // The lower cube reaches √2 along z, and the upper one 1: moved further along z, it
        // falls by.
        let ((a, mut at_a), (b, at_b)) = cubes(3.0);
        at_a.translation.z = 1.0 + SQRT_2 + 0.01;
        let (a, b) = (a.at(&at_a), b.at(&at_b));
        assert_eq!(a.toi(&b, FALL), None);
        assert_eq!(a.cast(&b, FALL), None);
        assert_eq!(a.toi_and_exit(&b, FALL), None);
    }
}

/// One cube turned about y falls flat onto another turned about y by a different angle: their
/// vertical edges are parallel, and their faces meet flat.
mod flat_faces {
    use super::*;

    const FALL: Vec3 = Vec3::new(0.0, -2.0, 0.0);

    fn cubes(height: f32) -> ((Box3d, Transform3d), (Box3d, Transform3d)) {
        let falling = cube(Vec3::new(0.5, height, 0.2), Vec3::Y, 0.3);
        let below = cube(Vec3::ZERO, Vec3::Y, 1.0);
        (falling, below)
    }

    #[test]
    fn meet_where_they_overlap() {
        let ((a, at_a), (b, at_b)) = cubes(3.0);
        let hit = a.at(&at_a).cast(&b.at(&at_b), FALL).expect("a hit");
        assert_time(hit.time, 0.5);
        assert_near(hit.normal, Vec3::Y);
        // On the lower cube's top, and under the upper one once it has fallen.
        let p = hit.point;
        assert!((p.y - 1.0).abs() < 1e-4, "{hit:?}");
        let mut landed = at_a;
        landed.translation += hit.time * FALL;
        for at in [at_b, landed] {
            let q = local(p, &at);
            assert!(
                q.x.abs() <= 1.0 + 1e-4 && q.z.abs() <= 1.0 + 1e-4,
                "{hit:?}"
            );
        }
        let span = a.at(&at_a).toi_and_exit(&b.at(&at_b), FALL);
        let (entry, exit) = span.expect("a span");
        assert_time(entry, 0.5);
        assert_time(exit, 2.5);
    }

    #[test]
    fn part_straight_up() {
        let ((a, at_a), (b, at_b)) = cubes(1.9);
        let p = a.at(&at_a).penetrates(&b.at(&at_b)).expect("a way out");
        assert_near(p, Vec3::new(0.0, 0.1, 0.0));
    }

    #[test]
    fn touch_side_by_side() {
        // Turned a quarter more, the lower cube is the same, but goes through the test too.
        let at_a = Transform3d::from_rotation(Quat::from_rotation_y(0.4));
        let at_b =
            Transform3d::from_rotation(Quat::from_rotation_y(0.4 + std::f32::consts::FRAC_PI_2))
                .with_translation(Vec3::new(0.0, 2.0, 0.0));
        let cube = Box3d::cube(1.0);
        let (a, b) = (cube.at(&at_a), cube.at(&at_b));
        // Touching counts.
        assert!(a.collides(&b));
        assert_near(a.penetrates(&b).expect("touching"), Vec3::ZERO);
        let apart = at_b.with_translation(Vec3::new(0.0, 2.001, 0.0));
        assert!(!a.collides(&cube.at(&apart)));
    }
}

/// Two cubes turned an eighth about z, a quarter apart: the same shape, the second through the
/// test. Moving along x, the first one's rightmost edge meets the second one's leftmost, parallel
/// to it.
#[test]
fn parallel_edges_meet_where_they_run_side_by_side() {
    let (a, at_a) = cube(Vec3::ZERO, Vec3::Z, FRAC_PI_4);
    let (b, at_b) = cube(Vec3::new(5.0, 0.0, 0.5), Vec3::Z, 3.0 * FRAC_PI_4);
    let hit = a.at(&at_a).cast(&b.at(&at_b), Vec3::X).expect("a hit");
    assert_time(hit.time, 5.0 - 2.0 * SQRT_2);
    // Out of either face that meets at the edge, or between them.
    let n = hit.normal;
    assert!(
        (n.length() - 1.0).abs() < 1e-5 && n.z.abs() < 1e-4 && n.x <= -FRAC_1_SQRT_2 + 1e-4,
        "{hit:?}"
    );
    // On the edge, where both cubes are: their z run from -1 to 1 and from -0.5 to 1.5.
    let p = hit.point;
    assert!(
        (p.x - (5.0 - SQRT_2)).abs() < 1e-4
            && p.y.abs() < 1e-4
            && (-0.5 - 1e-4..=1.0 + 1e-4).contains(&p.z),
        "{hit:?}"
    );
}
