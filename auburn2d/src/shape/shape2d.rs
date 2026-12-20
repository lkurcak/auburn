use crate::Vec2;
use crate::prelude::*;
use crate::sealed::Flag;
use crate::shape::Primitive;

#[derive(Debug, Clone, Copy)]
#[cfg_attr(feature = "bevy", derive(bevy::prelude::Component))]
/// Any of the built-in shapes but a polygon, as one type: a game whose things come in several
/// shapes keeps them in one list, or as one component, and each query takes two of them by the
/// formulas of the shapes they are.
///
/// It is `Copy`, and its constructors are `const fn`, so it has no [`Poly2d`], whose vertices are
/// an `Arc`. A game with polygons and other shapes in one enum makes its own, which implements
/// [`Shape`] and hands out each one's [`primitive`](Shape::primitive), as this one does: the
/// second example below is one.
///
/// # Examples
///
/// ```
/// use auburn2d::prelude::*;
///
/// // A level's floor, a coin above it and a slope, each where it is.
/// let level = [
///     (Shape2d::box2d(Vec2::new(5.0, 0.5)), Vec2::new(0.0, -1.0)),
///     (Shape2d::ball(0.25), Vec2::new(2.0, 0.5)),
///     (Shape2d::segment(Vec2::new(-1.0, 0.0), Vec2::new(1.0, 1.0)), Vec2::new(-3.0, 0.0)),
/// ];
///
/// // A player 1 wide at (2, 0) stands on the floor, as touching counts, and has the coin, but
/// // isn't on the slope.
/// let player = Box2d::square(0.5);
/// let at = Vec2::new(2.0, 0.0);
/// let touches = level.map(|(shape, place)| player.at(&at).collides(&shape.at(&place)));
/// assert_eq!(touches, [true, true, false]);
/// ```
///
/// A game's enum of these shapes and polygons takes two arms in each of [`Shape`]'s functions. By
/// [`primitive`](Shape::primitive), the queries know each shape for what it is: two boxes take
/// their formulas, as two `Shape2d`s do, and a box and a polygon the separating axis test.
///
/// ```
/// use auburn2d::prelude::*;
/// use auburn2d::shape::Primitive;
///
/// #[derive(Debug, Clone)]
/// enum Hitbox {
///     Shape(Shape2d),
///     Poly(Poly2d),
/// }
///
/// impl Shape for Hitbox {
///     fn support(&self, dir: Vec2) -> Vec2 {
///         match self {
///             Hitbox::Shape(shape) => shape.support(dir),
///             Hitbox::Poly(poly) => poly.support(dir),
///         }
///     }
///
///     fn primitive(&self) -> Primitive<'_> {
///         match self {
///             Hitbox::Shape(shape) => shape.primitive(),
///             Hitbox::Poly(poly) => poly.primitive(),
///         }
///     }
/// }
///
/// // A level's floor, its top at y = -0.5, and a ramp on it from x = 2 up to x = 4, 1 higher.
/// let ramp = Poly2d::new([Vec2::ZERO, Vec2::new(2.0, 0.0), Vec2::new(2.0, 1.0)]);
/// let level = [
///     (Hitbox::Shape(Shape2d::box2d(Vec2::new(5.0, 0.5))), Vec2::new(0.0, -1.0)),
///     (Hitbox::Poly(ramp), Vec2::new(2.0, -0.5)),
/// ];
///
/// // A player 1 wide at (3, 2), falling at 1 a second, would reach the floor in 2 s, but lands on
/// // the ramp first, by its corner at (3.5, 1.5), 1.25 above the ramp.
/// let player = Hitbox::Shape(Shape2d::square(0.5));
/// let at = Vec2::new(3.0, 2.0);
/// let fall = Vec2::new(0.0, -1.0);
/// let [floor, ramp] = level.map(|(shape, place)| player.at(&at).toi(&shape.at(&place), fall));
/// assert_eq!(floor, Some(2.0));
/// assert!((ramp.unwrap() - 1.25).abs() < 1e-5);
/// ```
pub enum Shape2d {
    /// A [`Point`].
    Point(Point),
    /// A [`Ball`].
    Ball(Ball),
    /// A [`Box2d`].
    Box2d(Box2d),
    /// A [`Segment`].
    Segment(Segment),
    /// A [`Capsule`].
    Capsule(Capsule),
}

impl Default for Shape2d {
    fn default() -> Self {
        Self::Point(Point)
    }
}

impl Shape2d {
    /// A point, as [`Point`].
    pub const fn point() -> Self {
        Self::Point(Point)
    }

    /// A ball of `radius`, as [`Ball::new`].
    pub const fn ball(radius: f32) -> Self {
        Self::Ball(Ball::new(radius))
    }

    /// A square box of `half_size` each way, as [`Box2d::square`].
    pub const fn square(half_size: f32) -> Self {
        Self::Box2d(Box2d::square(half_size))
    }

    /// A box of `half_size`, as [`Box2d::new`].
    pub const fn box2d(half_size: Vec2) -> Self {
        Self::Box2d(Box2d::new(half_size))
    }

    /// A segment from `a` to `b`, as [`Segment::new`].
    pub const fn segment(a: Vec2, b: Vec2) -> Self {
        Self::Segment(Segment::new(a, b))
    }

    /// A capsule of `radius` around the segment from `a` to `b`, as [`Capsule::new`].
    pub const fn capsule(a: Vec2, b: Vec2, radius: f32) -> Self {
        Self::Capsule(Capsule::new(a, b, radius))
    }

    /// The shape's area.
    pub fn area(&self) -> f32 {
        match self {
            Shape2d::Ball(ball) => ball.area(),
            Shape2d::Box2d(box2d) => box2d.area(),
            Shape2d::Point(point) => point.area(),
            Shape2d::Segment(segment) => segment.area(),
            Shape2d::Capsule(capsule) => capsule.area(),
        }
    }

    /// This shape where `transformation` puts it: a [`Collider`], which borrows both, and which
    /// every query takes.
    pub fn at<'a, T: crate::transformation::Transformation2d>(
        &'a self,
        transformation: &'a T,
    ) -> crate::collider::Collider<'a, Self, T> {
        crate::shape::Shape::at(self, transformation)
    }
}

impl Shape for Shape2d {
    fn support(&self, dir: Vec2) -> Vec2 {
        match self {
            Shape2d::Ball(ball) => ball.support(dir),
            Shape2d::Box2d(box2d) => box2d.support(dir),
            Shape2d::Point(point) => point.support(dir),
            Shape2d::Segment(segment) => segment.support(dir),
            Shape2d::Capsule(capsule) => capsule.support(dir),
        }
    }

    /// The variant's shape, so that the queries use its exact formulas.
    fn primitive(&self) -> Primitive<'_> {
        match self {
            Shape2d::Ball(ball) => ball.primitive(),
            Shape2d::Box2d(box2d) => box2d.primitive(),
            Shape2d::Point(point) => point.primitive(),
            Shape2d::Segment(segment) => segment.primitive(),
            Shape2d::Capsule(capsule) => capsule.primitive(),
        }
    }

    // It is always one of the built-in shapes.
    const OWN: Flag = Flag(false);
}
