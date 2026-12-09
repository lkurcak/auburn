//! A platformer to play: a character runs and jumps over a level of tiles, each one a box of
//! its own, and `move_and_slide` moves it a step at a time. The contacts are drawn, and slow
//! motion and single steps show them a step at a time.
//!
//! [`step`], [`obstacles`], [`on_floor`], [`on_wall`] and [`wall_near`] are all the collision
//! code the game has. The rest is how the character runs and jumps, the controls, and the
//! drawing.

use crate::bullet_hell::label;
use auburn2d::prelude::*;
use eframe::egui::{self, Align2, Color32, Event, FontId, Key, Pos2, Rect, Sense, Stroke};
use std::collections::VecDeque;
use std::sync::LazyLock;

/// The page's URL after the `#` that opens the platformer.
pub const LINK: &str = "platformer";

/// The level, a character to a tile: `#` is a tile, `-` a one-way platform, and `@` is where the
/// character starts. The top line is the top of the level. A tile is 1 square, and the level's
/// bottom left corner is at the origin.
const MAP: &str = "
    ########################################################################
    #......................................................................#
    #......................................................................#
    #......................................................................#
    #......................................................................#
    #.....-----............................................................#
    #.......................................###########....................#
    #.................................................#..#.................#
    #.....-----.......................................#..#.###.............#
    #.................................................#..#......###........#
    #.................................................#..#.................#
    #.....-----.......................................#..#...........###...#
    #.................................................#..#.................#
    #.........................##########..............#..#.......###.......#
    #.....-----.......##......##########.................#.................#
    #...............######...................................###...........#
    #..@..........##########.............###.##.##.###.....................#
    ########################################################################
";

/// What the level's parts are there to try, and where it says so.
const SIGNS: [(Vec2, &str); 8] = [
    (Vec2::new(7.5, 3.0), "a floor of tiles: run over the seams"),
    (
        Vec2::new(8.5, 15.0),
        "one-way platforms: jump up through them",
    ),
    (Vec2::new(19.0, 5.0), "steps"),
    (Vec2::new(31.0, 6.0), "a low ceiling: jump under it"),
    (Vec2::new(43.5, 3.0), "holes a tile wide"),
    (Vec2::new(52.0, 13.5), "wall jumps"),
    (Vec2::new(44.5, 13.5), "a drop"),
    (Vec2::new(63.0, 12.0), "platforms back up"),
];

/// A tile, and a one-way platform, a quarter of a tile thick along the top of its cell, each
/// about its center.
static TILE: Box2d = Box2d::square(0.5);
static PLATFORM: Box2d = Box2d::new(Vec2::new(0.5, 0.125));

/// The character: a box 0.8 wide and 1.5 tall, a ball 0.9 across, or a capsule as wide and as
/// tall as the box.
static BOX: Shape2d = Shape2d::box2d(Vec2::new(0.4, 0.75));
static BALL: Shape2d = Shape2d::ball(0.45);
static CAPSULE: Shape2d = Shape2d::capsule(Vec2::new(0.0, -0.35), Vec2::new(0.0, 0.35), 0.4);

/// How fast the character runs, in tiles a second, and how fast it gets there, in tiles a
/// second a second: on the floor, and in the air.
const RUN: f32 = 8.0;
const RUN_ACCEL: f32 = 80.0;
const AIR_ACCEL: f32 = 40.0;
/// Gravity, in tiles a second a second. Rising from a jump with the jump key let go, it pulls
/// that many times harder, so that a tap jumps lower.
const GRAVITY: f32 = 50.0;
const SHORT_HOP: f32 = 3.0;
/// How fast a jump starts it upward: high enough for 3.5 to 3.7 tiles, by how many steps the
/// game plays a second, so that a ledge 3 tiles up is always in reach, and one 4 tiles up
/// never is.
const JUMP: f32 = 18.5;
/// How fast it slides down a wall it pushes against, at most, how fast a jump off a wall sends
/// it away from it, and how near a wall its lower half has to be to slide down it slower or to
/// jump off it, in tiles.
const WALL_SLIDE: f32 = 4.0;
const WALL_JUMP: f32 = 9.0;
const WALL_NEAR: f32 = 0.175;
/// How fast it falls, at most.
const MAX_FALL: f32 = 30.0;
/// How long after it left the floor or a wall a jump still jumps off it, and how long before
/// it can jump a press of the jump key still counts, in seconds.
const COYOTE: f32 = 0.1;
const BUFFER: f32 = 0.1;
/// How far around the character's path tiles are cast against, in tiles: more than half its
/// size, and a tile more for the way out of one that it's dropped into.
const REACH: f32 = 2.0;

/// How many steps the game plays a second, as the side panel offers them, and unless it says
/// otherwise: the same however long the frames are, so that a jump is as high every time. Slow
/// motion plays fewer steps, not shorter ones.
const RATES: [u32; 4] = [30, 60, 120, 240];
const RATE: u32 = 240;
/// The longest frame the game plays, in seconds: after the tab was in the background, say, it
/// skips the rest.
const MAX_DT: f32 = 0.05;
/// How many times slower slow motion is, unless the side panel says otherwise.
const SLOW_BY: f32 = 8.0;
/// How many seconds of play the trail shows.
const TRAIL: f64 = 1.5;
/// How many tiles across the canvas shows, at least.
const ACROSS: f32 = 16.0;

const JUMP_KEYS: [Key; 3] = [Key::Space, Key::ArrowUp, Key::W];
/// The keys held down to play, which the side panel's widgets mustn't take.
const PLAY_KEYS: [Key; 7] = [
    Key::Space,
    Key::ArrowUp,
    Key::W,
    Key::ArrowLeft,
    Key::A,
    Key::ArrowRight,
    Key::D,
];

const CHARACTER: Color32 = Color32::from_rgb(255, 165, 70);
const CONTACT: Color32 = Color32::from_rgb(205, 135, 255);
const FLOOR: Color32 = Color32::from_rgb(110, 230, 150);
const TILE_FILL: Color32 = Color32::from_gray(70);
const PLATFORM_FILL: Color32 = Color32::from_rgb(125, 100, 70);
const NEAR_FILL: Color32 = Color32::from_rgb(78, 92, 120);
const HIT_FILL: Color32 = Color32::from_rgb(95, 140, 215);
const SIGN: Color32 = Color32::from_gray(150);

/// Moves the character on by `dt`, from `pos` at `vel`: up to
/// the tiles in its way, and on along them.
pub fn step(level: &Level, body: &Shape2d, pos: Vec2, vel: Vec2, dt: f32) -> Slide {
    let tiles = obstacles(level, body, pos, vel * dt);
    body.at(&pos)
        .move_and_slide(tiles.map(Tile::collider), vel, dt)
}

/// The tiles that can stop the character at `pos` as it moves
/// by `moved`: those near its path, and of them, a one-way
/// platform only once the character's bottom is no lower than
/// its top. So it jumps up through one, and lands on it.
pub fn obstacles<'a>(
    level: &'a Level,
    body: &Shape2d,
    pos: Vec2,
    moved: Vec2,
) -> impl Iterator<Item = &'a Tile> + Clone {
    let (bottom, _) = body.at(&pos).bounding_box();
    let near = level.tiles_near(pos, moved);
    near.filter(move |tile| !tile.one_way || bottom.y >= tile.top())
}

/// Whether something below stopped the character: it's on the
/// floor.
pub fn on_floor(slide: &Slide) -> bool {
    slide.hits().iter().any(|hit| hit.normal.y > 0.7)
}

/// Which way a wall that stopped the character is: -1 if it's
/// on the left, 1 if it's on the right.
pub fn on_wall(slide: &Slide) -> Option<f32> {
    let mut hits = slide.hits().iter();
    let wall = hits.find(|hit| hit.normal.x.abs() > 0.7)?;
    Some(-wall.normal.x.signum())
}

/// Which way the nearer wall within `reach` of the character's
/// lower half is, from its bottom to its center, if one is: -1
/// if it's on the left, 1 if it's on the right. Its lower half
/// is cast that far each way, to see what it hits.
pub fn wall_near(level: &Level, body: &Shape2d, pos: Vec2, reach: f32) -> Option<f32> {
    // A box's lower half is a box, and a capsule's is the capsule
    // around the lower half of its segment. A ball is cast whole.
    // Only what they touch below the center counts.
    let (half, at) = match *body {
        Shape2d::Box2d(b) => {
            let size = b.half_size * Vec2::new(1.0, 0.5);
            let below = pos - Vec2::new(0.0, size.y);
            (Shape2d::box2d(size), below)
        }
        Shape2d::Capsule(c) => {
            let bottom = if c.a.y <= c.b.y { c.a } else { c.b };
            let middle = 0.5 * (c.a + c.b);
            (Shape2d::capsule(bottom, middle, c.radius), pos)
        }
        shape => (shape, pos),
    };
    let here = half.at(&at);
    let soonest = |side: f32| {
        let vel = Vec2::new(side * reach, 0.0);
        let tiles = obstacles(level, body, pos, vel);
        let hits = tiles.map(|t| here.cast(&t.collider(), vel));
        let low = hits.flatten().filter(|h| h.point.y <= pos.y);
        low.map(|h| h.time).fold(f32::INFINITY, f32::min)
    };
    let (left, right) = (soonest(-1.0), soonest(1.0));
    let side = if left <= right { -1.0 } else { 1.0 };
    (left.min(right) <= 1.0).then_some(side)
}

/// [`step`]'s, [`obstacles`]'s, [`on_floor`]'s, [`on_wall`]'s and [`wall_near`]'s code, as the
/// side panel shows it.
fn collision_code() -> &'static str {
    static CODE: LazyLock<String> = LazyLock::new(|| {
        // A checkout on Windows may end its lines with "\r\n".
        let source = include_str!("platformer.rs").replace("\r\n", "\n");
        let start = source.find("pub fn step(").expect("step is in this file");
        let last = source
            .find("pub fn wall_near(")
            .expect("wall_near is in this file");
        let end = last + source[last..].find("\n}").expect("wall_near ends") + 2;
        source[start..end].to_owned()
    });
    &CODE
}

/// A tile of the level: a box a tile square, or a one-way platform, which the character jumps up
/// through and lands on.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Tile {
    /// Its box's center.
    pub at: Vec2,
    /// Whether it's a one-way platform.
    pub one_way: bool,
}

impl Tile {
    fn shape(&self) -> &'static Box2d {
        if self.one_way { &PLATFORM } else { &TILE }
    }

    /// Its box, where it is.
    pub fn collider(&self) -> Collider<'_, Box2d, Vec2> {
        self.shape().at(&self.at)
    }

    /// How high its top is.
    pub fn top(&self) -> f32 {
        self.at.y + self.shape().half_size.y
    }

    /// The cell it's in.
    fn cell(&self) -> (usize, usize) {
        (self.at.x as usize, self.at.y as usize)
    }
}

/// The level's tiles, on a grid of cells a tile in size, with its bottom left corner at the
/// origin.
pub struct Level {
    width: usize,
    height: usize,
    /// Each cell's tile, if it has one: a row at a time, from the bottom.
    cells: Vec<Option<Tile>>,
    /// Where the character starts: a little above the floor, to fall onto it.
    start: Vec2,
}

impl Level {
    /// Reads a level drawn as [`MAP`] is.
    fn read(map: &str) -> Self {
        let rows: Vec<&str> = map
            .lines()
            .map(str::trim)
            .filter(|row| !row.is_empty())
            .collect();
        let (width, height) = (
            rows.iter().map(|row| row.len()).max().unwrap_or(0),
            rows.len(),
        );
        let mut cells = vec![None; width * height];
        let mut start = Vec2::ZERO;
        for (i, row) in rows.iter().enumerate() {
            let y = height - 1 - i;
            for (x, c) in row.chars().enumerate() {
                let center = Vec2::new(x as f32 + 0.5, y as f32 + 0.5);
                cells[y * width + x] = match c {
                    '#' => Some(Tile {
                        at: center,
                        one_way: false,
                    }),
                    // Along the top of its cell.
                    '-' => Some(Tile {
                        at: center + Vec2::new(0.0, 0.5 - PLATFORM.half_size.y),
                        one_way: true,
                    }),
                    _ => None,
                };
                if c == '@' {
                    start = center + Vec2::new(0.0, 0.5);
                }
            }
        }
        Self {
            width,
            height,
            cells,
            start,
        }
    }

    fn size(&self) -> Vec2 {
        Vec2::new(self.width as f32, self.height as f32)
    }

    /// The tiles near enough to a character at `pos` to touch it as it moves by `moved`: those
    /// within [`REACH`] of its path.
    pub fn tiles_near(&self, pos: Vec2, moved: Vec2) -> impl Iterator<Item = &Tile> + Clone {
        let last = self.size() - 1.0;
        let lo = (pos + moved.min(Vec2::ZERO) - REACH)
            .floor()
            .max(Vec2::ZERO);
        let hi = (pos + moved.max(Vec2::ZERO) + REACH).floor().min(last);
        // Whole numbers from 0, or NaN, which `as` makes 0. Past the level's far edge, the
        // range is empty.
        let (x0, y0, x1, y1) = (lo.x as usize, lo.y as usize, hi.x as usize, hi.y as usize);
        (y0..=y1).flat_map(move |y| {
            (x0..=x1).filter_map(move |x| self.cells[y * self.width + x].as_ref())
        })
    }
}

/// The character's last step, to draw and to show.
struct Last {
    slide: Slide,
    /// The tiles it was cast against, in order: a hit's [`obstacle`](SlideHit::obstacle) is its
    /// place among them.
    tiles: Vec<Tile>,
}

/// What the character touched in a step, which the trail shows.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Contact {
    Floor,
    /// A wall, and which way it is: -1 on the left, 1 on the right.
    Wall(f32),
    Air,
}

impl Contact {
    fn of(slide: &Slide) -> Self {
        match (on_floor(slide), on_wall(slide)) {
            (true, _) => Self::Floor,
            (false, Some(side)) => Self::Wall(side),
            (false, None) => Self::Air,
        }
    }
}

/// What the character is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Body {
    Box,
    Ball,
    Capsule,
}

impl Body {
    fn shape(self) -> &'static Shape2d {
        match self {
            Self::Box => &BOX,
            Self::Ball => &BALL,
            Self::Capsule => &CAPSULE,
        }
    }
}

/// The keys held down: which way to run, -1, 0 or 1, and whether to keep jumping.
#[derive(Clone, Copy, Debug, Default)]
struct Held {
    run: f32,
    jump: bool,
}

pub struct Platformer {
    level: Level,
    body: Body,
    pos: Vec2,
    vel: Vec2,
    /// Seconds played.
    time: f64,
    /// Seconds of play that are yet to be played, less than a step.
    behind: f32,
    /// What it touched in its last step.
    contact: Contact,
    /// Seconds played since it was last on the floor, since a wall was last near its lower
    /// half, and since the jump key was last pressed, but for a press that jumped.
    since_floor: f32,
    since_wall: f32,
    since_jump_key: f32,
    /// Which way that wall was: -1 on the left, 1 on the right.
    wall: f32,
    /// Which way a wall near its lower half is, if one is, after its last move, as [`wall_near`]
    /// finds it.
    near: Option<f32>,
    /// Whether it's rising from a jump, which letting go of the jump key cuts short.
    jumping: bool,
    last: Option<Last>,
    /// Where it was, when, and what it touched there, over the last [`TRAIL`] seconds.
    trail: VecDeque<(f64, Vec2, Contact)>,
    paused: bool,
    slow: bool,
    /// How many times slower slow motion is.
    slow_by: f32,
    /// How many steps it plays a second.
    rate: u32,
    /// Where the canvas looks, once it has.
    camera: Option<Vec2>,
    /// Whether the pointer holds the character.
    dragged: bool,
}

impl Default for Platformer {
    fn default() -> Self {
        let level = Level::read(MAP);
        Self {
            pos: level.start,
            level,
            body: Body::Box,
            vel: Vec2::ZERO,
            time: 0.0,
            behind: 0.0,
            contact: Contact::Air,
            since_floor: f32::INFINITY,
            since_wall: f32::INFINITY,
            since_jump_key: f32::INFINITY,
            wall: 0.0,
            near: None,
            jumping: false,
            last: None,
            trail: VecDeque::new(),
            paused: false,
            slow: false,
            slow_by: SLOW_BY,
            rate: RATE,
            camera: None,
            dragged: false,
        }
    }
}

impl Platformer {
    /// Starts over, as the same body and with the same slow motion.
    fn restart(&mut self) {
        *self = Self {
            body: self.body,
            slow: self.slow,
            slow_by: self.slow_by,
            rate: self.rate,
            ..Self::default()
        };
    }

    /// Plays `dt` seconds more, with `held` held down: as many steps as fit, and what's left
    /// over with the next.
    fn advance(&mut self, dt: f32, held: Held) {
        self.behind += dt;
        while self.behind >= self.step_length() {
            self.behind -= self.step_length();
            self.play(held);
        }
    }

    /// How long a step is, in seconds.
    fn step_length(&self) -> f32 {
        1.0 / self.rate as f32
    }

    /// Plays a step, with `held` held down: runs and jumps as the keys say, falls, and moves
    /// the character by [`step`].
    fn play(&mut self, held: Held) {
        let dt = self.step_length();
        self.time += f64::from(dt);
        self.since_floor += dt;
        self.since_wall += dt;
        self.since_jump_key += dt;

        let mut vel = self.vel;
        let accel = match self.contact {
            Contact::Floor => RUN_ACCEL,
            Contact::Wall(_) | Contact::Air => AIR_ACCEL,
        };
        vel.x = approach(vel.x, held.run * RUN, accel * dt);
        self.jumping &= vel.y > 0.0;
        let gravity = if self.jumping && !held.jump {
            GRAVITY * SHORT_HOP
        } else {
            GRAVITY
        };
        vel.y -= gravity * dt;
        // It slides down a wall slower only while it pushes against one beside its lower half,
        // as a jump off one needs: not one beside its head alone, as below the foot of a wall
        // that hangs down.
        if let Contact::Wall(side) = self.contact
            && self.near == Some(side)
        {
            vel.y = vel.y.max(-WALL_SLIDE);
        }
        vel.y = vel.y.max(-MAX_FALL);
        if self.since_jump_key <= BUFFER {
            // Off the floor, or a wall beside its lower half, now or a moment ago.
            let jump = if self.since_floor <= COYOTE {
                Some(Vec2::new(vel.x, JUMP))
            } else if self.since_wall <= COYOTE {
                Some(Vec2::new(-self.wall * WALL_JUMP, JUMP))
            } else {
                None
            };
            if let Some(jump) = jump {
                vel = jump;
                self.jumping = true;
                self.since_jump_key = f32::INFINITY;
                self.since_floor = f32::INFINITY;
                self.since_wall = f32::INFINITY;
            }
        }

        self.slide(vel, dt);
        if let Some(side) = self.near {
            self.since_wall = 0.0;
            self.wall = side;
        }
        if self.contact == Contact::Floor {
            self.since_floor = 0.0;
        }
        self.trail.push_back((self.time, self.pos, self.contact));
        while self
            .trail
            .front()
            .is_some_and(|&(at, ..)| at < self.time - TRAIL)
        {
            self.trail.pop_front();
        }
    }

    /// Moves the character by [`step`], at `vel` for `dt`, and keeps what it hit and which way a
    /// wall near its lower half is.
    fn slide(&mut self, vel: Vec2, dt: f32) {
        let shape = self.body.shape();
        let slide = step(&self.level, shape, self.pos, vel, dt);
        let tiles = obstacles(&self.level, shape, self.pos, vel * dt);
        let tiles = tiles.copied().collect();
        self.pos += slide.moved;
        self.vel = slide.vel;
        self.contact = Contact::of(&slide);
        self.near = wall_near(&self.level, shape, self.pos, WALL_NEAR);
        self.last = Some(Last { slide, tiles });
    }

    #[cfg(test)]
    fn last(&self) -> &Last {
        self.last.as_ref().expect("the character has moved")
    }

    /// Puts the character at `at`, at rest, and out of any tiles it's put into.
    fn put(&mut self, at: Vec2) {
        // Inside the level's walls, which it couldn't get out of.
        self.pos = at.clamp(Vec2::ONE, self.level.size() - 1.0);
        self.slide(Vec2::ZERO, 0.0);
        self.jumping = false;
        self.trail.clear();
    }

    /// The keys that aren't held down: jump, pause, a step, slow motion and restart. Called
    /// before the side panel, so that the keys to play go to the game, not to the panel's
    /// focused widget.
    pub fn keys(&mut self, ctx: &egui::Context) {
        if ctx.text_edit_focused() {
            return;
        }
        let (jump, pause, step, slow, restart, playing) = ctx.input(|i| {
            let pressed = |keys: &[Key]| {
                i.events.iter().any(|event| {
                    matches!(event, Event::Key { key, pressed: true, repeat: false, .. }
                        if keys.contains(key))
                })
            };
            let playing = PLAY_KEYS.iter().any(|&key| i.key_down(key));
            (
                pressed(&JUMP_KEYS),
                pressed(&[Key::P]),
                // Held down, it plays step after step.
                i.key_pressed(Key::N),
                pressed(&[Key::T]),
                pressed(&[Key::R]),
                playing,
            )
        });
        if jump {
            self.since_jump_key = 0.0;
        }
        if pause {
            self.paused = !self.paused;
        }
        if step {
            self.one_step(ctx);
        }
        if slow {
            self.slow = !self.slow;
        }
        if restart {
            self.restart();
        }
        if playing {
            ctx.memory_mut(|memory| {
                if let Some(id) = memory.focused() {
                    memory.surrender_focus(id);
                }
                memory.move_focus(egui::FocusDirection::None);
            });
        }
    }

    /// Pauses, and plays one step.
    fn one_step(&mut self, ctx: &egui::Context) {
        self.paused = true;
        let held = ctx.input(keys_held);
        self.play(held);
    }

    pub fn side_panel(&mut self, ui: &mut egui::Ui) {
        ui.label(
            "A character runs and jumps over a level of tiles, each one a box of its own. \
             move_and_slide moves it a step at a time: up to what is in its way, and on along \
             it, over the seams between the tiles.",
        );
        ui.add_space(4.0);
        egui::Grid::new("platformer").num_columns(2).show(ui, |ui| {
            ui.label("Character");
            ui.horizontal(|ui| {
                ui.selectable_value(&mut self.body, Body::Box, "Box");
                ui.selectable_value(&mut self.body, Body::Ball, "Ball");
                ui.selectable_value(&mut self.body, Body::Capsule, "Capsule");
            });
            ui.end_row();
            ui.label("Steps a second").on_hover_text(
                "However long the frames are. A jump is a little higher with fewer: 3.7 tiles \
                 at 30, 3.5 at 240.",
            );
            ui.horizontal(|ui| {
                for rate in RATES {
                    ui.selectable_value(&mut self.rate, rate, rate.to_string());
                }
            });
            ui.end_row();
            ui.label("Slow motion");
            ui.horizontal(|ui| {
                ui.checkbox(&mut self.slow, "");
                let by = egui::Slider::new(&mut self.slow_by, 2.0..=64.0)
                    .logarithmic(true)
                    .integer()
                    .prefix("1/")
                    .suffix(" speed");
                ui.add_enabled(self.slow, by);
            });
            ui.end_row();
        });
        ui.horizontal(|ui| {
            if ui
                .button(if self.paused { "Play" } else { "Pause" })
                .clicked()
            {
                self.paused = !self.paused;
            }
            if ui.button("A step").clicked() {
                self.one_step(ui.ctx());
            }
            if ui.button("Restart").clicked() {
                self.restart();
            }
        });
        ui.separator();

        ui.strong("The last step");
        self.last_step(ui);
        ui.separator();

        ui.strong("Its collision code, whole");
        egui::ScrollArea::horizontal().show(ui, |ui| {
            let code = egui::RichText::new(collision_code()).monospace().size(11.0);
            ui.add(egui::Label::new(code).extend());
        });
        ui.separator();

        egui::CollapsingHeader::new("How to play")
            .default_open(true)
            .show(ui, |ui| {
                for line in [
                    "Arrow keys or A and D to run, and Space, W or Up to jump. Hold the jump \
                     key to jump higher.",
                    "Push against a wall in the air to slide down it slower, and jump next to \
                     one to jump off it: a wall beside the lower half of the character, from \
                     its bottom to its center.",
                    "The game plays as many steps a second as the side panel says, however \
                     long the frames are, so a jump is as high every time. Slow motion plays \
                     fewer of them.",
                    "T turns slow motion on and off. P pauses, N plays a step, and R starts \
                     over.",
                    "Drag anywhere to put the character there. Put into the tiles, it moves \
                     out of them first.",
                    "Jump up through the thin brown platforms, and land on them: one is cast \
                     against only once the character's bottom is no lower than its top.",
                    "The tiles it's cast against are blue, and those that stopped it lighter. \
                     The purple arrows are the contacts' normals, out of the tiles, at the \
                     points where it touched them.",
                    "The trail is green where it was on the floor, and purple where it pushed \
                     against a wall.",
                ] {
                    ui.label(line);
                }
            });
    }

    /// What the last step did, in numbers.
    fn last_step(&self, ui: &mut egui::Ui) {
        let Some(last) = &self.last else {
            ui.label("It hasn't moved yet.");
            return;
        };
        let mut lines = vec![
            format!("at ({:.3}, {:.3})", self.pos.x, self.pos.y),
            format!("vel ({:.3}, {:.3})", self.vel.x, self.vel.y),
            format!("{}, against {} tiles", hits(last), last.tiles.len()),
        ];
        for hit in last.slide.hits() {
            let tile = last.tiles[hit.obstacle];
            let (x, y) = tile.cell();
            let kind = if tile.one_way { "platform" } else { "tile" };
            lines.push(format!(
                "{kind} ({x}, {y}): normal ({:.2}, {:.2}) at ({:.3}, {:.3})",
                hit.normal.x, hit.normal.y, hit.point.x, hit.point.y
            ));
        }
        let text = egui::RichText::new(lines.join("\n")).monospace().size(11.0);
        ui.add(egui::Label::new(text).extend());
    }

    pub fn canvas(&mut self, ui: &mut egui::Ui) {
        let (response, painter) = ui.allocate_painter(ui.available_size(), Sense::drag());
        let rect = response.rect;
        let size = self.level.size();
        let zoom = (rect.height() / size.y)
            .min(rect.width() / ACROSS)
            .max(1e-3);
        let half_view = Vec2::new(rect.width(), rect.height()) / (2.0 * zoom);
        let camera = *self.camera.get_or_insert(aim(self.pos, half_view, size));
        let view = View {
            origin: rect.center(),
            center: camera,
            zoom,
        };

        let real_dt = ui.input(|i| i.stable_dt).min(MAX_DT);
        let pointer = response
            .interact_pointer_pos()
            .filter(|_| response.dragged());
        self.dragged = pointer.is_some();
        if let Some(p) = pointer {
            self.put(view.world(p));
        } else if !self.paused {
            let speed = if self.slow { 1.0 / self.slow_by } else { 1.0 };
            let held = if ui.ctx().text_edit_focused() {
                Held::default()
            } else {
                ui.input(keys_held)
            };
            self.advance(real_dt * speed, held);
        }
        // It follows the character, but not while it's dragged, which would move it on
        // under the pointer.
        if !self.dragged {
            let aim = aim(self.pos, half_view, size);
            self.camera = Some(camera + (aim - camera) * (1.0 - (-8.0 * real_dt).exp()));
        }
        let view = View {
            center: self.camera.unwrap_or(camera),
            ..view
        };
        self.paint(&painter, view);
        ui.ctx().request_repaint();
    }

    fn paint(&self, painter: &egui::Painter, view: View) {
        let level = Rect::from_two_pos(view.screen(Vec2::ZERO), view.screen(self.level.size()));
        painter.rect_filled(level, 0.0, Color32::from_gray(14));
        let painter = painter.with_clip_rect(level.intersect(painter.clip_rect()));

        let near: &[Tile] = self.last.as_ref().map_or(&[], |last| &last.tiles);
        let hit = |tile: &Tile| {
            self.last.as_ref().is_some_and(|last| {
                let mut hits = last.slide.hits().iter();
                hits.any(|hit| last.tiles[hit.obstacle] == *tile)
            })
        };
        for tile in self.level.cells.iter().flatten() {
            let fill = if hit(tile) {
                HIT_FILL
            } else if near.contains(tile) {
                NEAR_FILL
            } else if tile.one_way {
                PLATFORM_FILL
            } else {
                TILE_FILL
            };
            // A little smaller than the tile, so that the seams show.
            let half = tile.shape().half_size;
            let at = tile.at;
            let rect = Rect::from_two_pos(view.screen(at - half), view.screen(at + half));
            painter.rect_filled(rect.shrink(0.75), 1.0, fill);
        }

        let font = FontId::proportional((0.4 * view.zoom).clamp(10.0, 18.0));
        for (at, text) in SIGNS {
            let at = view.screen(at);
            painter.text(at, Align2::CENTER_CENTER, text, font.clone(), SIGN);
        }

        for &(_, at, contact) in &self.trail {
            let color = match contact {
                Contact::Floor => FLOOR,
                Contact::Wall(_) => CONTACT,
                Contact::Air => CHARACTER,
            };
            painter.circle_filled(view.screen(at), 1.5, color.gamma_multiply(0.6));
        }

        let center = view.screen(self.pos);
        let stroke = Stroke::new(2.0, CHARACTER);
        let fill = CHARACTER.gamma_multiply(0.3);
        match self.body.shape() {
            Shape2d::Box2d(b) => {
                let half = b.half_size;
                let body =
                    Rect::from_two_pos(view.screen(self.pos - half), view.screen(self.pos + half));
                painter.rect(body, 0.0, fill, stroke, egui::StrokeKind::Middle);
            }
            Shape2d::Ball(b) => {
                painter.circle(center, b.radius * view.zoom, fill, stroke);
            }
            Shape2d::Point(_) => {
                painter.circle(center, 3.0, fill, stroke);
            }
            Shape2d::Segment(s) => {
                let ends = [s.a, s.b].map(|end| view.screen(self.pos + end));
                painter.line_segment(ends, stroke);
            }
            Shape2d::Capsule(c) => {
                // Half a circle around each end, the far side of each from the other end.
                let along = (c.b - c.a).normalize_or(Vec2::Y);
                let outline = [(c.b, along), (c.a, -along)]
                    .into_iter()
                    .flat_map(|(end, out)| {
                        (0..=16).map(move |i| {
                            let angle = std::f32::consts::PI * (i as f32 / 16.0 - 0.5);
                            let dir = Rotation2d::from_angle(angle) * out;
                            view.screen(self.pos + end + dir * c.radius)
                        })
                    });
                let shape = egui::Shape::convex_polygon(outline.collect(), fill, stroke);
                painter.add(shape);
            }
        }
        // How far it would go in a tenth of a second.
        let vel = view.screen_vec(self.vel * 0.1);
        painter.arrow(center, vel, Stroke::new(1.5, CHARACTER));

        if let Some(last) = &self.last {
            for hit in last.slide.hits() {
                let at = view.screen(hit.point);
                let normal = view.screen_vec(hit.normal).normalized() * 30.0;
                painter.arrow(at, normal, Stroke::new(2.0, CONTACT));
                painter.circle_filled(at, 3.5, CONTACT);
            }
        }

        self.paint_state(&painter, level.intersect(painter.clip_rect()));
    }

    fn paint_state(&self, painter: &egui::Painter, canvas: Rect) {
        let mut lines = vec![
            match self.contact {
                Contact::Floor => "on the floor".to_owned(),
                Contact::Wall(side) if side < 0.0 => "against a wall on the left".to_owned(),
                Contact::Wall(_) => "against a wall on the right".to_owned(),
                Contact::Air => "in the air".to_owned(),
            },
            format!("speed {:.1} tiles a second", self.vel.length()),
        ];
        if let Some(last) = &self.last {
            lines.push(format!(
                "{}, against {} tiles",
                hits(last),
                last.tiles.len()
            ));
        }
        if self.slow {
            lines.push(format!("slow motion, 1/{:.0} speed", self.slow_by));
        }
        let at = canvas.left_top() + egui::vec2(10.0, 8.0);
        label(painter, at, Align2::LEFT_TOP, lines.join("\n"));
        if self.paused {
            let text = "Paused: P to play, N for a step".to_owned();
            let at = canvas.center_top() + egui::vec2(0.0, 8.0);
            label(painter, at, Align2::CENTER_TOP, text);
        }
    }
}

/// How many hits a step had, in words.
fn hits(last: &Last) -> String {
    match last.slide.hits().len() {
        1 => "1 hit".to_owned(),
        n => format!("{n} hits"),
    }
}

/// `from` moved toward `to` by `by`, but no further.
fn approach(from: f32, to: f32, by: f32) -> f32 {
    if from < to {
        (from + by).min(to)
    } else {
        (from - by).max(to)
    }
}

/// Where the canvas looks to show a character at `pos`, with `half_view` of the world either
/// side of its center: at the character, but not past the edges of a level of `size`, or at
/// the level's middle if the canvas is wider or taller than it.
fn aim(pos: Vec2, half_view: Vec2, size: Vec2) -> Vec2 {
    let axis = |pos: f32, half: f32, size: f32| {
        if 2.0 * half < size {
            pos.clamp(half, size - half)
        } else {
            size / 2.0
        }
    };
    Vec2::new(
        axis(pos.x, half_view.x, size.x),
        axis(pos.y, half_view.y, size.y),
    )
}

/// The keys held down to play.
fn keys_held(input: &egui::InputState) -> Held {
    let key = |keys: [Key; 2]| f32::from(u8::from(keys.iter().any(|&k| input.key_down(k))));
    Held {
        run: key([Key::ArrowRight, Key::D]) - key([Key::ArrowLeft, Key::A]),
        jump: JUMP_KEYS.iter().any(|&k| input.key_down(k)),
    }
}

/// Where the level is on the canvas: the screen point of the canvas's center, the world point
/// there, and how many points a tile is.
#[derive(Clone, Copy)]
struct View {
    origin: Pos2,
    center: Vec2,
    zoom: f32,
}

impl View {
    fn screen(self, p: Vec2) -> Pos2 {
        self.origin + self.screen_vec(p - self.center)
    }

    fn screen_vec(self, v: Vec2) -> egui::Vec2 {
        egui::vec2(v.x, -v.y) * self.zoom
    }

    fn world(self, p: Pos2) -> Vec2 {
        let d = (p - self.origin) / self.zoom;
        self.center + Vec2::new(d.x, -d.y)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// How far `move_and_slide` keeps a character of `size` from what it stands on: the skin,
    /// 1/256 of its size, and 1/16 of that more.
    fn rest(size: f32) -> f32 {
        size / 256.0 * (1.0 + 1.0 / 16.0)
    }

    const STILL: Held = Held {
        run: 0.0,
        jump: false,
    };
    const RIGHT: Held = Held {
        run: 1.0,
        jump: false,
    };
    const LEFT: Held = Held {
        run: -1.0,
        jump: false,
    };

    /// How long a step is, unless the side panel says otherwise.
    const STEP: f32 = 1.0 / RATE as f32;

    /// How many steps `seconds` of play are, unless the side panel says otherwise.
    fn steps(seconds: f32) -> usize {
        (seconds / STEP).round() as usize
    }

    /// Plays `seconds`, with `held` held down.
    fn play_for(game: &mut Platformer, seconds: f32, held: Held) {
        for _ in 0..(seconds * game.rate as f32).round() as usize {
            game.play(held);
        }
    }

    /// Each body, at each rate the side panel offers.
    fn bodies_and_rates() -> impl Iterator<Item = (Body, u32)> {
        [Body::Box, Body::Ball, Body::Capsule]
            .into_iter()
            .flat_map(|body| RATES.map(|rate| (body, rate)))
    }

    /// A game as `body`, played until it has landed at the start.
    fn landed(body: Body) -> Platformer {
        let mut game = Platformer {
            body,
            ..Platformer::default()
        };
        play_for(&mut game, 1.0, STILL);
        assert_eq!(game.contact, Contact::Floor);
        game
    }

    /// A game as `body`, with the character put at `at` and landed.
    fn landed_at(body: Body, at: Vec2) -> Platformer {
        let mut game = Platformer {
            body,
            ..Platformer::default()
        };
        game.put(at);
        play_for(&mut game, 0.5, STILL);
        assert_eq!(game.contact, Contact::Floor, "{body:?}, {}", game.pos);
        game
    }

    /// Presses the jump key, and plays a step with it and `held` held down.
    fn jump(game: &mut Platformer, held: Held) {
        game.since_jump_key = 0.0;
        game.play(Held { jump: true, ..held });
    }

    fn half_size(body: Body) -> Vec2 {
        match body.shape() {
            Shape2d::Box2d(b) => b.half_size,
            Shape2d::Ball(b) => Vec2::splat(b.radius),
            Shape2d::Point(_) => Vec2::ZERO,
            Shape2d::Segment(s) => s.a.abs().max(s.b.abs()),
            Shape2d::Capsule(c) => c.a.abs().max(c.b.abs()) + c.radius,
        }
    }

    #[test]
    fn the_level_is_walled_in() {
        let level = Level::read(MAP);
        assert_eq!((level.width, level.height), (72, 18));
        for x in 0..level.width {
            for y in [0, level.height - 1] {
                assert!(level.cells[y * level.width + x].is_some(), "({x}, {y})");
            }
        }
        for y in 0..level.height {
            for x in [0, level.width - 1] {
                assert!(level.cells[y * level.width + x].is_some(), "({x}, {y})");
            }
        }
        assert_eq!(level.start, Vec2::new(3.5, 2.0));
    }

    #[test]
    fn the_level_can_be_crossed_both_ways() {
        // Running, and jumping whenever something stops it on the floor: up the steps, out of
        // the holes, under the shaft's walls, and onto the first platform on the right. Then
        // back to the start.
        for (body, rate) in bodies_and_rates() {
            let mut game = Platformer {
                rate,
                ..landed(body)
            };
            for (held, goal) in [(RIGHT, 60.0), (LEFT, 4.0)] {
                let there = |x: f32| (x - goal) * held.run >= 0.0;
                for _ in 0..steps(30.0) {
                    if there(game.pos.x) {
                        break;
                    }
                    let blocked = game.last.as_ref().is_some_and(|last| {
                        on_wall(&last.slide) == Some(held.run) && on_floor(&last.slide)
                    });
                    if blocked {
                        jump(&mut game, Held { jump: true, ..held });
                    } else {
                        game.play(Held { jump: true, ..held });
                    }
                }
                let at = game.pos;
                assert!(
                    there(at.x),
                    "{body:?}, {rate}: stuck at {at}, going to {goal}"
                );
            }
        }
    }

    #[test]
    fn it_lands_and_stands_still() {
        for body in [Body::Box, Body::Ball, Body::Capsule] {
            let mut game = landed(body);
            let half = half_size(body);
            let at = game.pos;
            assert!((at.y - (1.0 + half.y + rest(half.min_element()))).abs() < 1e-5);
            for _ in 0..steps(1.0) {
                game.play(STILL);
                assert_eq!(game.pos, at);
                assert_eq!(game.contact, Contact::Floor);
            }
        }
    }

    #[test]
    fn standing_in_slow_motion_it_touches_the_floor_every_step() {
        // As slow as the side panel goes, at 144 fps: a step every 64 frames.
        let mut game = landed(Body::Box);
        for _ in 0..1000 {
            game.advance(1.0 / 144.0 / 64.0, STILL);
            assert_eq!(game.contact, Contact::Floor);
            assert_eq!(game.last().slide.hits().len(), 1);
        }
    }

    #[test]
    fn it_runs_over_the_seams_without_a_bump() {
        for body in [Body::Box, Body::Ball, Body::Capsule] {
            let mut game = landed(body);
            let y = game.pos.y;
            for step in 0..steps(1.0) {
                let x = game.pos.x;
                game.play(RIGHT);
                assert_eq!(game.contact, Contact::Floor, "{body:?}, step {step}");
                assert_eq!(game.pos.y, y, "{body:?}, step {step}");
                assert!(game.pos.x > x, "{body:?}, step {step}");
            }
            assert_eq!(game.vel, Vec2::new(RUN, 0.0), "{body:?}");
            // Seven tiles and more: as far as the steps.
            assert!(game.pos.x > 11.0, "{body:?}, {}", game.pos);
        }
    }

    /// How high a jump from the floor takes the character, at `rate` steps a second, with the
    /// jump key held down for `held` seconds, as the game plays frames `dt` seconds long.
    fn jump_height(rate: u32, dt: f32, held: f32) -> f32 {
        let mut game = Platformer {
            rate,
            ..landed(Body::Box)
        };
        let y = game.pos.y;
        game.since_jump_key = 0.0;
        let mut time = 0.0;
        let mut top = y;
        while time < 1.5 {
            let jump = time < held;
            game.advance(dt, Held { jump, ..STILL });
            time += dt;
            top = top.max(
                game.trail
                    .iter()
                    .map(|&(_, at, _)| at.y)
                    .fold(top, f32::max),
            );
        }
        assert!((game.pos.y - y).abs() < 1e-5, "{} {y}", game.pos.y);
        assert_eq!(game.contact, Contact::Floor);
        top - y
    }

    #[test]
    fn a_jump_is_as_high_every_time() {
        // A little higher with fewer steps, but more than 3 tiles and less than 4.
        let heights = RATES.map(|rate| jump_height(rate, 1.0 / rate as f32, 1.5));
        assert!((3.45..3.5).contains(&heights[3]), "{heights:?}");
        assert!((3.7..3.75).contains(&heights[0]), "{heights:?}");
        assert!(heights.is_sorted_by(|a, b| a > b), "{heights:?}");
        // Whatever the frame rate, and in slow motion.
        let frames = [
            1.0 / 30.0,
            1.0 / 60.0,
            1.0 / 144.0,
            1.0 / 480.0,
            1.0 / 9216.0,
        ];
        for (rate, height) in RATES.into_iter().zip(heights) {
            for dt in frames {
                let at = jump_height(rate, dt, 1.5);
                assert_eq!(at, height, "{rate} steps a second, frames of {dt} s");
            }
        }
    }

    #[test]
    fn a_tap_jumps_lower() {
        let height = jump_height(RATE, STEP, STEP);
        assert!((0.5..1.5).contains(&height), "{height}");
    }

    #[test]
    fn it_jumps_onto_a_ledge_three_tiles_up() {
        // Left of the pyramid of steps, whose top is 3 tiles up at x = 18 to 20.
        let mut game = landed_at(Body::Box, Vec2::new(17.5, 3.8));
        jump(&mut game, STILL);
        play_for(
            &mut game,
            0.3,
            Held {
                jump: true,
                ..RIGHT
            },
        );
        play_for(&mut game, 1.0, STILL);
        assert_eq!(game.contact, Contact::Floor);
        assert!(
            (game.pos.y - (4.75 + rest(0.4))).abs() < 1e-5,
            "{}",
            game.pos
        );
    }

    #[test]
    fn a_low_ceiling_stops_a_jump() {
        // Under the low ceiling, whose underside is at y = 3.
        let mut game = landed_at(Body::Box, Vec2::new(30.5, 1.8));
        jump(&mut game, STILL);
        let mut bumped = false;
        for _ in 0..steps(1.0) {
            game.play(Held {
                jump: true,
                ..STILL
            });
            assert!(game.pos.y + 0.75 < 3.0, "{}", game.pos);
            let mut hits = game.last().slide.hits().iter();
            bumped |= hits.any(|hit| hit.normal == Vec2::NEG_Y);
        }
        assert!(bumped);
        assert_eq!(game.contact, Contact::Floor);
    }

    #[test]
    fn it_slides_down_a_wall_of_tiles_without_catching() {
        for (body, rate) in bodies_and_rates() {
            let mut game = Platformer {
                body,
                rate,
                ..Platformer::default()
            };
            // In the shaft, against its left wall, whose right side is at x = 51.
            game.put(Vec2::new(51.5, 10.0));
            play_for(&mut game, 0.2, LEFT);
            assert_eq!(game.contact, Contact::Wall(-1.0), "{body:?}, {rate}");
            // It slides down at the same speed, past the seams between the wall's tiles, to
            // near the wall's foot at y = 4.
            while game.pos.y > 5.0 {
                let y = game.pos.y;
                game.play(LEFT);
                let at = game.pos;
                assert_eq!(game.contact, Contact::Wall(-1.0), "{body:?}, {rate}: {at}");
                assert_eq!(
                    game.vel,
                    Vec2::new(0.0, -WALL_SLIDE),
                    "{body:?}, {rate}: {at}"
                );
                let fell = y - at.y;
                let step = 1.0 / rate as f32;
                assert!(
                    (fell - WALL_SLIDE * step).abs() < 1e-5,
                    "{body:?}, {rate}: {at}"
                );
            }
        }
    }

    #[test]
    fn it_jumps_off_a_wall_it_is_next_to() {
        for body in [Body::Box, Body::Ball, Body::Capsule] {
            let mut game = Platformer {
                body,
                ..Platformer::default()
            };
            // In the shaft, a tenth of a tile from its left wall, whose right side is at
            // x = 51, falling, and not pushing against it.
            game.put(Vec2::new(51.1 + half_size(body).x, 10.0));
            play_for(&mut game, 0.2, STILL);
            assert_eq!(game.contact, Contact::Air, "{body:?}");
            jump(&mut game, STILL);
            assert_eq!(game.vel, Vec2::new(WALL_JUMP, JUMP), "{body:?}");
            // But not a third of a tile away from it.
            game.put(Vec2::new(51.33 + half_size(body).x, 10.0));
            play_for(&mut game, 0.2, STILL);
            jump(&mut game, STILL);
            assert!(game.vel.y < 0.0, "{body:?}");
        }
    }

    #[test]
    fn of_two_walls_near_it_jumps_off_the_nearer() {
        // A shaft a tile wide, at x = 2 to 3, with 0.1 either side of the box in its middle.
        let level = Level::read(
            "
            #####
            #...#
            ##.##
            ##.##
            ##.##
            #####
            ",
        );
        let near = |x: f32| wall_near(&level, &BOX, Vec2::new(x, 3.0), WALL_NEAR);
        assert_eq!(near(2.45), Some(-1.0));
        assert_eq!(near(2.55), Some(1.0));
        // In the level's shaft, a tile wider, neither is near.
        let level = Level::read(MAP);
        let near = wall_near(&level, &BOX, Vec2::new(52.0, 8.0), WALL_NEAR);
        assert_eq!(near, None);
    }

    #[test]
    fn only_a_wall_beside_its_lower_half_is_near() {
        let level = Level::read(MAP);
        // A twentieth of a tile right of the shaft's left wall, whose right side is at x = 51,
        // and which runs from y = 4 to 12.
        for (body, shape) in [
            (Body::Box, &BOX),
            (Body::Ball, &BALL),
            (Body::Capsule, &CAPSULE),
        ] {
            let x = 51.05 + half_size(body).x;
            let near = |y: f32| wall_near(&level, shape, Vec2::new(x, y), WALL_NEAR);
            // Its center is below the wall's foot: only its upper half is beside it.
            assert_eq!(near(3.8), None, "{body:?}");
            // Its center is beside the wall.
            assert_eq!(near(4.2), Some(-1.0), "{body:?}");
            // Only its bottom is beside the wall, below the wall's top.
            assert_eq!(near(12.2), Some(-1.0), "{body:?}");
            // All of it is above the wall's top.
            assert_eq!(near(12.9), None, "{body:?}");
        }
    }

    #[test]
    fn a_wall_beside_its_head_alone_is_not_jumped_off() {
        let mut game = Platformer::default();
        // Pushing against the foot of the shaft's left wall, at y = 4, with its upper half.
        game.put(Vec2::new(51.41, 3.6));
        play_for(&mut game, 0.05, LEFT);
        assert_eq!(game.contact, Contact::Wall(-1.0), "{}", game.pos);
        jump(&mut game, LEFT);
        assert!(game.vel.y < 0.0, "{}", game.vel);
    }

    #[test]
    fn a_wall_beside_its_head_alone_does_not_slow_its_fall() {
        for (body, rate) in bodies_and_rates() {
            let mut game = Platformer {
                body,
                rate,
                ..Platformer::default()
            };
            // Sliding down the shaft's left wall, whose right side is at x = 51, and whose foot
            // is at y = 4, with nothing under it down to the floor at y = 1.
            game.put(Vec2::new(51.05 + half_size(body).x, 6.0));
            play_for(&mut game, 0.2, LEFT);
            assert_eq!(game.contact, Contact::Wall(-1.0), "{body:?}, {rate}");
            assert_eq!(game.vel.y, -WALL_SLIDE, "{body:?}, {rate}");
            // Once its center is past the wall's foot, gravity pulls it faster than it slides, by
            // half a step's pull or more, though it still pushes against the wall with its upper
            // half. Not before: past the foot within a step, it slides along the wall's corner,
            // which can turn its fall by a rounding.
            let faster = -WALL_SLIDE - 0.5 * GRAVITY / rate as f32;
            let mut pushing_faster = false;
            for _ in 0..rate {
                let (y, contact) = (game.pos.y, game.contact);
                game.play(LEFT);
                if game.contact == Contact::Floor {
                    break;
                }
                let at = game.pos;
                if game.vel.y < faster {
                    assert!(y < 4.0, "{body:?}, {rate}: from {y} to {at}");
                    pushing_faster |= contact == Contact::Wall(-1.0);
                }
            }
            assert!(pushing_faster, "{body:?}, {rate}: {}", game.pos);
        }
    }

    #[test]
    fn wall_jumps_climb_the_shaft() {
        for (body, rate) in bodies_and_rates() {
            // At the bottom of the shaft, between x = 51 and 53.
            let mut game = Platformer {
                rate,
                ..landed_at(body, Vec2::new(52.0, 1.8))
            };
            // Jumps toward the right wall, then off each wall it reaches toward the other.
            // Higher up, it keeps to the left wall, whose top is at y = 12, and jumps off it
            // back onto it until it's level with the top, then onto the ledge left of the
            // shaft. The right wall ends lower, at y = 11.
            let mut toward = 1.0;
            jump(
                &mut game,
                Held {
                    run: toward,
                    jump: true,
                },
            );
            for _ in 0..steps(4.0) {
                if game.contact == Contact::Floor && game.pos.y > 12.0 {
                    break;
                }
                if game.contact == Contact::Wall(toward) && game.pos.y < 12.0 {
                    toward = if game.pos.y < 7.0 { -toward } else { -1.0 };
                    jump(
                        &mut game,
                        Held {
                            run: toward,
                            jump: true,
                        },
                    );
                } else {
                    game.play(Held {
                        run: toward,
                        jump: true,
                    });
                }
            }
            let at = game.pos;
            assert_eq!(game.contact, Contact::Floor, "{body:?}, {rate}: {at}");
            assert!(at.x < 51.0 && at.y > 12.0, "{body:?}, {rate}: {at}");
        }
    }

    #[test]
    fn a_long_drop_lands_on_a_floor_a_tile_thick() {
        let mut game = Platformer::default();
        // Over the floor with the holes in it, whose top is at y = 2.
        game.put(Vec2::new(38.5, 16.0));
        let mut fastest = 0.0f32;
        for _ in 0..steps(2.0) {
            game.play(STILL);
            fastest = fastest.max(-game.vel.y);
        }
        assert_eq!(fastest, MAX_FALL);
        assert_eq!(game.contact, Contact::Floor);
        assert!(
            (game.pos.y - (2.75 + rest(0.4))).abs() < 1e-5,
            "{}",
            game.pos
        );
    }

    #[test]
    fn it_runs_into_a_hole_a_tile_wide_and_jumps_out() {
        // On the floor with the holes in it, left of the first, at x = 40 to 41.
        let mut game = landed_at(Body::Box, Vec2::new(38.5, 2.8));
        let slow = Held {
            run: 0.2,
            jump: false,
        };
        play_for(&mut game, 2.0, slow);
        // In the hole, against its right side.
        assert!(game.pos.y < 2.0, "{}", game.pos);
        assert!((40.0..41.0).contains(&game.pos.x), "{}", game.pos);
        // Out, onto the floor between it and the next hole, at x = 41 to 43.
        jump(&mut game, RIGHT);
        play_for(
            &mut game,
            0.2,
            Held {
                jump: true,
                ..RIGHT
            },
        );
        play_for(
            &mut game,
            1.0,
            Held {
                jump: true,
                ..STILL
            },
        );
        assert_eq!(game.contact, Contact::Floor);
        assert!(
            (41.0..43.0).contains(&game.pos.x) && game.pos.y > 2.0,
            "{}",
            game.pos
        );
    }

    #[test]
    fn put_into_the_tiles_it_moves_out() {
        let mut game = Platformer::default();
        // Its bottom half in the floor.
        game.put(Vec2::new(8.5, 1.0));
        assert!(
            (game.pos.y - (1.75 + rest(0.4))).abs() < 1e-5,
            "{}",
            game.pos
        );
        assert!(game.last().slide.hits().is_empty());
    }

    #[test]
    fn only_the_tiles_near_its_path_are_cast_against() {
        let level = Level::read(MAP);
        // In the open, nowhere near a tile.
        assert_eq!(
            level.tiles_near(Vec2::new(25.0, 9.0), Vec2::ZERO).count(),
            0
        );
        // On the floor, under the stack of one-way platforms at x = 6 to 11: the five tiles under
        // it, and three of the lowest platform's, which it isn't cast against, as it's below them.
        let on_floor = Vec2::new(10.5, 1.8);
        let near = level.tiles_near(on_floor, Vec2::ZERO);
        assert_eq!(near.clone().filter(|tile| !tile.one_way).count(), 5);
        assert_eq!(near.filter(|tile| tile.one_way).count(), 3);
        assert_eq!(obstacles(&level, &BOX, on_floor, Vec2::ZERO).count(), 5);
        // On that platform, whose top is at y = 4, it is, but not the next one up.
        let on_platform = Vec2::new(10.5, 4.8);
        let tiles = obstacles(&level, &BOX, on_platform, Vec2::ZERO);
        let tops: Vec<f32> = tiles.filter(|tile| tile.one_way).map(Tile::top).collect();
        assert_eq!(tops, [4.0; 3]);
        // A move takes in the tiles along it.
        let moving = level.tiles_near(Vec2::new(10.5, 1.8), Vec2::new(4.0, 0.0));
        assert!(moving.clone().any(|tile| tile.at == Vec2::new(14.5, 1.5)));
        // Past the level's edges, none.
        let past = level.tiles_near(Vec2::new(100.0, 100.0), Vec2::ZERO);
        assert_eq!(past.count(), 0);
    }

    #[test]
    fn the_side_panel_shows_all_the_collision_code() {
        let code = collision_code();
        assert!(code.starts_with("pub fn step("), "{code}");
        assert!(
            code.contains("\n}\n\n/// The tiles that can stop"),
            "{code}"
        );
        assert!(
            code.contains("\n}\n\n/// Whether something below"),
            "{code}"
        );
        assert!(
            code.contains("\n}\n\n/// Which way the nearer wall"),
            "{code}"
        );
        assert!(
            code.ends_with("(left.min(right) <= 1.0).then_some(side)\n}"),
            "{code}"
        );
    }

    /// How high the character stands on what has its top at `top`.
    fn standing_on(body: Body, top: f32) -> f32 {
        let half = half_size(body);
        top + half.y + rest(half.min_element())
    }

    #[test]
    fn it_jumps_up_through_each_platform_and_lands_on_it() {
        for (body, rate) in bodies_and_rates() {
            // Under the stack of one-way platforms, at x = 6 to 11, whose tops are 3 apart, at
            // y = 4 to 13.
            let mut game = Platformer {
                rate,
                ..landed_at(body, Vec2::new(8.5, 1.8))
            };
            for top in [4.0, 7.0, 10.0, 13.0] {
                jump(
                    &mut game,
                    Held {
                        jump: true,
                        ..STILL
                    },
                );
                let mut through = false;
                for _ in 0..rate {
                    game.play(Held {
                        jump: true,
                        ..STILL
                    });
                    let at = game.pos;
                    let hits = game.last().slide.hits();
                    assert!(
                        hits.iter().all(|hit| hit.normal == Vec2::Y),
                        "{body:?}, {rate}: {at}, {hits:?}"
                    );
                    through |= game.pos.y > top;
                    if through && game.contact == Contact::Floor {
                        break;
                    }
                }
                let at = game.pos;
                assert_eq!(game.contact, Contact::Floor, "{body:?}, {rate}: {at}");
                assert!(
                    (at.y - standing_on(body, top)).abs() < 1e-5,
                    "{body:?}, {rate}: {at}, onto {top}"
                );
                let last = game.last();
                let tile = last.tiles[last.slide.hits()[0].obstacle];
                assert!(tile.one_way, "{body:?}, {rate}: {at}, {tile:?}");
            }
        }
    }

    #[test]
    fn it_runs_along_a_platform_and_falls_off_its_end() {
        for body in [Body::Box, Body::Ball, Body::Capsule] {
            // On the stack's lowest platform, whose top is at y = 4, from x = 6 to 11.
            let mut game = landed_at(body, Vec2::new(6.8, 4.8));
            let y = game.pos.y;
            assert!((y - standing_on(body, 4.0)).abs() < 1e-5, "{body:?}, {y}");
            // Over its seams, as along the floor, and past its end, down onto the floor.
            while game.pos.x < 10.5 {
                game.play(RIGHT);
                assert_eq!(game.contact, Contact::Floor, "{body:?}: {}", game.pos);
                assert_eq!(game.pos.y, y, "{body:?}: {}", game.pos);
            }
            play_for(&mut game, 0.2, RIGHT);
            play_for(&mut game, 1.0, STILL);
            assert_eq!(game.contact, Contact::Floor, "{body:?}: {}", game.pos);
            let at = game.pos;
            assert!(
                (at.y - standing_on(body, 1.0)).abs() < 1e-5,
                "{body:?}: {at}"
            );
        }
    }

    #[test]
    fn a_platform_is_no_wall() {
        let level = Level::read(MAP);
        for body in [Body::Box, Body::Ball, Body::Capsule] {
            // Beside the left end of the stack's lowest platform, at x = 6, a twentieth of a tile
            // from it, level with it: its lower half reaches the platform's end.
            let x = 5.95 - half_size(body).x;
            let near = wall_near(&level, body.shape(), Vec2::new(x, 4.0), WALL_NEAR);
            assert_eq!(near, None, "{body:?}");
            // Rising beside it, and pushing into its end, it goes on through, and lands on it.
            let mut game = Platformer {
                body,
                ..Platformer::default()
            };
            game.put(Vec2::new(x, 3.0));
            game.vel = Vec2::new(0.0, 16.0);
            for _ in 0..steps(0.25) {
                game.play(RIGHT);
                assert_ne!(game.contact, Contact::Wall(1.0), "{body:?}: {}", game.pos);
            }
            play_for(&mut game, 1.0, STILL);
            let at = game.pos;
            assert!(at.x > 6.0, "{body:?}: {at}");
            assert_eq!(game.contact, Contact::Floor, "{body:?}: {at}");
            assert!(
                (at.y - standing_on(body, 4.0)).abs() < 1e-5,
                "{body:?}: {at}"
            );
        }
    }

    #[test]
    fn a_fall_as_fast_as_it_goes_lands_on_a_platform() {
        // A shaft 3 tiles wide, with a one-way platform 15 tiles down, whose top is at y = 4.
        let mut map = String::from("#####\n");
        map.extend(std::iter::repeat_n("#...#\n", 15));
        map.push_str("#---#\n#...#\n#...#\n#####\n");
        for (body, rate) in bodies_and_rates() {
            let mut game = Platformer {
                level: Level::read(&map),
                body,
                rate,
                ..Platformer::default()
            };
            game.put(Vec2::new(2.5, 17.0));
            let mut fastest = 0.0f32;
            for _ in 0..rate * 2 {
                game.play(STILL);
                fastest = fastest.max(-game.vel.y);
            }
            assert_eq!(fastest, MAX_FALL, "{body:?}, {rate}");
            let at = game.pos;
            assert_eq!(game.contact, Contact::Floor, "{body:?}, {rate}: {at}");
            assert!(
                (at.y - standing_on(body, 4.0)).abs() < 1e-5,
                "{body:?}, {rate}: {at}"
            );
        }
    }

    #[test]
    fn the_camera_stays_in_the_level() {
        let size = Vec2::new(72.0, 18.0);
        let half = Vec2::new(10.0, 9.0);
        assert_eq!(aim(Vec2::new(3.0, 2.0), half, size), Vec2::new(10.0, 9.0));
        assert_eq!(aim(Vec2::new(40.0, 2.0), half, size), Vec2::new(40.0, 9.0));
        assert_eq!(aim(Vec2::new(70.0, 2.0), half, size), Vec2::new(62.0, 9.0));
        // Wider than the level: its middle.
        let wide = Vec2::new(50.0, 9.0);
        assert_eq!(aim(Vec2::new(3.0, 2.0), wide, size), Vec2::new(36.0, 9.0));
    }
}
