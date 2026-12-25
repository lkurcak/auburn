//! The basic pairs of shapes whose types don't say which they are, as two [`Shape3d`]s or a
//! game's own enum: each query hands a pair of points, balls and boxes to itself, with colliders
//! of those shapes' own types, so that it takes their path, with their formulas alone.
//!
//! Through the other pairs' path, by their forms, with every pair's code in the loop, they took up
//! to 7 times their own types' time, as the basic pairs held in `Shape2d`s took up to 14 (#89).
//!
//! Each query does so first, by [`by_types!`], after an `if` on [`may_be`] in an inline `const`,
//! so that rustc leaves it out of the code of every pair whose types say what they are: the basic
//! pairs', which it would make a call of themselves, and segments' and capsules', which are
//! never points, balls or boxes.
//!
//! Every other pair of which either shape [can be any](either_can_be_any), each query hands to a
//! copy of itself out of line, as `collides_others`, which hands each built-in shape to its own
//! types' query again, by [`by_own_types!`]: so a `Shape3d`'s pairs, and a character's against a
//! level held in a game's enum, answer as their own types do, to the bit. By their forms, a
//! segment's and a capsule's pairs held in `Shape3d`s took up to 3.3 times their own types' time
//! at `Vec3`, and up to 1.7 under a `Transform3d`, where they take up to 1.7 and 1.1.
//!
//! The copy calls a function of each pair's own, as `collides_by_own_types` and `toi_of_types`,
//! out of line and with the colliders by value, so that it is a match on each shape and a jump.
//! With the pairs inlined into the copy, as 2D's are, the pairs' forms went through memory: a
//! box's `penetrates` against a segment took 2.4 times as long, longer than by the forms, and its
//! casts about twice.
//!
//! [`Shape3d`]: crate::shape::Shape3d

use crate::shape::Shape;

/// Whether shapes `S1` and `S2` can be two of a point, a ball and a box, without their types
/// saying so: whether each can be one, and one of them isn't known to be.
///
/// A shape that can be a box but isn't one by its type, as a [`Shape3d`] or a game's own shape,
/// can be any shape, so that it can be a point or a ball too: a point, a ball, a segment and a
/// capsule can't be a box.
///
/// [`Shape3d`]: crate::shape::Shape3d
pub(super) const fn may_be<S1: Shape, S2: Shape>() -> bool {
    const fn can_be<S: Shape>() -> bool {
        S::BASIC.0 || S::BOX.0
    }
    !(S1::BASIC.0 && S2::BASIC.0) && can_be::<S1>() && can_be::<S2>()
}

/// `return $query`, with `$a` and `$b` colliders of the shapes' own types, if they are two of a
/// point, a ball and a box, as [`may_be`] says they can be; else nothing. `$a` and `$b` name the
/// colliders, of shapes `$S1` and `$S2`, and the query takes them by those names.
macro_rules! by_types {
    ($S1:ty, $S2:ty, |$a:ident, $b:ident| $query:expr) => {
        if const { $crate::interactions::by_type::may_be::<$S1, $S2>() } {
            $crate::interactions::by_type::by_type!(
                $S1,
                $a,
                $crate::interactions::by_type::by_type!($S2, $b, return $query)
            );
        }
    };
}

/// `$then`, with `$c` a collider of its shape's own type, if its shape, `$S`, is a point, a ball
/// or a box: as it is if `$S` says so, or else as its [`primitive`](Shape::primitive) is. Nothing
/// if it is none of them.
macro_rules! by_type {
    ($S:ty, $c:ident, $then:expr) => {
        if const { <$S as $crate::shape::Shape>::BASIC.0 } {
            $then
        } else {
            match $c.shape.primitive() {
                $crate::shape::Primitive::Point => {
                    let $c =
                        &$crate::collider::Collider::new(&$crate::shape::Point, $c.transformation);
                    $then
                }
                $crate::shape::Primitive::Ball(ball) => {
                    let $c = &$crate::collider::Collider::new(ball, $c.transformation);
                    $then
                }
                $crate::shape::Primitive::Box3d(b) => {
                    let $c = &$crate::collider::Collider::new(b, $c.transformation);
                    $then
                }
                _ => {}
            }
        }
    };
}

/// Whether shape `S` can be any shape, as a [`Shape3d`] or a game's own shape can: whether it can
/// be both a box and a segment, as no built-in shape's type can.
///
/// [`Shape3d`]: crate::shape::Shape3d
pub(super) const fn can_be_any<S: Shape>() -> bool {
    S::BOX.0 && S::SEGMENT.0
}

/// Whether either of shapes `S1` and `S2` can be any shape, as a [`Shape3d`] can: each query hands
/// such a pair out of line, after an `if` on this in an inline `const`, but for what it takes
/// first, as the module's docs say.
///
/// [`Shape3d`]: crate::shape::Shape3d
pub(super) const fn either_can_be_any<S1: Shape, S2: Shape>() -> bool {
    can_be_any::<S1>() || can_be_any::<S2>()
}

/// `return $query`, with `$a` and `$b` colliders of the shapes' own types, if each is a built-in
/// shape: as it is if its type says so, or else as its [`primitive`](Shape::primitive) is.
/// Nothing if either is none of them, as a game's own shape.
macro_rules! by_own_types {
    ($S1:ty, $S2:ty, |$a:ident, $b:ident| $query:expr) => {
        $crate::interactions::by_type::by_own_type!(
            $S1,
            $a,
            $crate::interactions::by_type::by_own_type!($S2, $b, return $query)
        );
    };
}

/// `$then`, with `$c` a collider of its shape's own type, if its shape, `$S`, is a built-in shape:
/// as it is if `$S` can't be any shape, or else as its [`primitive`](Shape::primitive) is. Nothing
/// if it is none of them.
macro_rules! by_own_type {
    ($S:ty, $c:ident, $then:expr) => {
        if const { !$crate::interactions::by_type::can_be_any::<$S>() } {
            $then
        } else {
            match $c.shape.primitive() {
                $crate::shape::Primitive::Point => {
                    let $c =
                        &$crate::collider::Collider::new(&$crate::shape::Point, $c.transformation);
                    $then
                }
                $crate::shape::Primitive::Ball(ball) => {
                    let $c = &$crate::collider::Collider::new(ball, $c.transformation);
                    $then
                }
                $crate::shape::Primitive::Box3d(b) => {
                    let $c = &$crate::collider::Collider::new(b, $c.transformation);
                    $then
                }
                $crate::shape::Primitive::Segment(segment) => {
                    let $c = &$crate::collider::Collider::new(segment, $c.transformation);
                    $then
                }
                $crate::shape::Primitive::Capsule(capsule) => {
                    let $c = &$crate::collider::Collider::new(capsule, $c.transformation);
                    $then
                }
                $crate::shape::Primitive::Poly3d(poly) => {
                    let $c = &$crate::collider::Collider::new(poly, $c.transformation);
                    $then
                }
                _ => {}
            }
        }
    };
}

pub(crate) use {by_own_type, by_own_types, by_type, by_types};
