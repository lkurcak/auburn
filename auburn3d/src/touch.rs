//! Where two shapes that overlap touch, all of it and not one point: what holds a body up.
//!
//! [`penetrates`](Collider::penetrates) parts two shapes by one move, and a
//! [`cast`](Collider::cast) gives one point where they touch. A body that lies on another rests on
//! more than that: by one point, it tips about it, and the point jumps from end to end as it does.
//! [`each_touch`](Collider::each_touch) gives each place that bears instead, as a [`Touch`]: the
//! corners of what a box and a floor have in common, both ends of a capsule that lies on it, and
//! the one point below a ball. A game's rigid bodies take a contact of each, by
//! [`Contact::from_touch`](crate::dynamics::Contact::from_touch).
//!
//! ```
//! use auburn3d::prelude::*;
//!
//! // A crate 2 wide stands on a table 3 wide, 0.01 into it, and over its edge by half.
//! let crate_box = Box3d::cube(1.0);
//! let crate_at = Vec3::new(1.5, 0.99, 0.0);
//! let table = Box3d::new(Vec3::new(1.5, 0.5, 1.5));
//! let table_at = Vec3::new(0.0, -0.5, 0.0);
//!
//! let mut touches = Vec::new();
//! crate_box.at(&crate_at).each_touch(&table.at(&table_at), 0.0, |touch| touches.push(touch));
//!
//! // It stands on what is over the table: two of its own corners, and two places on the table's
//! // edge, below its middle.
//! assert_eq!(touches.len(), 4);
//! for touch in &touches {
//!     assert_eq!(touch.normal, Vec3::Y);
//!     assert!((touch.depth - 0.01).abs() < 1e-5);
//!     assert!((touch.point.x - 0.5).abs() < 1e-5 || (touch.point.x - 1.5).abs() < 1e-5);
//!     assert!((touch.point.z.abs() - 1.0).abs() < 1e-5 && touch.point.y.abs() < 1e-5);
//! }
//! ```
//!
//! # Near
//!
//! It gives the places that are no more than `near` from touching too, with a depth below 0: how far
//! apart they are. A body that rocks touches at one edge and then at the other, and one that lands
//! reaches the floor within a step, so a game that solves for the step ahead asks for what is as
//! near as a body moves in a step or so. With a `near` of 0, only what touches now counts, as in
//! [`collides`](Collider::collides), but for a rounding. With `f32::INFINITY`, all do.
//!
//! # Which places, and which way out
//!
//! - Two boxes or polyhedra touch across one normal, the shortest way out, as `penetrates` has it, or
//!   apart, the way between their nearest points. Seen along it, they have a convex area in common,
//!   and its corners are the places: a corner of either over the other, and where an edge of each
//!   cross. Each has the depth of the two there, so one that is tilted is deeper at one side.
//! - A capsule or a segment touches along its length: at both ends of the part of it that is near
//!   enough, and where it is the deepest, if that is between them. Two of them touch where an end of
//!   either is beside the other, and where they are the nearest, if that is deeper. Each place is a
//!   ball's of those that a capsule is made of, with that ball's own way out: so a capsule over an
//!   edge has one normal at its one end and another at the other. A ball whose center is in a box or a
//!   polyhedron, or whose own way out of it is more than 60° off the whole capsule's, takes the whole's.
//!   So does an end that meets another capsule's segment, as where two links hang from one point.
//! - A ball or a point touches at one place. So does a [`Cylinder3d`](crate::prelude::Cylinder3d), even
//!   where it lies along its side or stands on its end, which one place doesn't hold up, a shape of
//!   the game's own, one that bevy's `Transform` stretches unevenly, but for a box or a segment, a
//!   [`Poly3d`] that is flat, and any shape under a transformation of the game's own that has no
//!   [`rotation_and_scale`](crate::transformation::Transformation3d::rotation_and_scale): auburn knows
//!   no faces of theirs.
//!
//! But for a rounding, the deepest is as deep as `penetrates` parts them by, and there is one at
//! least, if they are `near` enough. As the shapes move, the places move with them. One comes or goes
//! where it is `near` away, where two become one, and where the shortest way out turns from one face
//! to another.
//!
//! The places come in no order that a game can count on, and no two calls say which is which. So a
//! game that starts a contact from [what the last step's pushed](crate::dynamics::Contact::start)
//! keeps the last step's places of each pair, and takes the nearest.
//!
//! # A floor of tiles
//!
//! A pair is all that a query sees, and not that a tile's side is hidden by the next one's. A crate
//! that slides on from tile to tile comes near the next one's side first, or a hair into it once it has
//! sunk as much into the floor, and the shortest way out of that is back: contacts of those places stop
//! it at a seam. So a game leaves out the places whose normal points out of a hidden side, as one whose
//! `normal.y` is less than 0.7 on a level floor, or makes the floor of one shape. One that leans out over
//! a hidden side has all its places left out so, though its corners bear still: each is a
//! [`Point`](crate::shape::Point), whose touch of the tile it is over says where.
//!
//! [`Poly3d`]: crate::shape::Poly3d

use crate::Vec3;
#[cfg(doc)]
use crate::collider::Collider;

/// A place where two shapes touch, or nearly: see [`Collider::each_touch`].
#[derive(Clone, Copy, Debug, PartialEq)]
#[non_exhaustive]
pub struct Touch {
    /// Where, on the other shape's surface, in world space.
    pub point: Vec3,
    /// The way out of the other shape there, towards the one asked: a unit vector.
    pub normal: Vec3,
    /// How far in the shape is there, along the normal. Below 0, it is apart, by as much.
    pub depth: f32,
}
