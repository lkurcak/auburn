//! Randomized tests against an exact ground truth.
//!
//! Each test runs seeded cases for a list of shape pairs and compares every query with
//! [`truth`], which is computed in f64 without the library. The cases are the same on every
//! run and platform. `AUBURN_RANDOMIZED_SCALE=20` runs 20 times as many.
//!
//! A pair is in a main test only if it also passes at 20 times the cases. Pairs that fail
//! sit in `#[ignore]`d tests named after the main test plus what is wrong, and the reason
//! names the `BACKLOG.md` details file of every item that has to land first. Some of them
//! only fail at the larger scale, so check an item with
//! `AUBURN_RANDOMIZED_SCALE=20 cargo test --profile randomized --all-features -- --ignored`,
//! then move the pairs that pass into the main test. The profile is optimized, as release is,
//! with debug assertions on, so that auburn forces no inlining: in release, every query inlined
//! for every pair under every transformation takes this suite about 3 minutes to build, and
//! 2D's about 11 minutes and 17 GB.

mod check;
mod sample;
mod touches;
mod truth;

use auburn3d::prelude::*;
use check::{Kind, Report, Slack};
use sample::{Config, Hull, Pill, Rock, Round};

const STATIC_CASES: usize = 1000;
const CAST_CASES: usize = 300;
const FAR_CASES: usize = 100;
const DEEP_CASES: usize = 100;
const MOVE_CASES: usize = 100;
const TOUCH_CASES: usize = 300;

/// `static_test!(name: check @ T, config, [A-B, ...])` runs `check::check` on each pair,
/// with both shapes placed by a `T`.
macro_rules! static_test {
    ($(#[$attr:meta])* $name:ident: $check:ident @ $T:ty, $cfg:expr, [$($A:ident-$B:ident),* $(,)?]) => {
        $(#[$attr])*
        #[test]
        fn $name() {
            let mut report = Report::default();
            $(
                let pair = check::overlaps::<$A, $B, $T>();
                report.push(check::$check(&pair, &$cfg, $cfg.cases(STATIC_CASES)));
            )*
            report.finish();
        }
    };
}

/// `cast_test!(name: Kind @ T, config, [A-B, ...])` checks the cast `Kind` on each pair, with
/// `a` moving and both shapes placed by a `T`; `@ (TA, TB)` places `a` by a `TA` and `b` by a
/// `TB`. `Kind at rest` checks it at zero velocity instead.
macro_rules! cast_test {
    ($(#[$attr:meta])* $name:ident: $kind:ident @ ($TA:ty, $TB:ty), $cfg:expr, [$($A:ident-$B:ident),* $(,)?]) => {
        $(#[$attr])*
        #[test]
        fn $name() {
            let mut report = Report::default();
            $(
                let pair = check::casts::<$A, $B, $TA, $TB>();
                report.push(check::cast(&pair, &$cfg, $cfg.cases(CAST_CASES), Kind::$kind));
            )*
            report.finish();
        }
    };
    ($(#[$attr:meta])* $name:ident: $kind:ident at rest @ ($TA:ty, $TB:ty), $cfg:expr, [$($A:ident-$B:ident),* $(,)?]) => {
        $(#[$attr])*
        #[test]
        fn $name() {
            let mut report = Report::default();
            $(
                let pair = check::casts::<$A, $B, $TA, $TB>();
                report.push(check::cast_at_rest(&pair, &$cfg, $cfg.cases(CAST_CASES), Kind::$kind));
            )*
            report.finish();
        }
    };
    ($(#[$attr:meta])* $name:ident: $kind:ident @ $T:ty, $cfg:expr, $pairs:tt) => {
        cast_test!($(#[$attr])* $name: $kind @ ($T, $T), $cfg, $pairs);
    };
    ($(#[$attr:meta])* $name:ident: $kind:ident at rest @ $T:ty, $cfg:expr, $pairs:tt) => {
        cast_test!($(#[$attr])* $name: $kind at rest @ ($T, $T), $cfg, $pairs);
    };
}

/// `every_pair!(test!(args,))` is `test!(args, [A-B, ...])` with every ordered pair of the
/// shapes the checks sample.
macro_rules! every_pair {
    ($test:ident!($($args:tt)*)) => {
        $test!($($args)* [
            Point-Point, Point-Ball, Point-Box3d, Point-Segment, Point-Capsule, Point-Poly3d,
            Ball-Point, Ball-Ball, Ball-Box3d, Ball-Segment, Ball-Capsule, Ball-Poly3d,
            Box3d-Point, Box3d-Ball, Box3d-Box3d, Box3d-Segment, Box3d-Capsule, Box3d-Poly3d,
            Segment-Point, Segment-Ball, Segment-Box3d, Segment-Segment, Segment-Capsule,
            Segment-Poly3d, Capsule-Point, Capsule-Ball, Capsule-Box3d, Capsule-Segment,
            Capsule-Capsule, Capsule-Poly3d, Poly3d-Point, Poly3d-Ball, Poly3d-Box3d,
            Poly3d-Segment, Poly3d-Capsule, Poly3d-Poly3d
        ]);
    };
}

/// The tests of the cast `Kind`: every pair, under every transformation and some mixes of them.
macro_rules! cast_tests {
    ($kind:ident) => {
        every_pair!(cast_test!(vec3: $kind @ Vec3, Config::BASE,));
        every_pair!(cast_test!(vec3_tiny: $kind @ Vec3, Config::TINY,));
        every_pair!(cast_test!(vec3_huge: $kind @ Vec3, Config::HUGE,));
        every_pair!(cast_test!(vec3_far: $kind @ Vec3, Config::FAR,));
        every_pair!(cast_test!(scale_translate3d: $kind @ ScaleTranslate3d, Config::BASE,));
        every_pair!(cast_test!(
            scale_translate3d_mirrored: $kind @ ScaleTranslate3d, Config::MIRRORED,
        ));
        every_pair!(cast_test!(
            transform3d_axis_aligned: $kind @ Transform3d, Config::AXIS_ALIGNED,
        ));
        every_pair!(cast_test!(transform3d_rigid: $kind @ Transform3d, Config::RIGID,));
        every_pair!(cast_test!(transform3d: $kind @ Transform3d, Config::BASE,));
        every_pair!(cast_test!(transform3d_mirrored: $kind @ Transform3d, Config::MIRRORED,));
        every_pair!(cast_test!(transform3d_tiny: $kind @ Transform3d, Config::TINY,));
        every_pair!(cast_test!(transform3d_huge: $kind @ Transform3d, Config::HUGE,));
        every_pair!(cast_test!(transform3d_far: $kind @ Transform3d, Config::FAR,));
        every_pair!(cast_test!(vec3_slow: $kind @ Vec3, Config::SLOW,));
        every_pair!(cast_test!(vec3_fast: $kind @ Vec3, Config::FAST,));
        every_pair!(cast_test!(transform3d_slow: $kind @ Transform3d, Config::SLOW,));
        every_pair!(cast_test!(transform3d_fast: $kind @ Transform3d, Config::FAST,));
        every_pair!(cast_test!(
            #[cfg(feature = "bevy")]
            bevy_transform: $kind @ bevy::prelude::Transform, Config::BASE,
        ));
        every_pair!(cast_test!(
            #[cfg(feature = "bevy")]
            bevy_transform_mirrored: $kind @ bevy::prelude::Transform, Config::MIRRORED,
        ));
        every_pair!(cast_test!(
            #[cfg(feature = "bevy")]
            bevy_transform_uneven: $kind @ bevy::prelude::Transform, Config::UNEVEN,
        ));
        every_pair!(cast_test!(vec3_and_transform3d: $kind @ (Vec3, Transform3d), Config::BASE,));
        every_pair!(cast_test!(
            transform3d_and_scale_translate3d: $kind @ (Transform3d, ScaleTranslate3d),
            Config::MIRRORED,
        ));
        every_pair!(cast_test!(
            scale_translate3d_and_vec3: $kind @ (ScaleTranslate3d, Vec3), Config::MIRRORED,
        ));
        every_pair!(cast_test!(
            #[cfg(feature = "bevy")]
            bevy_transform_and_transform3d: $kind @ (bevy::prelude::Transform, Transform3d),
            Config::MIRRORED,
        ));
        every_pair!(cast_test!(vec3_at_rest: $kind at rest @ Vec3, Config::BASE,));
        every_pair!(cast_test!(transform3d_at_rest: $kind at rest @ Transform3d, Config::RIGID,));
        every_pair!(cast_test!(
            vec3_and_transform3d_at_rest: $kind at rest @ (Vec3, Transform3d), Config::BASE,
        ));
        every_pair!(cast_test!(
            #[cfg(feature = "bevy")]
            bevy_transform_at_rest: $kind at rest @ bevy::prelude::Transform, Config::MIRRORED,
        ));
    };
}

/// `own_pairs!(test!(args,))` is `test!(args, [A-B, ...])` with a game's own ball and capsule,
/// [`Round`] and [`Pill`], as `a`, against every shape the checks sample and each other: their
/// pairs go through the support functions alone, curved, with no radius to round by.
macro_rules! own_pairs {
    ($test:ident!($($args:tt)*)) => {
        $test!($($args)* [
            Round-Point, Round-Ball, Round-Box3d, Round-Segment, Round-Capsule, Round-Poly3d,
            Round-Round, Round-Pill, Pill-Point, Pill-Ball, Pill-Box3d, Pill-Segment, Pill-Capsule,
            Pill-Poly3d, Pill-Round, Pill-Pill
        ]);
    };
}

/// `cylinder_pairs!(test!(args,))` is `test!(args, [A-B, ...])` with a [`Cylinder3d`] against every other
/// built-in shape the checks sample, and what meets it as the other shape. It is curved, with no
/// radius to round it by, as those of [`own_pairs`] are, and unlike them has rims and flat sides. Two
/// of them have tests of their own, with [`fewer`](Config::fewer) cases.
macro_rules! cylinder_pairs {
    ($test:ident!($($args:tt)*)) => {
        $test!($($args)* [
            Cylinder3d-Point, Cylinder3d-Ball, Cylinder3d-Box3d, Cylinder3d-Segment, Cylinder3d-Capsule,
            Cylinder3d-Poly3d, Ball-Cylinder3d, Box3d-Cylinder3d, Capsule-Cylinder3d
        ]);
    };
}

/// `own_cast_tests!(Kind, pairs)` checks the cast `Kind` on the pairs that `pairs!` lists, of
/// [`own_pairs`] or [`cylinder_pairs`], under fewer transformations than [`cast_tests`]: the support functions' cast is
/// the same for every pair, and the other pairs' tests take it under the rest.
macro_rules! own_cast_tests {
    ($kind:ident, $pairs:ident $(, #[$attr:meta])*) => {
        $pairs!(cast_test!($(#[$attr])* own_vec3: $kind @ Vec3, Config::BASE,));
        $pairs!(cast_test!($(#[$attr])* own_transform3d: $kind @ Transform3d, Config::BASE,));
        $pairs!(cast_test!($(#[$attr])* own_transform3d_tiny: $kind @ Transform3d, Config::TINY,));
        $pairs!(cast_test!($(#[$attr])* own_transform3d_huge: $kind @ Transform3d, Config::HUGE,));
        $pairs!(cast_test!($(#[$attr])* own_transform3d_far: $kind @ Transform3d, Config::FAR,));
        $pairs!(cast_test!($(#[$attr])* own_transform3d_slow: $kind @ Transform3d, Config::SLOW,));
        $pairs!(cast_test!($(#[$attr])* own_transform3d_fast: $kind @ Transform3d, Config::FAST,));
        $pairs!(cast_test!($(#[$attr])* own_vec3_at_rest: $kind at rest @ Vec3, Config::BASE,));
        $pairs!(cast_test!(
            $(#[$attr])* own_transform3d_at_rest: $kind at rest @ Transform3d, Config::RIGID,
        ));
    };
}

/// `collides_pairs!(test!(args,))` is `test!(args, [A-B, ...])` with every pair of the shapes
/// the checks sample, one way round, as `collides` is checked both ways.
macro_rules! collides_pairs {
    ($test:ident!($($args:tt)*)) => {
        $test!($($args)* [
            Point-Point, Point-Ball, Point-Box3d, Point-Segment, Point-Capsule, Point-Poly3d,
            Ball-Ball, Ball-Box3d, Ball-Segment, Ball-Capsule, Ball-Poly3d, Box3d-Box3d,
            Box3d-Segment, Box3d-Capsule, Box3d-Poly3d, Segment-Segment, Segment-Capsule,
            Segment-Poly3d, Capsule-Capsule, Capsule-Poly3d, Poly3d-Poly3d
        ]);
    };
}

/// `penetrates_pairs!(test!(args,))` is `test!(args, [A-B, ...])` with the pairs of
/// [`collides_pairs`] but two points, two segments, and a point and a segment, which meet only
/// where one's path crosses the other, with no depth to check. `penetrates` is checked both ways
/// too.
macro_rules! penetrates_pairs {
    ($test:ident!($($args:tt)*)) => {
        $test!($($args)* [
            Point-Ball, Point-Box3d, Point-Capsule, Point-Poly3d, Ball-Ball, Ball-Box3d,
            Ball-Segment, Ball-Capsule, Ball-Poly3d, Box3d-Box3d, Box3d-Segment, Box3d-Capsule,
            Box3d-Poly3d, Segment-Capsule, Segment-Poly3d, Capsule-Capsule, Capsule-Poly3d,
            Poly3d-Poly3d
        ]);
    };
}

mod collides {
    use super::*;
    own_pairs!(static_test!(own_vec3: collides @ Vec3, Config::BASE,));
    own_pairs!(static_test!(own_transform3d: collides @ Transform3d, Config::BASE,));
    own_pairs!(static_test!(own_transform3d_far: collides @ Transform3d, Config::FAR,));
    cylinder_pairs!(static_test!(cylinder_vec3: collides @ Vec3, Config::BASE,));
    cylinder_pairs!(static_test!(cylinder_transform3d: collides @ Transform3d, Config::BASE,));
    cylinder_pairs!(static_test!(cylinder_transform3d_far: collides @ Transform3d, Config::FAR,));
    static_test!(two_cylinders: collides @ Transform3d, Config::BASE.fewer(), [Cylinder3d-Cylinder3d]);
    collides_pairs!(static_test!(vec3: collides @ Vec3, Config::BASE,));
    collides_pairs!(static_test!(scale_translate3d: collides @ ScaleTranslate3d, Config::BASE,));
    collides_pairs!(
        static_test!(scale_translate3d_mirrored: collides @ ScaleTranslate3d, Config::MIRRORED,)
    );
    collides_pairs!(static_test!(transform3d: collides @ Transform3d, Config::BASE,));
    collides_pairs!(static_test!(transform3d_mirrored: collides @ Transform3d, Config::MIRRORED,));
    collides_pairs!(static_test!(transform3d_tiny: collides @ Transform3d, Config::TINY,));
    collides_pairs!(static_test!(transform3d_huge: collides @ Transform3d, Config::HUGE,));
    collides_pairs!(static_test!(vec3_far: collides @ Vec3, Config::FAR,));
    collides_pairs!(static_test!(
        #[cfg(feature = "bevy")]
        bevy_transform: collides @ bevy::prelude::Transform, Config::BASE,
    ));
    collides_pairs!(static_test!(
        #[cfg(feature = "bevy")]
        bevy_transform_mirrored: collides @ bevy::prelude::Transform, Config::MIRRORED,
    ));
    collides_pairs!(static_test!(
        #[cfg(feature = "bevy")]
        bevy_transform_uneven: collides @ bevy::prelude::Transform, Config::UNEVEN,
    ));
}

mod penetrates {
    use super::*;
    own_pairs!(static_test!(own_vec3: penetrates @ Vec3, Config::BASE,));
    own_pairs!(static_test!(own_transform3d: penetrates @ Transform3d, Config::BASE,));
    own_pairs!(static_test!(own_transform3d_far: penetrates @ Transform3d, Config::FAR,));
    cylinder_pairs!(static_test!(cylinder_vec3: penetrates @ Vec3, Config::BASE,));
    cylinder_pairs!(static_test!(cylinder_transform3d: penetrates @ Transform3d, Config::BASE,));
    cylinder_pairs!(static_test!(cylinder_transform3d_far: penetrates @ Transform3d, Config::FAR,));
    static_test!(two_cylinders: penetrates @ Transform3d, Config::BASE.fewer(), [Cylinder3d-Cylinder3d]);
    penetrates_pairs!(static_test!(vec3: penetrates @ Vec3, Config::BASE,));
    penetrates_pairs!(
        static_test!(scale_translate3d: penetrates @ ScaleTranslate3d, Config::BASE,)
    );
    penetrates_pairs!(
        static_test!(scale_translate3d_mirrored: penetrates @ ScaleTranslate3d, Config::MIRRORED,)
    );
    penetrates_pairs!(static_test!(transform3d: penetrates @ Transform3d, Config::BASE,));
    penetrates_pairs!(
        static_test!(transform3d_mirrored: penetrates @ Transform3d, Config::MIRRORED,)
    );
    penetrates_pairs!(static_test!(transform3d_tiny: penetrates @ Transform3d, Config::TINY,));
    penetrates_pairs!(static_test!(transform3d_huge: penetrates @ Transform3d, Config::HUGE,));
    penetrates_pairs!(static_test!(vec3_far: penetrates @ Vec3, Config::FAR,));
    penetrates_pairs!(static_test!(
        #[cfg(feature = "bevy")]
        bevy_transform: penetrates @ bevy::prelude::Transform, Config::BASE,
    ));
    penetrates_pairs!(static_test!(
        #[cfg(feature = "bevy")]
        bevy_transform_mirrored: penetrates @ bevy::prelude::Transform, Config::MIRRORED,
    ));
    penetrates_pairs!(static_test!(
        #[cfg(feature = "bevy")]
        bevy_transform_uneven: penetrates @ bevy::prelude::Transform, Config::UNEVEN,
    ));
}

mod toi {
    use super::*;
    cast_tests!(Toi);
    own_cast_tests!(Toi, own_pairs);
    mod cylinder {
        use super::*;
        own_cast_tests!(Toi, cylinder_pairs);
        cast_test!(two: Toi @ Transform3d, Config::BASE.fewer(), [Cylinder3d-Cylinder3d]);
        cast_test!(two_huge: Toi @ Transform3d, Config::HUGE.fewer(), [Cylinder3d-Cylinder3d]);
    }
}

mod toi_and_exit {
    use super::*;
    cast_tests!(ToiAndExit);
    own_cast_tests!(ToiAndExit, own_pairs);
    mod cylinder {
        use super::*;
        own_cast_tests!(ToiAndExit, cylinder_pairs);
        cast_test!(two: ToiAndExit @ Transform3d, Config::BASE.fewer(), [Cylinder3d-Cylinder3d]);
        cast_test!(two_huge: ToiAndExit @ Transform3d, Config::HUGE.fewer(), [Cylinder3d-Cylinder3d]);
    }
}

mod cast {
    use super::*;
    cast_tests!(Cast);
    own_cast_tests!(Cast, own_pairs);
    mod cylinder {
        use super::*;
        own_cast_tests!(Cast, cylinder_pairs);
        cast_test!(two: Cast @ Transform3d, Config::BASE.fewer(), [Cylinder3d-Cylinder3d]);
        cast_test!(two_huge: Cast @ Transform3d, Config::HUGE.fewer(), [Cylinder3d-Cylinder3d]);
    }
}

/// `far_test!(name @ T, config, slack, [A-B, ...])` runs `check::far` on each pair, with both
/// shapes placed by a `T`, within `slack`.
macro_rules! far_test {
    (
        $(#[$attr:meta])* $name:ident @ $T:ty, $cfg:expr, $slack:expr,
        [$($A:ident-$B:ident),* $(,)?]
    ) => {
        $(#[$attr])*
        #[test]
        fn $name() {
            let mut report = Report::default();
            $(
                let pair = check::casts::<$A, $B, $T, $T>();
                report.push(check::far(&pair, &$cfg, $cfg.cases(FAR_CASES), $slack));
            )*
            report.finish();
        }
    };
}

/// `far_pairs!(test!(args,))` is `test!(args, [A-B, ...])` with every ordered pair but a point
/// and a segment, or two of either, which meet only where one's path crosses the other, so that no
/// path through goes deeper than a rounding.
macro_rules! far_pairs {
    ($test:ident!($($args:tt)*)) => {
        $test!($($args)* [
            Point-Ball, Point-Box3d, Point-Capsule, Point-Poly3d, Ball-Point, Ball-Ball, Ball-Box3d,
            Ball-Segment, Ball-Capsule, Ball-Poly3d, Box3d-Point, Box3d-Ball, Box3d-Box3d,
            Box3d-Segment, Box3d-Capsule, Box3d-Poly3d, Segment-Ball, Segment-Box3d,
            Segment-Capsule, Segment-Poly3d, Capsule-Point, Capsule-Ball, Capsule-Box3d,
            Capsule-Segment, Capsule-Capsule, Capsule-Poly3d, Poly3d-Point, Poly3d-Ball,
            Poly3d-Box3d, Poly3d-Segment, Poly3d-Capsule, Poly3d-Poly3d
        ]);
    };
}

mod far {
    use super::*;
    far_pairs!(far_test!(vec3 @ Vec3, Config::BASE, Slack::EXACT,));
    far_pairs!(far_test!(transform3d @ Transform3d, Config::BASE, Slack::EXACT,));
    own_pairs!(far_test!(own_vec3 @ Vec3, Config::BASE, Slack::EXACT,));
    own_pairs!(far_test!(own_transform3d @ Transform3d, Config::BASE, Slack::EXACT,));
    cylinder_pairs!(far_test!(cylinder_vec3 @ Vec3, Config::BASE, Slack::EXACT,));
    cylinder_pairs!(far_test!(cylinder_transform3d @ Transform3d, Config::BASE, Slack::EXACT,));
    far_test!(two_cylinders @ Transform3d, Config::BASE.fewer(), Slack::EXACT, [Cylinder3d-Cylinder3d]);
    far_pairs!(far_test!(
        #[cfg(feature = "bevy")]
        bevy_transform_uneven @ bevy::prelude::Transform, Config::UNEVEN, Slack::EXACT,
    ));
}

/// `deep_test!(name: check @ T, config, [A-B, ...])` runs `check::check`, `deep` or `joined`, on each
/// pair, with both shapes placed by a `T`.
macro_rules! deep_test {
    ($(#[$attr:meta])* $name:ident: $check:ident @ $T:ty, $cfg:expr, [$($A:ident-$B:ident),* $(,)?]) => {
        $(#[$attr])*
        #[test]
        fn $name() {
            let mut report = Report::default();
            $(
                let pair = check::casts::<$A, $B, $T, $T>();
                report.push(check::$check(&pair, &$cfg, $cfg.cases(DEEP_CASES)));
            )*
            report.finish();
        }
    };
}

mod deep {
    use super::*;
    own_pairs!(deep_test!(own_vec3: deep @ Vec3, Config::BASE,));
    own_pairs!(deep_test!(own_transform3d: deep @ Transform3d, Config::BASE,));
    own_pairs!(deep_test!(own_transform3d_tiny: deep @ Transform3d, Config::TINY,));
    own_pairs!(deep_test!(own_transform3d_huge: deep @ Transform3d, Config::HUGE,));
    own_pairs!(deep_test!(own_transform3d_far: deep @ Transform3d, Config::FAR,));
    cylinder_pairs!(deep_test!(cylinder_vec3: deep @ Vec3, Config::BASE,));
    cylinder_pairs!(deep_test!(cylinder_transform3d: deep @ Transform3d, Config::BASE,));
    cylinder_pairs!(deep_test!(cylinder_transform3d_tiny: deep @ Transform3d, Config::TINY,));
    cylinder_pairs!(deep_test!(cylinder_transform3d_huge: deep @ Transform3d, Config::HUGE,));
    cylinder_pairs!(deep_test!(cylinder_transform3d_far: deep @ Transform3d, Config::FAR,));
    deep_test!(two_cylinders: deep @ Transform3d, Config::BASE.fewer(), [Cylinder3d-Cylinder3d]);
    // A ball and a capsule are curved as a game's own shapes are where they are stretched.
    deep_test!(
        #[cfg(feature = "bevy")]
        bevy_transform_uneven: deep @ bevy::prelude::Transform, Config::UNEVEN,
        [
            Ball-Point, Ball-Ball, Ball-Box3d, Ball-Segment, Ball-Capsule, Ball-Poly3d,
            Capsule-Point, Capsule-Ball, Capsule-Box3d, Capsule-Segment, Capsule-Capsule,
            Capsule-Poly3d
        ]
    );
}

/// `rounded_pairs!(test!(args,))` is `test!(args, [A-B, ...])` with every ordered pair of which a ball or a
/// capsule is one, so that they are in each other by a radius where their cores only touch.
macro_rules! rounded_pairs {
    ($test:ident!($($args:tt)*)) => {
        $test!($($args)* [
            Ball-Point, Ball-Ball, Ball-Box3d, Ball-Segment, Ball-Capsule, Ball-Poly3d,
            Capsule-Point, Capsule-Ball, Capsule-Box3d, Capsule-Segment, Capsule-Capsule,
            Capsule-Poly3d, Point-Ball, Point-Capsule, Box3d-Ball, Box3d-Capsule, Segment-Ball,
            Segment-Capsule, Poly3d-Ball, Poly3d-Capsule
        ]);
    };
}

mod joined {
    use super::*;
    rounded_pairs!(deep_test!(vec3: joined @ Vec3, Config::BASE,));
    rounded_pairs!(deep_test!(transform3d: joined @ Transform3d, Config::BASE,));
    rounded_pairs!(deep_test!(transform3d_mirrored: joined @ Transform3d, Config::MIRRORED,));
    rounded_pairs!(deep_test!(transform3d_tiny: joined @ Transform3d, Config::TINY,));
    rounded_pairs!(deep_test!(transform3d_huge: joined @ Transform3d, Config::HUGE,));
    rounded_pairs!(deep_test!(transform3d_far: joined @ Transform3d, Config::FAR,));
    rounded_pairs!(deep_test!(
        #[cfg(feature = "bevy")]
        bevy_transform_uneven: joined @ bevy::prelude::Transform, Config::UNEVEN,
    ));
    own_pairs!(deep_test!(own_vec3: joined @ Vec3, Config::BASE,));
    own_pairs!(deep_test!(own_transform3d: joined @ Transform3d, Config::BASE,));
    deep_test!(
        cylinder_vec3: joined @ Vec3, Config::BASE,
        [Ball-Cylinder3d, Capsule-Cylinder3d, Cylinder3d-Ball, Cylinder3d-Capsule]
    );
    deep_test!(
        cylinder_transform3d: joined @ Transform3d, Config::BASE,
        [Ball-Cylinder3d, Capsule-Cylinder3d, Cylinder3d-Ball, Cylinder3d-Capsule]
    );
    deep_test!(
        cylinder_transform3d_far: joined @ Transform3d, Config::FAR,
        [Ball-Cylinder3d, Capsule-Cylinder3d, Cylinder3d-Ball, Cylinder3d-Capsule]
    );
}

/// `moves_test!(name: check @ T, config, [A-B, ...])` runs `check::check`, `moves`, `touching` or `cornered`, on
/// each pair, against a `B` of `config`, with both shapes placed by a `T`.
macro_rules! moves_test {
    ($(#[$attr:meta])* $name:ident: $check:ident @ $T:ty, $cfg:expr, [$($A:ident-$B:ident),* $(,)?]) => {
        $(#[$attr])*
        #[test]
        fn $name() {
            let mut report = Report::default();
            $(
                let pair = check::approaches::<$A, $B, $T>();
                report.push(check::$check(&pair, &$cfg, $cfg.cases(MOVE_CASES)));
            )*
            report.finish();
        }
    };
}

/// `moving_pairs!(test!(args,))` is `test!(args, [A-B, ...])` with each shape that has a skin against
/// each, and against a segment.
macro_rules! moving_pairs {
    ($test:ident!($($args:tt)*)) => {
        $test!($($args)* [
            Ball-Ball, Ball-Box3d, Ball-Segment, Ball-Capsule, Ball-Poly3d, Ball-Round, Ball-Pill,
            Box3d-Ball, Box3d-Box3d, Box3d-Segment, Box3d-Capsule, Box3d-Poly3d, Box3d-Round,
            Capsule-Ball, Capsule-Box3d, Capsule-Segment, Capsule-Capsule, Capsule-Poly3d,
            Capsule-Round, Poly3d-Ball, Poly3d-Box3d, Poly3d-Segment, Poly3d-Capsule, Poly3d-Poly3d,
            Poly3d-Round, Round-Ball, Round-Box3d, Round-Segment, Round-Capsule, Round-Poly3d,
            Round-Round, Pill-Ball, Pill-Box3d, Pill-Segment, Pill-Capsule, Pill-Poly3d, Pill-Round
        ]);
    };
}

mod moves {
    use super::*;
    moving_pairs!(moves_test!(vec3: moves @ Vec3, Config::BASE,));
    moving_pairs!(moves_test!(vec3_10_times: moves @ Vec3, Config::TIMES_10,));
    moving_pairs!(moves_test!(vec3_100_times: moves @ Vec3, Config::TIMES_100,));
    moving_pairs!(moves_test!(transform3d: moves @ Transform3d, Config::BASE,));
    moving_pairs!(moves_test!(transform3d_10_times: moves @ Transform3d, Config::TIMES_10,));
    moving_pairs!(moves_test!(transform3d_100_times: moves @ Transform3d, Config::TIMES_100,));
    cylinder_pairs!(moves_test!(cylinder_vec3: moves @ Vec3, Config::BASE,));
    cylinder_pairs!(moves_test!(cylinder_vec3_100_times: moves @ Vec3, Config::TIMES_100,));
    cylinder_pairs!(
        moves_test!(cylinder_transform3d_10_times: moves @ Transform3d, Config::TIMES_10,)
    );
    moves_test!(
        two_cylinders: moves @ Transform3d, Config::TIMES_10.fewer(), [Cylinder3d-Cylinder3d]
    );
}

/// `hull_pairs!(test!(args,))` is `test!(args, [A-B, ...])` with a game's own polyhedron, [`Hull`], against
/// a point and a segment, each way round: the set of the moves that put one onto the other has as few
/// corners as they do, and where they only touch, the way out is a face's, which no support function
/// says.
macro_rules! hull_pairs {
    ($test:ident!($($args:tt)*)) => {
        $test!($($args)* [Hull-Point, Hull-Segment, Point-Hull, Segment-Hull]);
    };
}

mod touching {
    use super::*;
    far_pairs!(moves_test!(vec3: touching @ Vec3, Config::BASE,));
    far_pairs!(moves_test!(vec3_10_times: touching @ Vec3, Config::TIMES_10,));
    far_pairs!(moves_test!(transform3d: touching @ Transform3d, Config::BASE,));
    far_pairs!(moves_test!(transform3d_10_times: touching @ Transform3d, Config::TIMES_10,));
    own_pairs!(moves_test!(own_vec3: touching @ Vec3, Config::BASE,));
    own_pairs!(moves_test!(own_vec3_10_times: touching @ Vec3, Config::TIMES_10,));
    own_pairs!(moves_test!(own_transform3d: touching @ Transform3d, Config::BASE,));
    own_pairs!(moves_test!(own_transform3d_10_times: touching @ Transform3d, Config::TIMES_10,));
    cylinder_pairs!(moves_test!(cylinder_vec3: touching @ Vec3, Config::BASE,));
    cylinder_pairs!(
        moves_test!(cylinder_transform3d_10_times: touching @ Transform3d, Config::TIMES_10,)
    );
    moves_test!(two_cylinders: touching @ Vec3, Config::BASE.fewer(), [Cylinder3d-Cylinder3d]);
    // No path goes deep through two segments, but a game's next one goes on in the plane of both.
    moves_test!(segments_vec3: touching @ Vec3, Config::BASE, [Segment-Segment]);
    moves_test!(segments_vec3_10_times: touching @ Vec3, Config::TIMES_10, [Segment-Segment]);
    moves_test!(segments_transform3d: touching @ Transform3d, Config::BASE, [Segment-Segment]);
    moves_test!(
        segments_transform3d_10_times: touching @ Transform3d, Config::TIMES_10, [Segment-Segment]
    );
    hull_pairs!(moves_test!(hull_vec3: touching @ Vec3, Config::BASE,));
    hull_pairs!(moves_test!(hull_transform3d: touching @ Transform3d, Config::BASE,));
    hull_pairs!(moves_test!(hull_transform3d_10_times: touching @ Transform3d, Config::TIMES_10,));
    // A stretched polyhedron takes no formula against a point or a segment, as a game's own doesn't.
    moves_test!(
        #[cfg(feature = "bevy")]
        bevy_transform_uneven: touching @ bevy::prelude::Transform, Config::UNEVEN,
        [Point-Poly3d, Segment-Poly3d, Poly3d-Point, Poly3d-Segment]
    );
    hull_pairs!(moves_test!(
        #[cfg(feature = "bevy")]
        hull_bevy_transform_uneven: touching @ bevy::prelude::Transform, Config::UNEVEN,
    ));
}

mod cornered {
    use super::*;
    far_pairs!(moves_test!(vec3: cornered @ Vec3, Config::BASE,));
    far_pairs!(moves_test!(vec3_10_times: cornered @ Vec3, Config::TIMES_10,));
    far_pairs!(moves_test!(transform3d: cornered @ Transform3d, Config::BASE,));
    far_pairs!(moves_test!(transform3d_10_times: cornered @ Transform3d, Config::TIMES_10,));
    own_pairs!(moves_test!(own_vec3: cornered @ Vec3, Config::BASE,));
    own_pairs!(moves_test!(own_vec3_10_times: cornered @ Vec3, Config::TIMES_10,));
    own_pairs!(moves_test!(own_transform3d: cornered @ Transform3d, Config::BASE,));
    own_pairs!(moves_test!(own_transform3d_10_times: cornered @ Transform3d, Config::TIMES_10,));
    cylinder_pairs!(moves_test!(cylinder_vec3: cornered @ Vec3, Config::BASE,));
    cylinder_pairs!(
        moves_test!(cylinder_transform3d_10_times: cornered @ Transform3d, Config::TIMES_10,)
    );
    moves_test!(two_cylinders: cornered @ Vec3, Config::BASE.fewer(), [Cylinder3d-Cylinder3d]);
    moves_test!(segments_vec3: cornered @ Vec3, Config::BASE, [Segment-Segment]);
    moves_test!(segments_vec3_10_times: cornered @ Vec3, Config::TIMES_10, [Segment-Segment]);
    moves_test!(segments_transform3d: cornered @ Transform3d, Config::BASE, [Segment-Segment]);
    moves_test!(
        segments_transform3d_10_times: cornered @ Transform3d, Config::TIMES_10, [Segment-Segment]
    );
    hull_pairs!(moves_test!(hull_vec3: cornered @ Vec3, Config::BASE,));
    hull_pairs!(moves_test!(hull_transform3d: cornered @ Transform3d, Config::BASE,));
    hull_pairs!(moves_test!(hull_transform3d_10_times: cornered @ Transform3d, Config::TIMES_10,));
    // A stretched polyhedron takes no formula against a point or a segment, as a game's own doesn't.
    moves_test!(
        #[cfg(feature = "bevy")]
        bevy_transform_uneven: cornered @ bevy::prelude::Transform, Config::UNEVEN,
        [Point-Poly3d, Segment-Poly3d, Poly3d-Point, Poly3d-Segment]
    );
    hull_pairs!(moves_test!(
        #[cfg(feature = "bevy")]
        hull_bevy_transform_uneven: cornered @ bevy::prelude::Transform, Config::UNEVEN,
    ));
}

/// `touches_test!(name @ T, config, [A-B, ...])` runs `touches::touches` on each pair, with both shapes
/// placed by a `T`.
macro_rules! touches_test {
    ($(#[$attr:meta])* $name:ident @ $T:ty, $cfg:expr, [$($A:ident-$B:ident),* $(,)?]) => {
        $(#[$attr])*
        #[test]
        fn $name() {
            let mut report = Report::default();
            $(
                let pair = touches::rests::<$A, $B, $T>();
                report.push(touches::touches(&pair, &$cfg, $cfg.cases(TOUCH_CASES)));
            )*
            report.finish();
        }
    };
}

mod each_touch {
    use super::*;
    penetrates_pairs!(touches_test!(vec3 @ Vec3, Config::BASE,));
    penetrates_pairs!(touches_test!(transform3d @ Transform3d, Config::BASE,));
    penetrates_pairs!(touches_test!(transform3d_mirrored @ Transform3d, Config::MIRRORED,));
    penetrates_pairs!(touches_test!(transform3d_tiny @ Transform3d, Config::TINY,));
    penetrates_pairs!(touches_test!(transform3d_huge @ Transform3d, Config::HUGE,));
    penetrates_pairs!(touches_test!(transform3d_far @ Transform3d, Config::FAR,));
    // One of the two 10 and 100 times the other's size, as a body is on a floor.
    penetrates_pairs!(touches_test!(vec3_10_times @ Vec3, Config::TIMES_10,));
    penetrates_pairs!(touches_test!(vec3_100_times @ Vec3, Config::TIMES_100,));
    touches_test!(transform3d_10_times @ Transform3d, Config::TIMES_10, [
        Point-Ball, Point-Box3d, Point-Capsule, Point-Poly3d, Ball-Ball, Ball-Box3d, Ball-Segment,
        Ball-Capsule, Ball-Poly3d, Box3d-Box3d, Box3d-Segment, Box3d-Capsule, Box3d-Poly3d,
        Segment-Capsule, Capsule-Capsule, Capsule-Poly3d,
    ]);
    touches_test!(
        #[ignore = "backlog/each-touch-steps.md"]
        transform3d_10_times_off_a_poly3d @ Transform3d, Config::TIMES_10,
        [Segment-Poly3d, Poly3d-Poly3d]
    );
    touches_test!(transform3d_100_times @ Transform3d, Config::TIMES_100, [
        Point-Ball, Point-Box3d, Point-Capsule, Point-Poly3d, Ball-Ball, Ball-Box3d, Ball-Segment,
        Ball-Capsule, Ball-Poly3d, Box3d-Box3d, Box3d-Segment, Box3d-Capsule, Box3d-Poly3d,
        Segment-Capsule, Capsule-Capsule, Poly3d-Poly3d,
    ]);
    touches_test!(
        #[ignore = "backlog/each-touch-steps.md"]
        transform3d_100_times_off_a_poly3d @ Transform3d, Config::TIMES_100,
        [Segment-Poly3d, Capsule-Poly3d]
    );
    penetrates_pairs!(touches_test!(
        #[cfg(feature = "bevy")]
        bevy_transform_uneven @ bevy::prelude::Transform, Config::UNEVEN,
    ));
    own_pairs!(touches_test!(own_transform3d @ Transform3d, Config::BASE,));
    // Which take EPA and GJK for the way out, and not the separating axis test.
    touches_test!(rocks_transform3d @ Transform3d, Config::BASE, [
        Rock-Rock, Rock-Box3d, Poly3d-Rock, Ball-Rock, Rock-Capsule,
    ]);
    touches_test!(rocks_transform3d_far @ Transform3d, Config::FAR, [Rock-Rock, Rock-Box3d]);
    touches_test!(rocks_transform3d_100_times @ Transform3d, Config::TIMES_100, [
        Rock-Rock, Rock-Box3d, Ball-Rock, Rock-Capsule,
    ]);
    touches_test!(
        #[ignore = "backlog/each-touch-steps.md"]
        rocks_transform3d_100_times_off_a_poly3d @ Transform3d, Config::TIMES_100, [Poly3d-Rock]
    );
}

/// `bounding_box_test!(name @ T, config)` checks the bounding box of every shape the checks
/// sample, placed by a `T`.
macro_rules! bounding_box_test {
    ($(#[$attr:meta])* $name:ident @ $T:ty, $cfg:expr) => {
        $(#[$attr])*
        #[test]
        fn $name() {
            let mut report = Report::default();
            let n = $cfg.cases(STATIC_CASES);
            report.push(check::bounding_box::<Point, $T>(&$cfg, n));
            report.push(check::bounding_box::<Ball, $T>(&$cfg, n));
            report.push(check::bounding_box::<Box3d, $T>(&$cfg, n));
            report.push(check::bounding_box::<Segment, $T>(&$cfg, n));
            report.push(check::bounding_box::<Capsule, $T>(&$cfg, n));
            // Stretched, it has no truth: `tests/cylinders.rs` has its box by hand.
            if !matches!($cfg.scale, sample::Scale::Uneven) {
                report.push(check::bounding_box::<Cylinder3d, $T>(&$cfg, n));
            }
            report.push(check::bounding_box::<Poly3d, $T>(&$cfg, n));
            report.finish();
        }
    };
}

mod bounding_box {
    use super::*;
    bounding_box_test!(vec3 @ Vec3, Config::BASE);
    bounding_box_test!(vec3_tiny @ Vec3, Config::TINY);
    bounding_box_test!(vec3_huge @ Vec3, Config::HUGE);
    bounding_box_test!(vec3_far @ Vec3, Config::FAR);
    bounding_box_test!(scale_translate3d @ ScaleTranslate3d, Config::BASE);
    bounding_box_test!(scale_translate3d_mirrored @ ScaleTranslate3d, Config::MIRRORED);
    bounding_box_test!(transform3d_axis_aligned @ Transform3d, Config::AXIS_ALIGNED);
    bounding_box_test!(transform3d @ Transform3d, Config::BASE);
    bounding_box_test!(transform3d_mirrored @ Transform3d, Config::MIRRORED);
    bounding_box_test!(transform3d_tiny @ Transform3d, Config::TINY);
    bounding_box_test!(transform3d_huge @ Transform3d, Config::HUGE);
    bounding_box_test!(transform3d_far @ Transform3d, Config::FAR);
    bounding_box_test!(
        #[cfg(feature = "bevy")]
        bevy_transform @ bevy::prelude::Transform, Config::BASE
    );
    bounding_box_test!(
        #[cfg(feature = "bevy")]
        bevy_transform_mirrored @ bevy::prelude::Transform, Config::MIRRORED
    );
    bounding_box_test!(
        #[cfg(feature = "bevy")]
        bevy_transform_uneven @ bevy::prelude::Transform, Config::UNEVEN
    );
}

/// `grid_tests!(T, config)` checks the queries on `config`'s grid, with both shapes placed by a `T`.
macro_rules! grid_tests {
    ($T:ty, $cfg:expr) => {
        collides_pairs!(static_test!(collides: collides @ $T, $cfg,));
        penetrates_pairs!(static_test!(penetrates: penetrates @ $T, $cfg,));
        every_pair!(cast_test!(toi: Toi @ $T, $cfg,));
        every_pair!(cast_test!(toi_and_exit: ToiAndExit @ $T, $cfg,));
        every_pair!(cast_test!(cast: Cast @ $T, $cfg,));
        every_pair!(cast_test!(cast_at_rest: Cast at rest @ $T, $cfg,));
        moving_pairs!(moves_test!(moves: moves @ $T, $cfg,));
        far_pairs!(moves_test!(touching: touching @ $T, $cfg,));
        far_pairs!(moves_test!(cornered: cornered @ $T, $cfg,));
        rounded_pairs!(deep_test!(joined: joined @ $T, $cfg,));
        far_pairs!(far_test!(far @ $T, $cfg, Slack::EXACT,));
        penetrates_pairs!(touches_test!(each_touch @ $T, $cfg,));
        bounding_box_test!(bounding_box @ $T, $cfg);
        mod own {
            use super::*;
            own_pairs!(static_test!(collides: collides @ $T, $cfg,));
            own_pairs!(static_test!(penetrates: penetrates @ $T, $cfg,));
            own_pairs!(cast_test!(toi: Toi @ $T, $cfg,));
            own_pairs!(cast_test!(toi_and_exit: ToiAndExit @ $T, $cfg,));
            own_pairs!(cast_test!(cast: Cast @ $T, $cfg,));
            own_pairs!(cast_test!(cast_at_rest: Cast at rest @ $T, $cfg,));
            own_pairs!(moves_test!(touching: touching @ $T, $cfg,));
            own_pairs!(moves_test!(cornered: cornered @ $T, $cfg,));
            own_pairs!(deep_test!(deep: deep @ $T, $cfg,));
            own_pairs!(far_test!(far @ $T, $cfg, Slack::EXACT,));
            own_pairs!(touches_test!(each_touch @ $T, $cfg,));
        }
        // Without `deep` and `far`, where a few of its scenes in 20,000 are wrong: see `Cylinder3d` in
        // BACKLOG.md.
        mod cylinder {
            use super::*;
            cylinder_pairs!(static_test!(collides: collides @ $T, $cfg,));
            cylinder_pairs!(static_test!(penetrates: penetrates @ $T, $cfg,));
            cylinder_pairs!(cast_test!(toi: Toi @ $T, $cfg,));
            cylinder_pairs!(cast_test!(toi_and_exit: ToiAndExit @ $T, $cfg,));
            cylinder_pairs!(cast_test!(cast: Cast @ $T, $cfg,));
            cylinder_pairs!(cast_test!(cast_at_rest: Cast at rest @ $T, $cfg,));
        }
    };
}

/// The scenes of a level that is built on a grid ([`sample::Grid`]): two shapes that lie face to face, corner
/// to corner, or in one line, a path straight on, and shapes of no width, as no scene drawn anywhere has.
/// Each query has to answer them too, where a rounding says which of two ways is the nearer.
mod grid {
    mod vec3 {
        use super::super::*;
        grid_tests!(Vec3, Config::GRID);
    }
    mod transform3d {
        use super::super::*;
        grid_tests!(Transform3d, Config::GRID);
    }
    mod flat_vec3 {
        use super::super::*;
        grid_tests!(Vec3, Config::GRID_FLAT);
    }
    mod flat_transform3d {
        use super::super::*;
        grid_tests!(Transform3d, Config::GRID_FLAT);
    }
    mod turned {
        use super::super::*;
        grid_tests!(Transform3d, Config::GRID_TURNED);
    }
}
