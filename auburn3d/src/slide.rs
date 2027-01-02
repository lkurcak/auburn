//! Moving a character up to what is in its way, and on along it:
//! [`Collider::move_and_slide`](crate::collider::Collider::move_and_slide), or stopping there:
//! [`Collider::move_and_collide`](crate::collider::Collider::move_and_collide).
//!
//! `a.move_and_slide(obstacles, vel, time)` moves `a` at `vel` for `time`, as a kinematic
//! character moves: up to the first obstacle in its way, then on along it with what of `vel`
//! doesn't go into it, until the time is up. It gives a [`Slide`]: how far `a` moved, the
//! velocity it is left with, and what it hit on the way. It is auburn2d's, in 3D, by the same
//! fractions, but for creases.
//!
//! # The skin
//!
//! It keeps a thin skin between `a` and the obstacles, 1/256 as thick as `a` is big: a ball's
//! radius, a box's shortest half side, a capsule's radius, a cylinder's radius or half its length,
//! whichever is less, or for any other shape but a point and a segment, the shortest half side of
//! the box around it. `a` slides as if it were that much bigger, with rounded edges and corners,
//! so that:
//!
//! - it runs over the seams between boxes laid side by side, as a floor or a wall of tiles is,
//!   where rounding would otherwise catch it on the next box's edge;
//! - what it is within the skin of counts as touching: a character standing on a floor hits it
//!   on every step that pulls it down, however short, so [`Slide::hits`] tells whether it is on
//!   the floor.
//!
//! After each hit, it steps back along the contact's normal by 1/16 of the skin, so that
//! rounding can't leave it within the skin of the next box along. What `a` is less than 1/8 of
//! the skin beyond the skin of counts as touching too, if `vel` goes into it: `a` moves no
//! nearer, and slides on along it, whether the step would take it into the skin or is too short
//! to, as steps shorter than about 1/700 s are under gravity. So a character at rest stays where
//! it is, pressed between two walls too: a step back from one wall's skin, along that wall's
//! normal, would take it into the other's, and between walls that are nearly opposed, further in
//! on every step. That is measured along the normal of the contact that the cast finds where
//! `vel` would take `a` into the skin, which can be well ahead where `vel` goes nearly along it: a
//! character running off the end of a floor can stop touching it a little before the end. A shape
//! of no width, as a point, a segment or a box with a half size of 0 is, has no skin: it slides as
//! the casts move it, and can catch on a seam.
//!
//! Between two obstacles that face each other, `a` needs room for its skin on both sides: it goes
//! into no gap less than 2 skins wider than itself, and through any that is 2.25 skins wider or
//! more, under 1% of its size, which leaves the step back from both, and as much again.
//!
//! The skin goes by the size of `a`, but `f32` rounds positions the more the further they are from
//! the origin: two next to each other are about 1/10,000,000 of that distance apart. So for a
//! radius of 0.3, the step back is less than that from about 1000 away, and the skin about as thin
//! as it from about 8000, and for other sizes, in proportion. That far out, rounding can do what
//! the skin and the step back are there to stop. A game with a world that large counts the
//! positions it hands auburn from somewhere near the character, as from the corner of the part of
//! the world it is in.
//!
//! # Out of what it starts in
//!
//! First, `a` moves out of anything it starts within the skin of, to as far beyond the skin as
//! a hit leaves it, by the shortest way out of each in turn, as
//! [`penetrates`](crate::collider::Collider::penetrates) has it. A character placed on the
//! floor, or one that a moving obstacle pushed into, comes out first. Wedged between two
//! obstacles, it can end up in the first.
//!
//! # Sliding
//!
//! An obstacle stops `a` only if `vel` goes into it, so a character moving along a floor or away
//! from it is not stopped by it. `a` then slides on along it, at `vel` less what went into it:
//! `vel - normal * vel.dot(normal)`. Where sliding along one obstacle would take it into another
//! that it hit before, as between two steep slopes, or back against the way the move set out, as
//! up the second of two shallow ones, it slides on along the crease where the two meet, at what of
//! `vel` goes along it: down the gutter they make. Where that would take it into another that it
//! hit, or back, as into a corner, it stops. It slides at most [`Slide::MAX_HITS`] times, and
//! stops at the last hit if the time isn't up by then.
//!
//! auburn2d's stops where 3D's would take a crease, as in 2D two obstacles meet at a point.
//!
//! # Rounded bottoms on edges
//!
//! It slides along every hit, whatever its slant, as auburn2d's does. So a character with a
//! rounded bottom, as a ball or an upright capsule has, slides up onto the edge of a low step as
//! it walks into it, as onto a curb half its radius high: the edge meets the rounding at a slant
//! that faces up, by less the taller the step. Standing still with its center beyond the edge,
//! off the step, gravity slides it down off the edge, as a ball rolls off. A game that would
//! rather it stood there, or that steps up what is too tall to slide up onto, moves it by more
//! than one move: along the ground with nothing pulling it down, and down onto the ground by
//! [stopping at the first hit](#stopping-at-the-first-hit), which doesn't slide it off an edge.
//! [`Slide::hits`] gives each hit's normal, which tells a step from a slope.
//!
//! Up the edge, [`Slide::vel`] is what of `vel` goes along it: slower along the ground, and going
//! up. Up a curb half its radius high, the edge faces 30° up where it meets the rounding, and the
//! first hit leaves a quarter of the speed along the ground. So a character that keeps all of
//! `Slide::vel` slows at every such step: a capsule of radius 0.3 walking at 4.5, under a gravity
//! of 20 at 60 steps a second, rises 0.12 up a curb 0.15 high, and slides back down. One that sets
//! its own speed along the ground on each step, and keeps what goes up, goes up faster on each
//! step of the climb, as each puts that speed into the edge again: running at 9, it leaves the
//! same curb's edge going up at 6.6, and rises 1.0 above the curb. So a character that sets its
//! own speed along the ground keeps only what of `Slide::vel` goes up or down, and drops what goes
//! up while it stands, after any hit whose normal faces up, as the edge's does, though too steeply
//! to be a floor. Then it goes up that curb no higher than 0.02 above it, and loses 0.2 along the
//! ground to it:
//!
//! ```
//! use auburn3d::prelude::*;
//!
//! // A character 1.8 tall, of radius 0.3, walks along +x up a curb 0.15 high, whose edge is at
//! // x = 3.
//! let player = Capsule::new(Vec3::new(0.0, -0.6, 0.0), Vec3::new(0.0, 0.6, 0.0), 0.3);
//! let road = (Box3d::new(Vec3::new(50.0, 1.0, 50.0)), Vec3::new(0.0, -1.0, 0.0));
//! let sidewalk = (Box3d::new(Vec3::new(20.0, 0.575, 50.0)), Vec3::new(23.0, -0.425, 0.0));
//! let street = [road, sidewalk];
//! let (mut pos, mut vel, mut stands) = (Vec3::new(0.0, 0.91, 0.0), Vec3::ZERO, false);
//! let (dt, mut highest) = (1.0 / 60.0, 0.0_f32);
//! for _ in 0..60 {
//!     // Its own speed along the ground, and what of the last move's velocity goes down, or up
//!     // if it doesn't stand.
//!     vel = Vec3::new(4.5, if stands { vel.y.min(0.0) } else { vel.y }, 0.0);
//!     vel.y -= 20.0 * dt;
//!     let obstacles = street.iter().map(|(shape, at)| shape.at(at));
//!     let slide = player.at(&pos).move_and_slide(obstacles, vel, dt);
//!     pos += slide.moved;
//!     vel = slide.vel;
//!     // It stands on anything that faces up, the curb's edge too.
//!     stands = slide.hits().iter().any(|hit| hit.normal.y > 0.05);
//!     highest = highest.max(pos.y);
//! }
//! // A second later, it stands on the curb, having gone no higher than 0.02 above it, and has
//! // walked 0.2 less than 4.5.
//! let feet = |y: f32| y - 0.9;
//! assert!(stands && feet(pos.y) > 0.15 && feet(pos.y) < 0.16);
//! assert!(feet(highest) < 0.17);
//! assert!((pos.x - 4.3).abs() < 0.02);
//! ```
//!
//! # Stopping at the first hit
//!
//! [`move_and_collide`](crate::collider::Collider::move_and_collide) moves `a` as
//! `move_and_slide` does, with the same skin, out of what it starts in and up to the first
//! obstacle in its way, but stops there: it gives a [`Slide`] of one hit at most, whose `vel` is
//! what of `vel` goes along it. It is for a game's own moves, where sliding on along a hit isn't
//! what it wants: down onto the ground, so that a character stands at the edge of a ledge, and up
//! a step and down onto it. A game keeps the move only if the hit suits it, as ground that faces
//! up does.
//!
//! It stops `a` back along `vel` from the hit, as far beyond the skin as a hit of
//! `move_and_slide` leaves it, along the hit's normal: so a move straight down moves `a` only
//! down. What `a` touches already, less than 1/8 of the skin beyond the skin, stops it where it
//! is, no nearer and no further off. A [`cast`](crate::collider::Collider::cast) leaves `a`
//! touching what it hits, within the skin, and the next move first moves it out the shortest way:
//! at the edge of a ledge, outwards along the edge's slanted normal. So a character of radius 0.3,
//! with its center 0.2 past the edge, stood on it by a cast down on every step, at 60 steps a
//! second, creeps off it in 98 steps, where by `move_and_collide` it moves by nothing for a
//! minute.

use crate::Vec3;
use std::fmt;

/// How a move went: see [`Collider::move_and_slide`](crate::collider::Collider::move_and_slide)
/// and [`Collider::move_and_collide`](crate::collider::Collider::move_and_collide).
#[derive(Clone, Copy, PartialEq)]
pub struct Slide {
    /// How far the shape moved: where it ends up, less where it started.
    pub moved: Vec3,
    /// The velocity it is left with: `vel`, less what went into what it hit. A character that
    /// keeps it doesn't keep pushing into the floor or a wall: it lands, and stops at a wall or
    /// a ceiling, but moves on along them. Up the edge of a step, by a rounded bottom, it is
    /// slower along the ground, and goes up: a character that sets its own speed along the ground
    /// keeps only what of it goes up or down, and drops what goes up while it stands
    /// ([rounded bottoms on edges](crate::slide#rounded-bottoms-on-edges)).
    pub vel: Vec3,
    hits: [SlideHit; Slide::MAX_HITS],
    len: usize,
}

/// An obstacle that stopped a move: see [`Slide::hits`].
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SlideHit {
    /// Which obstacle it was: its place among the obstacles, from 0.
    pub obstacle: usize,
    /// When it hit, from the start of the move: from 0 to the move's `time`.
    pub time: f32,
    /// The contact's normal: a unit vector out of the obstacle, towards the shape.
    pub normal: Vec3,
    /// A point of the obstacle where the shape touched it, but for the skin.
    pub point: Vec3,
}

impl Slide {
    /// The most times `move_and_slide` slides. `move_and_collide` stops at its first hit.
    pub const MAX_HITS: usize = 4;

    /// A move that hasn't started, at `vel`.
    pub(crate) fn new(vel: Vec3) -> Self {
        const NONE: SlideHit = SlideHit {
            obstacle: 0,
            time: 0.0,
            normal: Vec3::ZERO,
            point: Vec3::ZERO,
        };
        Self {
            moved: Vec3::ZERO,
            vel,
            hits: [NONE; Slide::MAX_HITS],
            len: 0,
        }
    }

    /// What stopped the move, in the order it hit them: at most [`MAX_HITS`](Self::MAX_HITS),
    /// and one for `move_and_collide`, which stops there.
    ///
    /// # Examples
    ///
    /// ```
    /// use auburn3d::prelude::*;
    ///
    /// // A character falls onto a floor whose top is at y = 0.
    /// let player = Capsule::new(Vec3::new(0.0, -0.6, 0.0), Vec3::new(0.0, 0.6, 0.0), 0.3);
    /// let floor = Box3d::new(Vec3::new(10.0, 1.0, 10.0));
    /// let floor_at = Vec3::new(0.0, -1.0, 0.0);
    /// let slide = player
    ///     .at(&Vec3::new(0.0, 1.5, 0.0))
    ///     .move_and_slide([floor.at(&floor_at)], Vec3::new(0.0, -2.0, 0.0), 1.0);
    ///
    /// // It is on the floor if something below stopped it.
    /// let on_floor = slide.hits().iter().any(|hit| hit.normal.y > 0.7);
    /// assert!(on_floor);
    /// ```
    pub fn hits(&self) -> &[SlideHit] {
        &self.hits[..self.len]
    }

    /// Whether it has slid as many times as it can.
    pub(crate) fn is_full(&self) -> bool {
        self.len == Self::MAX_HITS
    }

    pub(crate) fn push(&mut self, hit: SlideHit) {
        self.hits[self.len] = hit;
        self.len += 1;
    }
}

impl fmt::Debug for Slide {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Slide")
            .field("moved", &self.moved)
            .field("vel", &self.vel)
            .field("hits", &self.hits())
            .finish()
    }
}
