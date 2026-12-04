//! Moving a character up to what is in its way, and on along it:
//! [`Collider::move_and_slide`](crate::collider::Collider::move_and_slide).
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
//! radius, a box's shortest half side, a capsule's radius, or for any other shape, the shortest
//! half side of the box around it. `a` slides as if it were that much bigger, with rounded edges
//! and corners, so that:
//!
//! - it runs over the seams between boxes laid side by side, as a floor or a wall of tiles is,
//!   where rounding would otherwise catch it on the next box's edge;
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
//! auburn2d's stops where 3D's would take a crease, as in 2D two obstacles meet at a point, and
//! slides on up the second of two shallow slopes.
//!
//! # Rounded bottoms on edges
//!
//! It slides along every hit, whatever its slant, as auburn2d's does. So a character with a
//! rounded bottom, as a ball or an upright capsule has, slides up onto the edge of a low step as
//! it walks into it, as onto a curb half its radius high: the edge meets the rounding at a slant
//! that faces up, by less the taller the step. Standing still with its center beyond the edge,
//! off the step, gravity slides it down off the edge, as a ball rolls off. A game that would rather it stood there, or that
//! steps up what is too tall to slide up onto, moves it by its own casts, or by more than one
//! move: [`Slide::hits`] gives each hit's normal, which tells a step from a slope.

use crate::Vec3;
use std::fmt;

/// How a move went: see [`Collider::move_and_slide`](crate::collider::Collider::move_and_slide).
#[derive(Clone, Copy, PartialEq)]
pub struct Slide {
    /// How far the shape moved: where it ends up, less where it started.
    pub moved: Vec3,
    /// The velocity it is left with: `vel`, less what went into what it hit. A character that
    /// keeps it doesn't keep pushing into the floor or a wall: it lands, and stops at a wall or
    /// a ceiling, but moves on along them.
    pub vel: Vec3,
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
    pub normal: Vec3,
    /// A point of the obstacle where the shape touched it, but for the skin.
    pub point: Vec3,
}

impl Slide {
    /// The most times a move slides.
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

    /// What stopped the move and slid it on along, in the order it hit them: at most
    /// [`MAX_HITS`](Self::MAX_HITS).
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
