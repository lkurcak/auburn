//! Moving a character up to what is in its way, and on along it:
//! [`Collider::move_and_slide`](crate::collider::Collider::move_and_slide).
//!
//! `a.move_and_slide(obstacles, vel, time)` moves `a` at `vel` for `time`, as a kinematic
//! character moves: up to the first obstacle in its way, then on along it with what of `vel`
//! doesn't go into it, until the time is up. It gives a [`Slide`]: how far `a` moved, the
//! velocity it is left with, and what it hit on the way.
//!
//! # The skin
//!
//! It keeps a thin skin between `a` and the obstacles, 1/256 as thick as `a` is big: a ball's
//! radius, a box's shorter half side, or for any other shape, the shorter half side of the box
//! around it. `a` slides as if it were that much bigger, with rounded corners, so that:
//!
//! - it runs over the seams between boxes laid side by side, as a floor or a wall of tiles is,
//!   where rounding would otherwise catch it on the next box's corner;
//! - what it is within the skin of counts as touching: a character standing on a floor hits it
//!   on every step that pulls it down, however short, so [`Slide::hits`] tells whether it is on
//!   the floor.
//!
//! After each hit, it steps back along the contact's normal by 1/16 of the skin, so that
//! rounding can't leave it within the skin of the next box along. What `a` is less than 1/8 of
//! the skin beyond the skin of counts as touching too, if `vel` goes into it, though the step is
//! too short to take it into the skin, as steps shorter than about 1/700 s are under gravity:
//! `a` moves no nearer, and slides on along it. That is measured along the normal of the contact
//! that the cast finds where `vel` would take `a` into the skin, which on such a step can be well
//! ahead: a character running off the end of a floor can stop touching it a little before the
//! end. A point has no size, so no skin: it slides as the casts move it, and can catch on a
//! seam.
//!
//! # Out of what it starts in
//!
//! First, `a` moves out of anything it starts within the skin of, to as far beyond the skin as
//! a hit leaves it, by the shortest way out of each in turn, as
//! [`Penetrates`](crate::relation::penetrates::Penetrates) has it. A character placed on the
//! floor, or one that a moving obstacle pushed into, comes out first. Wedged between two
//! obstacles, it can end up in the first.
//!
//! # Sliding
//!
//! An obstacle stops `a` only if `vel` goes into it, so a character moving along a floor or away
//! from it is not stopped by it. `a` then slides on along it, at `vel` less what went into it:
//! `vel - normal * vel.dot(normal)`. Where sliding along one obstacle would take it into another
//! that it hit before, as into a corner, it stops. It slides at most [`Slide::MAX_HITS`] times,
//! and stops at the last hit if the time isn't up by then.

use crate::Vec2;
use std::fmt;

/// How a move went: see [`Collider::move_and_slide`](crate::collider::Collider::move_and_slide).
#[derive(Clone, Copy, PartialEq)]
pub struct Slide {
    /// How far the shape moved: where it ends up, less where it started.
    pub moved: Vec2,
    /// The velocity it is left with: `vel`, less what went into what it hit. A character that
    /// keeps it doesn't keep pushing into the floor or a wall: it lands, and stops at a wall or
    /// a ceiling, but moves on along them.
    pub vel: Vec2,
    hits: [SlideHit; Slide::MAX_HITS],
    len: usize,
}

/// An obstacle that stopped a move, and slid it on along: see [`Slide::hits`].
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SlideHit {
    /// Which obstacle it was: its place among the obstacles, from 0.
    pub obstacle: usize,
    /// When it hit, from the start of the move: from 0 to the move's `time`.
    pub time: f32,
    /// The contact's normal: a unit vector out of the obstacle, towards the shape.
    pub normal: Vec2,
    /// A point of the obstacle where the shape touched it, but for the skin.
    pub point: Vec2,
}

impl Slide {
    /// The most times a move slides.
    pub const MAX_HITS: usize = 4;

    /// A move that hasn't started, at `vel`.
    pub(crate) fn new(vel: Vec2) -> Self {
        const NONE: SlideHit = SlideHit {
            obstacle: 0,
            time: 0.0,
            normal: Vec2::ZERO,
            point: Vec2::ZERO,
        };
        Self {
            moved: Vec2::ZERO,
            vel,
            hits: [NONE; Slide::MAX_HITS],
            len: 0,
        }
    }

    /// What stopped the move and slid it on along, in the order it hit them: at most
    /// [`MAX_HITS`](Self::MAX_HITS).
    ///
    /// # Examples
    ///
    /// ```
    /// use auburn2d::prelude::*;
    ///
    /// // A character falls onto a floor whose top is at y = 0.
    /// let player = Box2d::new(Vec2::new(0.5, 1.0));
    /// let floor = Box2d::new(Vec2::new(10.0, 1.0));
    /// let floor_at = Vec2::new(0.0, -1.0);
    /// let slide = player
    ///     .at(&Vec2::new(0.0, 1.5))
    ///     .move_and_slide([floor.at(&floor_at)], Vec2::new(0.0, -2.0), 1.0);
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
