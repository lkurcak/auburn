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
//! for every pair under every transformation takes 2D's suite about 11 minutes and 17 GB to
//! build.

mod check;
mod sample;
mod truth;

use auburn2d::prelude::*;
use check::{Kind, Report, Slack};
use sample::{Config, Hitbox, Hull, Pill, Round};

const STATIC_CASES: usize = 1000;
const CAST_CASES: usize = 300;
const FAR_CASES: usize = 100;
const DEEP_CASES: usize = 100;
const MOVE_CASES: usize = 100;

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
            Point-Point, Point-Ball, Point-Box2d, Point-Poly2d, Point-Segment, Point-Capsule,
            Point-Shape2d, Ball-Point, Ball-Ball, Ball-Box2d, Ball-Poly2d, Ball-Segment,
            Ball-Capsule, Ball-Shape2d, Box2d-Point, Box2d-Ball, Box2d-Box2d, Box2d-Poly2d,
            Box2d-Segment, Box2d-Capsule, Box2d-Shape2d, Poly2d-Point, Poly2d-Ball, Poly2d-Box2d,
            Poly2d-Poly2d, Poly2d-Segment, Poly2d-Capsule, Poly2d-Shape2d, Segment-Point,
            Segment-Ball, Segment-Box2d, Segment-Poly2d, Segment-Segment, Segment-Capsule,
            Segment-Shape2d, Capsule-Point, Capsule-Ball, Capsule-Box2d, Capsule-Poly2d,
            Capsule-Segment, Capsule-Capsule, Capsule-Shape2d, Shape2d-Point, Shape2d-Ball,
            Shape2d-Box2d, Shape2d-Poly2d, Shape2d-Segment, Shape2d-Capsule, Shape2d-Shape2d
        ]);
    };
}

/// The tests of the cast `Kind`: every pair, under every transformation and some mixes of them.
macro_rules! cast_tests {
    ($kind:ident) => {
        every_pair!(cast_test!(vec2: $kind @ Vec2, Config::BASE,));
        every_pair!(cast_test!(vec2_tiny: $kind @ Vec2, Config::TINY,));
        every_pair!(cast_test!(vec2_huge: $kind @ Vec2, Config::HUGE,));
        every_pair!(cast_test!(vec2_far: $kind @ Vec2, Config::FAR,));
        every_pair!(cast_test!(scale_translate2d: $kind @ ScaleTranslate2d, Config::BASE,));
        every_pair!(cast_test!(
            scale_translate2d_mirrored: $kind @ ScaleTranslate2d, Config::MIRRORED,
        ));
        every_pair!(cast_test!(
            transform2d_axis_aligned: $kind @ Transform2d, Config::AXIS_ALIGNED,
        ));
        every_pair!(cast_test!(transform2d_rigid: $kind @ Transform2d, Config::RIGID,));
        every_pair!(cast_test!(transform2d: $kind @ Transform2d, Config::BASE,));
        every_pair!(cast_test!(transform2d_mirrored: $kind @ Transform2d, Config::MIRRORED,));
        every_pair!(cast_test!(transform2d_tiny: $kind @ Transform2d, Config::TINY,));
        every_pair!(cast_test!(transform2d_huge: $kind @ Transform2d, Config::HUGE,));
        every_pair!(cast_test!(transform2d_far: $kind @ Transform2d, Config::FAR,));
        every_pair!(cast_test!(vec2_slow: $kind @ Vec2, Config::SLOW,));
        every_pair!(cast_test!(vec2_fast: $kind @ Vec2, Config::FAST,));
        every_pair!(cast_test!(transform2d_slow: $kind @ Transform2d, Config::SLOW,));
        every_pair!(cast_test!(transform2d_fast: $kind @ Transform2d, Config::FAST,));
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
        every_pair!(cast_test!(vec2_and_transform2d: $kind @ (Vec2, Transform2d), Config::BASE,));
        every_pair!(cast_test!(
            transform2d_and_scale_translate2d: $kind @ (Transform2d, ScaleTranslate2d),
            Config::MIRRORED,
        ));
        every_pair!(cast_test!(
            scale_translate2d_and_vec2: $kind @ (ScaleTranslate2d, Vec2), Config::MIRRORED,
        ));
        every_pair!(cast_test!(
            #[cfg(feature = "bevy")]
            bevy_transform_and_transform2d: $kind @ (bevy::prelude::Transform, Transform2d),
            Config::MIRRORED,
        ));
        every_pair!(cast_test!(vec2_at_rest: $kind at rest @ Vec2, Config::BASE,));
        every_pair!(cast_test!(transform2d_at_rest: $kind at rest @ Transform2d, Config::RIGID,));
        every_pair!(cast_test!(
            vec2_and_transform2d_at_rest: $kind at rest @ (Vec2, Transform2d), Config::BASE,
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
            Round-Point, Round-Ball, Round-Box2d, Round-Poly2d, Round-Segment, Round-Capsule,
            Round-Shape2d, Round-Round, Round-Pill, Pill-Point, Pill-Ball, Pill-Box2d, Pill-Poly2d,
            Pill-Segment, Pill-Capsule, Pill-Shape2d, Pill-Round, Pill-Pill
        ]);
    };
}

/// `own_cast_tests!(Kind, pairs)` checks the cast `Kind` on the pairs that `pairs!` lists, of
/// [`own_pairs`], under fewer transformations than [`cast_tests`]: the support functions' cast is
/// the same for every pair, and the other pairs' tests take it under the rest.
macro_rules! own_cast_tests {
    ($kind:ident, $pairs:ident $(, #[$attr:meta])*) => {
        $pairs!(cast_test!($(#[$attr])* own_vec2: $kind @ Vec2, Config::BASE,));
        $pairs!(cast_test!($(#[$attr])* own_transform2d: $kind @ Transform2d, Config::BASE,));
        $pairs!(cast_test!($(#[$attr])* own_transform2d_tiny: $kind @ Transform2d, Config::TINY,));
        $pairs!(cast_test!($(#[$attr])* own_transform2d_huge: $kind @ Transform2d, Config::HUGE,));
        $pairs!(cast_test!($(#[$attr])* own_transform2d_far: $kind @ Transform2d, Config::FAR,));
        $pairs!(cast_test!($(#[$attr])* own_transform2d_slow: $kind @ Transform2d, Config::SLOW,));
        $pairs!(cast_test!($(#[$attr])* own_transform2d_fast: $kind @ Transform2d, Config::FAST,));
        $pairs!(cast_test!($(#[$attr])* own_vec2_at_rest: $kind at rest @ Vec2, Config::BASE,));
        $pairs!(cast_test!(
            $(#[$attr])* own_transform2d_at_rest: $kind at rest @ Transform2d, Config::RIGID,
        ));
    };
}

/// `held_pairs!(test!(args,))` is `test!(args, [A-B, ...])` with a game's own enum of a `Shape2d`
/// and a polygon, [`Hitbox`], as `a` against every shape the checks sample and itself, and as `b`
/// against each: its queries take each shape it holds by that shape's own type, a polygon too.
macro_rules! held_pairs {
    ($test:ident!($($args:tt)*)) => {
        $test!($($args)* [
            Hitbox-Point, Hitbox-Ball, Hitbox-Box2d, Hitbox-Poly2d, Hitbox-Segment, Hitbox-Capsule,
            Hitbox-Shape2d, Hitbox-Hitbox, Point-Hitbox, Ball-Hitbox, Box2d-Hitbox, Poly2d-Hitbox,
            Segment-Hitbox, Capsule-Hitbox, Shape2d-Hitbox
        ]);
    };
}

/// `held_static_pairs!(test!(args,))` is [`held_pairs`] with [`Hitbox`] as `a` alone, as
/// `collides` and `penetrates` are checked both ways, and a game's own ball, [`Round`], which the
/// enum hands to neither shape's own type, both ways: the casts take the same hand-off.
macro_rules! held_static_pairs {
    ($test:ident!($($args:tt)*)) => {
        $test!($($args)* [
            Hitbox-Point, Hitbox-Ball, Hitbox-Box2d, Hitbox-Poly2d, Hitbox-Segment, Hitbox-Capsule,
            Hitbox-Shape2d, Hitbox-Hitbox, Hitbox-Round
        ]);
    };
}

/// `held_tests!(check)` checks `check` on [`held_static_pairs`], and `held_tests!(cast Kind)` the
/// cast `Kind` on [`held_pairs`], under fewer transformations than the other pairs: the enum hands
/// each shape on as it is, whatever the transformation, to its own type's path, which the other
/// pairs' tests take under the rest. Each test of a pair under a transformation is the pair's code
/// compiled again (`CLAUDE.md`, Tests).
macro_rules! held_tests {
    ($check:ident) => {
        held_static_pairs!(static_test!(held_vec2: $check @ Vec2, Config::BASE,));
        held_static_pairs!(static_test!(held_transform2d: $check @ Transform2d, Config::BASE,));
    };
    (cast $kind:ident) => {
        held_pairs!(cast_test!(held_vec2: $kind @ Vec2, Config::BASE,));
        held_pairs!(cast_test!(held_transform2d: $kind @ Transform2d, Config::BASE,));
        held_pairs!(cast_test!(
            held_transform2d_at_rest: $kind at rest @ Transform2d, Config::RIGID,
        ));
    };
}

/// `collides_pairs!(test!(args,))` is `test!(args, [A-B, ...])` with every pair of the shapes
/// the checks sample, one way round, as `collides` is checked both ways.
macro_rules! collides_pairs {
    ($test:ident!($($args:tt)*)) => {
        $test!($($args)* [
            Point-Point, Point-Ball, Point-Box2d, Point-Poly2d, Point-Segment, Point-Capsule,
            Point-Shape2d, Ball-Ball, Ball-Box2d, Ball-Poly2d, Ball-Segment, Ball-Capsule,
            Ball-Shape2d, Box2d-Box2d, Box2d-Poly2d, Box2d-Segment, Box2d-Capsule, Box2d-Shape2d,
            Poly2d-Poly2d, Poly2d-Segment, Poly2d-Capsule, Poly2d-Shape2d, Segment-Segment,
            Segment-Capsule, Segment-Shape2d, Capsule-Capsule, Capsule-Shape2d, Shape2d-Shape2d
        ]);
    };
}

/// `penetrates_pairs!(test!(args,))` is `test!(args, [A-B, ...])` with the pairs of
/// [`collides_pairs`] but two points, and a point and a segment, which meet only where one's path
/// crosses the other, with no depth to check. `penetrates` is checked both ways too.
macro_rules! penetrates_pairs {
    ($test:ident!($($args:tt)*)) => {
        $test!($($args)* [
            Point-Ball, Point-Box2d, Point-Poly2d, Point-Capsule, Point-Shape2d, Ball-Ball,
            Ball-Box2d, Ball-Poly2d, Ball-Segment, Ball-Capsule, Ball-Shape2d, Box2d-Box2d,
            Box2d-Poly2d, Box2d-Segment, Box2d-Capsule, Box2d-Shape2d, Poly2d-Poly2d,
            Poly2d-Segment, Poly2d-Capsule, Poly2d-Shape2d, Segment-Segment, Segment-Capsule,
            Segment-Shape2d, Capsule-Capsule, Capsule-Shape2d, Shape2d-Shape2d
        ]);
    };
}

mod collides {
    use super::*;
    held_tests!(collides);
    own_pairs!(static_test!(own_vec2: collides @ Vec2, Config::BASE,));
    own_pairs!(static_test!(own_transform2d: collides @ Transform2d, Config::BASE,));
    own_pairs!(static_test!(own_transform2d_far: collides @ Transform2d, Config::FAR,));
    collides_pairs!(static_test!(vec2: collides @ Vec2, Config::BASE,));
    collides_pairs!(static_test!(scale_translate2d: collides @ ScaleTranslate2d, Config::BASE,));
    collides_pairs!(
        static_test!(scale_translate2d_mirrored: collides @ ScaleTranslate2d, Config::MIRRORED,)
    );
    collides_pairs!(static_test!(transform2d: collides @ Transform2d, Config::BASE,));
    collides_pairs!(static_test!(transform2d_mirrored: collides @ Transform2d, Config::MIRRORED,));
    collides_pairs!(static_test!(transform2d_tiny: collides @ Transform2d, Config::TINY,));
    collides_pairs!(static_test!(transform2d_huge: collides @ Transform2d, Config::HUGE,));
    collides_pairs!(static_test!(vec2_far: collides @ Vec2, Config::FAR,));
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
    held_tests!(penetrates);
    own_pairs!(static_test!(own_vec2: penetrates @ Vec2, Config::BASE,));
    own_pairs!(static_test!(own_transform2d: penetrates @ Transform2d, Config::BASE,));
    own_pairs!(static_test!(own_transform2d_far: penetrates @ Transform2d, Config::FAR,));
    penetrates_pairs!(static_test!(vec2: penetrates @ Vec2, Config::BASE,));
    penetrates_pairs!(
        static_test!(scale_translate2d: penetrates @ ScaleTranslate2d, Config::BASE,)
    );
    penetrates_pairs!(
        static_test!(scale_translate2d_mirrored: penetrates @ ScaleTranslate2d, Config::MIRRORED,)
    );
    penetrates_pairs!(static_test!(transform2d: penetrates @ Transform2d, Config::BASE,));
    penetrates_pairs!(
        static_test!(transform2d_mirrored: penetrates @ Transform2d, Config::MIRRORED,)
    );
    penetrates_pairs!(static_test!(transform2d_tiny: penetrates @ Transform2d, Config::TINY,));
    penetrates_pairs!(static_test!(transform2d_huge: penetrates @ Transform2d, Config::HUGE,));
    penetrates_pairs!(static_test!(vec2_far: penetrates @ Vec2, Config::FAR,));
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
    held_tests!(cast Toi);
}

mod toi_and_exit {
    use super::*;
    cast_tests!(ToiAndExit);
    own_cast_tests!(ToiAndExit, own_pairs);
    held_tests!(cast ToiAndExit);
}

mod cast {
    use super::*;
    cast_tests!(Cast);
    own_cast_tests!(Cast, own_pairs);
    held_tests!(cast Cast);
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
/// and a segment, or two points, which meet only where one's path crosses the other, so that no
/// path through goes deeper than a rounding.
macro_rules! far_pairs {
    ($test:ident!($($args:tt)*)) => {
        $test!($($args)* [
            Point-Ball, Point-Box2d, Point-Poly2d, Point-Capsule, Point-Shape2d, Ball-Point,
            Ball-Ball, Ball-Box2d, Ball-Poly2d, Ball-Segment, Ball-Capsule, Ball-Shape2d,
            Box2d-Point, Box2d-Ball, Box2d-Box2d, Box2d-Poly2d, Box2d-Segment, Box2d-Capsule,
            Box2d-Shape2d, Poly2d-Point, Poly2d-Ball, Poly2d-Box2d, Poly2d-Poly2d, Poly2d-Segment,
            Poly2d-Capsule, Poly2d-Shape2d, Segment-Ball, Segment-Box2d, Segment-Poly2d,
            Segment-Segment, Segment-Capsule, Segment-Shape2d, Capsule-Point, Capsule-Ball,
            Capsule-Box2d, Capsule-Poly2d, Capsule-Segment, Capsule-Capsule, Capsule-Shape2d,
            Shape2d-Point, Shape2d-Ball, Shape2d-Box2d, Shape2d-Poly2d, Shape2d-Segment,
            Shape2d-Capsule, Shape2d-Shape2d
        ]);
    };
}

mod far {
    use super::*;
    far_pairs!(far_test!(vec2 @ Vec2, Config::BASE, Slack::EXACT,));
    far_pairs!(far_test!(transform2d @ Transform2d, Config::BASE, Slack::EXACT,));
    own_pairs!(far_test!(own_vec2 @ Vec2, Config::BASE, Slack::EXACT,));
    own_pairs!(far_test!(own_transform2d @ Transform2d, Config::BASE, Slack::EXACT,));
    far_pairs!(far_test!(
        #[cfg(feature = "bevy")]
        bevy_transform_uneven @ bevy::prelude::Transform, Config::UNEVEN, Slack::EXACT,
    ));
    held_pairs!(far_test!(held_vec2 @ Vec2, Config::BASE, Slack::EXACT,));
    held_pairs!(far_test!(held_transform2d @ Transform2d, Config::BASE, Slack::EXACT,));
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
    own_pairs!(deep_test!(own_vec2: deep @ Vec2, Config::BASE,));
    own_pairs!(deep_test!(own_transform2d: deep @ Transform2d, Config::BASE,));
    own_pairs!(deep_test!(own_transform2d_tiny: deep @ Transform2d, Config::TINY,));
    own_pairs!(deep_test!(own_transform2d_huge: deep @ Transform2d, Config::HUGE,));
    own_pairs!(deep_test!(own_transform2d_far: deep @ Transform2d, Config::FAR,));
    // A ball and a capsule are curved as a game's own shapes are where they are stretched.
    deep_test!(
        #[cfg(feature = "bevy")]
        bevy_transform_uneven: deep @ bevy::prelude::Transform, Config::UNEVEN,
        [
            Ball-Point, Ball-Ball, Ball-Box2d, Ball-Segment, Ball-Capsule, Ball-Poly2d,
            Capsule-Point, Capsule-Ball, Capsule-Box2d, Capsule-Segment, Capsule-Capsule,
            Capsule-Poly2d
        ]
    );
}

/// `rounded_pairs!(test!(args,))` is `test!(args, [A-B, ...])` with every ordered pair of which a ball or a
/// capsule is one, so that they are in each other by a radius where their cores only touch.
macro_rules! rounded_pairs {
    ($test:ident!($($args:tt)*)) => {
        $test!($($args)* [
            Ball-Point, Ball-Ball, Ball-Box2d, Ball-Segment, Ball-Capsule, Ball-Poly2d,
            Ball-Shape2d, Capsule-Point, Capsule-Ball, Capsule-Box2d, Capsule-Segment,
            Capsule-Capsule, Capsule-Poly2d, Capsule-Shape2d, Point-Ball, Point-Capsule, Box2d-Ball,
            Box2d-Capsule, Segment-Ball, Segment-Capsule, Poly2d-Ball, Poly2d-Capsule, Shape2d-Ball,
            Shape2d-Capsule
        ]);
    };
}

mod joined {
    use super::*;
    rounded_pairs!(deep_test!(vec2: joined @ Vec2, Config::BASE,));
    rounded_pairs!(deep_test!(transform2d: joined @ Transform2d, Config::BASE,));
    rounded_pairs!(deep_test!(transform2d_mirrored: joined @ Transform2d, Config::MIRRORED,));
    rounded_pairs!(deep_test!(transform2d_tiny: joined @ Transform2d, Config::TINY,));
    rounded_pairs!(deep_test!(transform2d_huge: joined @ Transform2d, Config::HUGE,));
    rounded_pairs!(deep_test!(transform2d_far: joined @ Transform2d, Config::FAR,));
    rounded_pairs!(deep_test!(
        #[cfg(feature = "bevy")]
        bevy_transform_uneven: joined @ bevy::prelude::Transform, Config::UNEVEN,
    ));
    own_pairs!(deep_test!(own_vec2: joined @ Vec2, Config::BASE,));
    own_pairs!(deep_test!(own_transform2d: joined @ Transform2d, Config::BASE,));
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
/// each, and against a segment, and with [`Hitbox`], for the shapes that an enum holds.
macro_rules! moving_pairs {
    ($test:ident!($($args:tt)*)) => {
        $test!($($args)* [
            Ball-Ball, Ball-Box2d, Ball-Poly2d, Ball-Segment, Ball-Capsule, Ball-Round, Ball-Pill,
            Box2d-Ball, Box2d-Box2d, Box2d-Poly2d, Box2d-Segment, Box2d-Capsule, Box2d-Round,
            Poly2d-Ball, Poly2d-Box2d, Poly2d-Poly2d, Poly2d-Segment, Poly2d-Capsule, Poly2d-Round,
            Capsule-Ball, Capsule-Box2d, Capsule-Poly2d, Capsule-Segment, Capsule-Capsule,
            Capsule-Round, Round-Ball, Round-Box2d, Round-Poly2d, Round-Segment, Round-Capsule,
            Round-Round, Pill-Ball, Pill-Box2d, Pill-Poly2d, Pill-Segment, Pill-Capsule, Pill-Round,
            Hitbox-Hitbox
        ]);
    };
}

mod moves {
    use super::*;
    moving_pairs!(moves_test!(vec2: moves @ Vec2, Config::BASE,));
    moving_pairs!(moves_test!(vec2_10_times: moves @ Vec2, Config::TIMES_10,));
    moving_pairs!(moves_test!(vec2_100_times: moves @ Vec2, Config::TIMES_100,));
    moving_pairs!(moves_test!(transform2d: moves @ Transform2d, Config::BASE,));
    moving_pairs!(moves_test!(transform2d_10_times: moves @ Transform2d, Config::TIMES_10,));
    moving_pairs!(moves_test!(transform2d_100_times: moves @ Transform2d, Config::TIMES_100,));
}

/// `hull_pairs!(test!(args,))` is `test!(args, [A-B, ...])` with a game's own polygon, [`Hull`], against
/// a point and a segment, each way round: the set of the moves that put one onto the other has as few
/// corners as they do, and where they only touch, the way out is a side's, which no support function
/// says.
macro_rules! hull_pairs {
    ($test:ident!($($args:tt)*)) => {
        $test!($($args)* [Hull-Point, Hull-Segment, Point-Hull, Segment-Hull]);
    };
}

mod touching {
    use super::*;
    far_pairs!(moves_test!(vec2: touching @ Vec2, Config::BASE,));
    far_pairs!(moves_test!(vec2_10_times: touching @ Vec2, Config::TIMES_10,));
    far_pairs!(moves_test!(transform2d: touching @ Transform2d, Config::BASE,));
    far_pairs!(moves_test!(transform2d_10_times: touching @ Transform2d, Config::TIMES_10,));
    own_pairs!(moves_test!(own_vec2: touching @ Vec2, Config::BASE,));
    own_pairs!(moves_test!(own_vec2_10_times: touching @ Vec2, Config::TIMES_10,));
    own_pairs!(moves_test!(own_transform2d: touching @ Transform2d, Config::BASE,));
    own_pairs!(moves_test!(own_transform2d_10_times: touching @ Transform2d, Config::TIMES_10,));
    hull_pairs!(moves_test!(hull_vec2: touching @ Vec2, Config::BASE,));
    hull_pairs!(moves_test!(hull_transform2d: touching @ Transform2d, Config::BASE,));
    hull_pairs!(moves_test!(hull_transform2d_10_times: touching @ Transform2d, Config::TIMES_10,));
    // Moves out of a polygon, and a polygon's, go through the support functions, stretched or not.
    moves_test!(
        #[cfg(feature = "bevy")]
        bevy_transform_uneven: touching @ bevy::prelude::Transform, Config::UNEVEN,
        [Point-Poly2d, Segment-Poly2d, Poly2d-Point, Poly2d-Segment]
    );
    hull_pairs!(moves_test!(
        #[cfg(feature = "bevy")]
        hull_bevy_transform_uneven: touching @ bevy::prelude::Transform, Config::UNEVEN,
    ));
}

mod cornered {
    use super::*;
    far_pairs!(moves_test!(vec2: cornered @ Vec2, Config::BASE,));
    far_pairs!(moves_test!(vec2_10_times: cornered @ Vec2, Config::TIMES_10,));
    far_pairs!(moves_test!(transform2d: cornered @ Transform2d, Config::BASE,));
    far_pairs!(moves_test!(transform2d_10_times: cornered @ Transform2d, Config::TIMES_10,));
    own_pairs!(moves_test!(own_vec2: cornered @ Vec2, Config::BASE,));
    own_pairs!(moves_test!(own_vec2_10_times: cornered @ Vec2, Config::TIMES_10,));
    own_pairs!(moves_test!(own_transform2d: cornered @ Transform2d, Config::BASE,));
    own_pairs!(moves_test!(own_transform2d_10_times: cornered @ Transform2d, Config::TIMES_10,));
    hull_pairs!(moves_test!(hull_vec2: cornered @ Vec2, Config::BASE,));
    hull_pairs!(moves_test!(hull_transform2d: cornered @ Transform2d, Config::BASE,));
    hull_pairs!(moves_test!(hull_transform2d_10_times: cornered @ Transform2d, Config::TIMES_10,));
    // Moves out of a polygon, and a polygon's, go through the support functions, stretched or not.
    moves_test!(
        #[cfg(feature = "bevy")]
        bevy_transform_uneven: cornered @ bevy::prelude::Transform, Config::UNEVEN,
        [Point-Poly2d, Segment-Poly2d, Poly2d-Point, Poly2d-Segment]
    );
    hull_pairs!(moves_test!(
        #[cfg(feature = "bevy")]
        hull_bevy_transform_uneven: cornered @ bevy::prelude::Transform, Config::UNEVEN,
    ));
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
            report.push(check::bounding_box::<Box2d, $T>(&$cfg, n));
            report.push(check::bounding_box::<Poly2d, $T>(&$cfg, n));
            report.push(check::bounding_box::<Segment, $T>(&$cfg, n));
            report.push(check::bounding_box::<Capsule, $T>(&$cfg, n));
            report.push(check::bounding_box::<Shape2d, $T>(&$cfg, n));
            report.push(check::bounding_box::<Hitbox, $T>(&$cfg, n));
            report.finish();
        }
    };
}

mod bounding_box {
    use super::*;
    bounding_box_test!(vec2 @ Vec2, Config::BASE);
    bounding_box_test!(vec2_tiny @ Vec2, Config::TINY);
    bounding_box_test!(vec2_huge @ Vec2, Config::HUGE);
    bounding_box_test!(vec2_far @ Vec2, Config::FAR);
    bounding_box_test!(scale_translate2d @ ScaleTranslate2d, Config::BASE);
    bounding_box_test!(scale_translate2d_mirrored @ ScaleTranslate2d, Config::MIRRORED);
    bounding_box_test!(transform2d_axis_aligned @ Transform2d, Config::AXIS_ALIGNED);
    bounding_box_test!(transform2d @ Transform2d, Config::BASE);
    bounding_box_test!(transform2d_mirrored @ Transform2d, Config::MIRRORED);
    bounding_box_test!(transform2d_tiny @ Transform2d, Config::TINY);
    bounding_box_test!(transform2d_huge @ Transform2d, Config::HUGE);
    bounding_box_test!(transform2d_far @ Transform2d, Config::FAR);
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
        far_pairs!(far_test!(far @ $T, $cfg, Slack::FLAT,));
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
        }
        mod held {
            use super::*;
            held_static_pairs!(static_test!(collides: collides @ $T, $cfg,));
            held_static_pairs!(static_test!(penetrates: penetrates @ $T, $cfg,));
            held_pairs!(cast_test!(toi: Toi @ $T, $cfg,));
            held_pairs!(cast_test!(toi_and_exit: ToiAndExit @ $T, $cfg,));
            held_pairs!(cast_test!(cast: Cast @ $T, $cfg,));
            held_pairs!(cast_test!(cast_at_rest: Cast at rest @ $T, $cfg,));
            held_pairs!(far_test!(far @ $T, $cfg, Slack::FLAT,));
        }
    };
}

/// The scenes of a level that is built on a grid ([`sample::Grid`]): two shapes that lie side to side, corner
/// to corner, or in one line, a path straight on, and shapes of no width, as no scene drawn anywhere has.
/// Each query has to answer them too, where a rounding says which of two ways is the nearer.
mod grid {
    mod vec2 {
        use super::super::*;
        grid_tests!(Vec2, Config::GRID);
    }
    mod transform2d {
        use super::super::*;
        grid_tests!(Transform2d, Config::GRID);
    }
    mod flat_vec2 {
        use super::super::*;
        grid_tests!(Vec2, Config::GRID_FLAT);
    }
    mod flat_transform2d {
        use super::super::*;
        grid_tests!(Transform2d, Config::GRID_FLAT);
    }
    mod turned {
        use super::super::*;
        grid_tests!(Transform2d, Config::GRID_TURNED);
    }
}
