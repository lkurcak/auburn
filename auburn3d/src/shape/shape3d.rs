use crate::Vec3;
use crate::prelude::*;
use crate::sealed::Flag;
use crate::shape::Primitive;

#[derive(Debug, Clone, Copy)]
#[cfg_attr(feature = "bevy", derive(bevy::prelude::Component))]
/// Any of the built-in shapes but a cylinder and a polyhedron, as one type: a game whose things come
/// in several shapes keeps them in one list, or as one component, and each query takes two of them
/// by the formulas of the shapes they are.
///
/// It is `Copy`, and its constructors are `const fn`, as the shapes' own are, so it has no
/// [`Poly3d`], whose vertices are an `Arc`. It has no [`Cylinder3d`] yet. A game with either, or
/// shapes of its own, and other shapes in one enum makes its own, which implements [`Shape`] and
/// hands out each one's [`primitive`](Shape::primitive), as this one does: the second example below
/// is one.
///
/// # Examples
///
/// ```
/// use auburn3d::prelude::*;
///
/// // A level's floor, a coin above it and a beam, each where it is.
/// let level = [
///     (Shape3d::box3d(Vec3::new(5.0, 0.5, 5.0)), Vec3::new(0.0, -1.0, 0.0)),
///     (Shape3d::ball(0.25), Vec3::new(2.0, 0.5, 0.0)),
///     (
///         Shape3d::segment(Vec3::new(-1.0, 0.0, 0.0), Vec3::new(1.0, 1.0, 0.0)),
///         Vec3::new(-3.0, 0.0, 0.0),
///     ),
/// ];
///
/// // A player 1 wide at (2, 0, 0) stands on the floor, as touching counts, and has the coin, but
/// // isn't on the beam.
/// let player = Box3d::cube(0.5);
/// let at = Vec3::new(2.0, 0.0, 0.0);
/// let touches = level.map(|(shape, place)| player.at(&at).collides(&shape.at(&place)));
/// assert_eq!(touches, [true, true, false]);
/// ```
///
/// A game's enum of these shapes and polyhedra takes two arms in each of [`Shape`]'s functions. By
/// [`primitive`](Shape::primitive), the queries know each shape for what it is: two boxes take
/// their formulas, as two `Shape3d`s do, and a box and a polyhedron the separating axis test.
///
/// ```
/// use auburn3d::prelude::*;
/// use auburn3d::shape::Primitive;
///
/// #[derive(Debug, Clone)]
/// enum Hitbox {
///     Shape(Shape3d),
///     Poly(Poly3d),
/// }
///
/// impl Shape for Hitbox {
///     fn support(&self, dir: Vec3) -> Vec3 {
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
/// // A level's floor, its top at y = -0.5, and a ramp on it from x = 2 up to x = 4, 1 higher, and
/// // 2 deep.
/// let ramp = Poly3d::new([
///     Vec3::new(0.0, 0.0, -1.0),
///     Vec3::new(2.0, 0.0, -1.0),
///     Vec3::new(2.0, 1.0, -1.0),
///     Vec3::new(0.0, 0.0, 1.0),
///     Vec3::new(2.0, 0.0, 1.0),
///     Vec3::new(2.0, 1.0, 1.0),
/// ]);
/// let level = [
///     (Hitbox::Shape(Shape3d::box3d(Vec3::new(5.0, 0.5, 5.0))), Vec3::new(0.0, -1.0, 0.0)),
///     (Hitbox::Poly(ramp), Vec3::new(2.0, -0.5, 0.0)),
/// ];
///
/// // A player 1 wide at (3, 2, 0), falling at 1 a second, would reach the floor in 2 s, but lands
/// // on the ramp first, by its edge at x = 3.5, y = 1.5, 1.25 above the ramp.
/// let player = Hitbox::Shape(Shape3d::cube(0.5));
/// let at = Vec3::new(3.0, 2.0, 0.0);
/// let fall = Vec3::new(0.0, -1.0, 0.0);
/// let [floor, ramp] = level.map(|(shape, place)| player.at(&at).toi(&shape.at(&place), fall));
/// assert_eq!(floor, Some(2.0));
/// assert!((ramp.unwrap() - 1.25).abs() < 1e-5);
/// ```
pub enum Shape3d {
    /// A [`Point`].
    Point(Point),
    /// A [`Ball`].
    Ball(Ball),
    /// A [`Box3d`].
    Box3d(Box3d),
    /// A [`Segment`].
    Segment(Segment),
    /// A [`Capsule`].
    Capsule(Capsule),
}

impl Default for Shape3d {
    fn default() -> Self {
        Self::Point(Point)
    }
}

impl Shape3d {
    /// A point, as [`Point`].
    pub const fn point() -> Self {
        Self::Point(Point)
    }

    /// A ball of `radius`, as [`Ball::new`].
    pub const fn ball(radius: f32) -> Self {
        Self::Ball(Ball::new(radius))
    }

    /// A cube of `half_size` each way, as [`Box3d::cube`].
    pub const fn cube(half_size: f32) -> Self {
        Self::Box3d(Box3d::cube(half_size))
    }

    /// A box of `half_size`, as [`Box3d::new`].
    pub const fn box3d(half_size: Vec3) -> Self {
        Self::Box3d(Box3d::new(half_size))
    }

    /// A segment from `a` to `b`, as [`Segment::new`].
    pub const fn segment(a: Vec3, b: Vec3) -> Self {
        Self::Segment(Segment::new(a, b))
    }

    /// A capsule of `radius` around the segment from `a` to `b`, as [`Capsule::new`].
    pub const fn capsule(a: Vec3, b: Vec3, radius: f32) -> Self {
        Self::Capsule(Capsule::new(a, b, radius))
    }

    /// The shape's volume.
    pub fn volume(&self) -> f32 {
        match self {
            Shape3d::Ball(ball) => ball.volume(),
            Shape3d::Box3d(box3d) => box3d.volume(),
            Shape3d::Point(point) => point.volume(),
            Shape3d::Segment(segment) => segment.volume(),
            Shape3d::Capsule(capsule) => capsule.volume(),
        }
    }

    /// This shape where `transformation` puts it: a [`Collider`], which borrows both, and which
    /// every query takes.
    pub fn at<'a, T: crate::transformation::Transformation3d>(
        &'a self,
        transformation: &'a T,
    ) -> crate::collider::Collider<'a, Self, T> {
        crate::shape::Shape::at(self, transformation)
    }
}

impl Shape for Shape3d {
    fn support(&self, dir: Vec3) -> Vec3 {
        match self {
            Shape3d::Ball(ball) => ball.support(dir),
            Shape3d::Box3d(box3d) => box3d.support(dir),
            Shape3d::Point(point) => point.support(dir),
            Shape3d::Segment(segment) => segment.support(dir),
            Shape3d::Capsule(capsule) => capsule.support(dir),
        }
    }

    /// The variant's shape, so that the queries use its exact formulas.
    fn primitive(&self) -> Primitive<'_> {
        match self {
            Shape3d::Ball(ball) => ball.primitive(),
            Shape3d::Box3d(box3d) => box3d.primitive(),
            Shape3d::Point(point) => point.primitive(),
            Shape3d::Segment(segment) => segment.primitive(),
            Shape3d::Capsule(capsule) => capsule.primitive(),
        }
    }

    // It holds no polyhedron, and is always one of the built-in shapes.
    const POLYHEDRON: Flag = Flag(false);
    const CYLINDER: Flag = Flag(false);
    const OWN: Flag = Flag(false);
}
