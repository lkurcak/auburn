//! A bullet hell to play: thousands of fast bullets, every one cast against the ship every
//! frame, with what that costs on screen.
//!
//! [`step`] and [`hits`] are all the collision code the game has. The rest is the boss's
//! patterns, the controls, and the drawing.

use auburn2d::prelude::*;
use eframe::egui::{
    self, Align2, Color32, FontId, Key, Pos2, Rect, Sense, Stroke, TextureFilter, TextureOptions,
};
use std::collections::VecDeque;
use std::f32::consts::{PI, TAU};
use std::hint::black_box;
use std::sync::LazyLock;
use std::time::Duration;
use web_time::Instant;

/// The page's URL after the `#` that opens the bullet hell.
pub const LINK: &str = "bullet-hell";

/// Half the arena's size, in world units. It's centered on the origin, with y up.
const ARENA: Vec2 = Vec2::new(8.0, 6.0);
/// How far outside the arena a bullet goes before it's taken away.
const MARGIN: f32 = 0.5;
/// The ship's hitbox: only the dot at its center is hit.
const HITBOX: Ball = Ball::new(0.08);
/// How far the ship's center stays inside the arena's edge.
const SHIP_MARGIN: f32 = 0.25;
/// How fast the ship moves, in world units a second, and with Shift held.
const SHIP_SPEED: f32 = 7.0;
const FOCUSED_SPEED: f32 = 2.5;
const SHIP_START: Vec2 = Vec2::new(0.0, -4.5);
/// How long each of the boss's phases lasts, in seconds. It fires two patterns in each.
const PHASE: f64 = 8.0;
/// How many bullets the boss fires and how fast they fly, unless the side panel says otherwise.
const DENSITY: f32 = 3.0;
const SPEED: f32 = 1.0;
/// The most bullets at once, however dense they're set.
const MAX_BULLETS: usize = 250_000;
/// How long a frame can be, in seconds, as the game sees it: after the tab was in the
/// background, say. The casts would catch every hit, but the player couldn't dodge.
const MAX_DT: f32 = 0.1;
/// How long one timing of the casts lasts, every how many seconds there's one, and how many
/// seconds of timings and frames the stats average over. A browser's clock ticks only every
/// 0.1 to 1 ms, more than the casts take in a frame, so they're timed apart, over and over.
const TIMING: Duration = Duration::from_millis(4);
/// How many casts a timing makes, at least, between looks at the clock.
const CASTS_A_LOOK: usize = 1024;
const TIME_EVERY: f64 = 0.5;
const WINDOW: f64 = 2.0;
/// How long the ship flashes after a hit, in seconds.
const FLASH: f64 = 0.3;

const SMALL: f32 = 0.07;
const MEDIUM: f32 = 0.12;
const LARGE: f32 = 0.25;

const PINK: Color32 = Color32::from_rgb(255, 80, 160);
const VIOLET: Color32 = Color32::from_rgb(170, 110, 255);
const CYAN: Color32 = Color32::from_rgb(70, 200, 255);
const YELLOW: Color32 = Color32::from_rgb(255, 210, 70);
const GREEN: Color32 = Color32::from_rgb(110, 230, 150);
const ORANGE: Color32 = Color32::from_rgb(255, 140, 50);
const ROSE: Color32 = Color32::from_rgb(255, 120, 120);
const SHIP: Color32 = Color32::from_rgb(150, 190, 255);
const HIT: Color32 = Color32::from_rgb(255, 70, 70);
const TEXT: Color32 = Color32::from_gray(230);

#[derive(Clone, Copy, Debug)]
pub struct Bullet {
    pub pos: Vec2,
    pub vel: Vec2,
    pub ball: Ball,
    pub color: Color32,
}

/// Moves the bullets on by `dt`, and takes away those that hit the ship on the way: how many
/// did. The ship is at `ship`, and moves at `vel` meanwhile.
pub fn step(bullets: &mut Vec<Bullet>, ship: Vec2, vel: Vec2, dt: f32) -> usize {
    let before = bullets.len();
    bullets.retain_mut(|b| {
        let hit = hits(b, ship, vel, dt);
        b.pos += b.vel * dt;
        !hit
    });
    before - bullets.len()
}

/// Whether bullet `b` hits the ship within `dt`. It's cast
/// along its path as the ship sees it, so that it can't go
/// through the ship between frames, however fast either moves.
pub fn hits(b: &Bullet, ship: Vec2, vel: Vec2, dt: f32) -> bool {
    let path = (b.vel - vel) * dt;
    let toi = b.ball.at(&b.pos).toi(&HITBOX.at(&ship), path);
    toi.is_some_and(|t| t <= 1.0)
}

/// [`step`]'s and [`hits`]'s code, as the side panel shows it.
fn collision_code() -> &'static str {
    static CODE: LazyLock<String> = LazyLock::new(|| {
        // A checkout on Windows may end its lines with "\r\n".
        let source = include_str!("bullet_hell.rs").replace("\r\n", "\n");
        let start = source.find("pub fn step(").expect("step is in this file");
        let hits = source.find("pub fn hits(").expect("hits is in this file");
        let end = hits + source[hits..].find("\n}").expect("hits ends") + 2;
        source[start..end].to_owned()
    });
    &CODE
}

/// The boss's patterns. It fires two at a time, a pair to a phase.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Pattern {
    Spiral,
    CounterSpiral,
    Ring,
    Fan,
    Rain,
    BigSpiral,
    Flower,
    Stream,
}

impl Pattern {
    const ALL: [Self; 8] = [
        Self::Spiral,
        Self::CounterSpiral,
        Self::Ring,
        Self::Fan,
        Self::Rain,
        Self::BigSpiral,
        Self::Flower,
        Self::Stream,
    ];

    /// The phase it's fired in, of four.
    fn phase(self) -> u64 {
        match self {
            Self::Spiral | Self::CounterSpiral => 0,
            Self::Ring | Self::Fan => 1,
            Self::Rain | Self::BigSpiral => 2,
            Self::Flower | Self::Stream => 3,
        }
    }

    /// Every how many seconds it fires a volley.
    fn period(self) -> f64 {
        match self {
            Self::Spiral => 1.0 / 24.0,
            Self::CounterSpiral => 1.0 / 12.0,
            Self::Ring => 0.25,
            Self::Fan => 0.5,
            Self::Rain | Self::Stream => 1.0 / 30.0,
            Self::BigSpiral => 0.12,
            Self::Flower => 0.15,
        }
    }
}

/// The volleys fired every `period` seconds after `from` until `to`: each one's number, and
/// when it's fired.
fn volleys(from: f64, to: f64, period: f64) -> impl Iterator<Item = (u64, f64)> {
    let first = (from / period).floor() as u64 + 1;
    let last = (to / period).floor() as u64;
    (first..=last).map(move |k| (k, k as f64 * period))
}

/// Where the boss is at `time`.
fn boss(time: f64) -> Vec2 {
    let x = 3.5 * (0.37 * time).sin();
    let y = 3.6 + 0.6 * (0.71 * time).sin();
    Vec2::new(x as f32, y as f32)
}

/// Which of the four phases the boss is in at `time`.
fn phase(time: f64) -> u64 {
    (time / PHASE) as u64 % 4
}

/// SplitMix64: the rain's and the stream's randomness, the same on every run.
struct Rng(u64);

impl Rng {
    /// A number from 0 up to 1.
    fn next(&mut self) -> f32 {
        self.0 = self.0.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        z ^= z >> 31;
        (z >> 40) as f32 / (1u64 << 24) as f32
    }

    fn range(&mut self, lo: f32, hi: f32) -> f32 {
        lo + (hi - lo) * self.next()
    }
}

/// [`hits`] timed over every bullet, as many times over as took [`TIMING`].
struct Timing {
    /// When, in seconds of egui's clock.
    at: f64,
    seconds: f64,
    passes: usize,
    bullets: usize,
}

/// A frame the game played: when, in seconds of egui's clock, and the CPU time of the one
/// before, in seconds, if eframe knows it.
struct Frame {
    at: f64,
    cpu: Option<f64>,
}

pub struct BulletHell {
    ship: Vec2,
    /// The ship's velocity over the last frame.
    vel: Vec2,
    bullets: Vec<Bullet>,
    /// Seconds played, which the patterns are timed by.
    time: f64,
    rng: Rng,
    /// How many bullets the boss fires and how fast they fly, next to its defaults.
    density: f32,
    speed: f32,
    paused: bool,
    times_hit: usize,
    /// Seconds played since the last hit, and the most there have been.
    since_hit: f64,
    best: f64,
    /// When the ship was last hit, in seconds played.
    hit_at: Option<f64>,
    /// The timings and the frames of the last [`WINDOW`] seconds.
    timings: VecDeque<Timing>,
    frames: VecDeque<Frame>,
    /// How long the last frame spent timing the casts, in seconds, which isn't the game's.
    timed: f64,
    texture: Option<egui::TextureHandle>,
}

impl Default for BulletHell {
    fn default() -> Self {
        Self {
            ship: SHIP_START,
            vel: Vec2::ZERO,
            bullets: Vec::new(),
            time: 0.0,
            rng: Rng(0),
            density: DENSITY,
            speed: SPEED,
            paused: false,
            times_hit: 0,
            since_hit: 0.0,
            best: 0.0,
            hit_at: None,
            timings: VecDeque::new(),
            frames: VecDeque::new(),
            timed: 0.0,
            texture: None,
        }
    }
}

impl BulletHell {
    /// Starts over, at the same density and speed.
    fn restart(&mut self) {
        *self = Self {
            density: self.density,
            speed: self.speed,
            texture: self.texture.take(),
            ..Self::default()
        };
    }

    /// Plays `dt` seconds, with the ship moving by `moved` if the arena lets it: steps the
    /// bullets, and fires the boss's volleys.
    fn play(&mut self, dt: f32, moved: Vec2) {
        let edge = ARENA - SHIP_MARGIN;
        let next = (self.ship + moved).clamp(-edge, edge);
        self.vel = (next - self.ship) / dt;
        let hits = step(&mut self.bullets, self.ship, self.vel, dt);
        self.ship = next;

        let from = self.time;
        self.time += f64::from(dt);
        if hits > 0 {
            self.times_hit += hits;
            self.since_hit = 0.0;
            self.hit_at = Some(self.time);
        } else {
            self.since_hit += f64::from(dt);
            self.best = self.best.max(self.since_hit);
        }
        let out = ARENA + MARGIN;
        self.bullets.retain(|b| b.pos.abs().cmple(out).all());
        self.fire(from, self.time);
    }

    /// Fires the volleys after `from` until `to`, each moved on to `to` from when it's fired.
    fn fire(&mut self, from: f64, to: f64) {
        for pattern in Pattern::ALL {
            for (k, at) in volleys(from, to, pattern.period()) {
                if phase(at) == pattern.phase() && self.bullets.len() < MAX_BULLETS {
                    self.volley(pattern, k, at, (to - at) as f32);
                }
            }
        }
    }

    /// Fires `pattern`'s `k`th volley, at time `at`, moved on by `ahead` seconds.
    fn volley(&mut self, pattern: Pattern, k: u64, at: f64, ahead: f32) {
        let from = boss(at);
        let aim = (self.ship - from).to_angle();
        let density = self.density;
        let count = |base: f32| (base * density).round().max(1.0) as usize;
        let mut shots: Vec<(Vec2, Vec2, f32, Color32)> = Vec::new();
        let mut ring = |n: usize, turn: f32, speed: &dyn Fn(f32) -> f32, radius, color| {
            for j in 0..n {
                let angle = turn + j as f32 * TAU / n as f32;
                shots.push((from, Vec2::from_angle(angle) * speed(angle), radius, color));
            }
        };
        let turn = |by: f32| (k as f32 * by) % TAU;
        match pattern {
            Pattern::Spiral => ring(count(10.0), turn(0.13), &|_| 4.5, SMALL, PINK),
            Pattern::CounterSpiral => ring(count(10.0), -turn(0.09), &|_| 3.2, MEDIUM, VIOLET),
            Pattern::Ring => {
                let n = count(64.0);
                let half = if k.is_multiple_of(2) {
                    0.0
                } else {
                    PI / n as f32
                };
                ring(n, half, &|_| 3.5, MEDIUM, CYAN);
            }
            Pattern::BigSpiral => ring(count(4.0), turn(0.31), &|_| 2.4, LARGE, ORANGE),
            Pattern::Flower => {
                let petals = |angle: f32| 3.0 * (1.0 + 0.45 * (5.0 * angle).sin());
                ring(count(36.0), turn(0.05), &petals, SMALL, ROSE);
            }
            Pattern::Fan => {
                let n = count(9.0);
                for j in 0..n {
                    let angle = aim + 0.8 * (j as f32 / (n - 1).max(1) as f32 - 0.5);
                    shots.push((from, Vec2::from_angle(angle) * 9.0, SMALL, YELLOW));
                }
            }
            Pattern::Stream => {
                for _ in 0..count(1.0) {
                    let angle = aim + self.rng.range(-0.06, 0.06);
                    shots.push((from, Vec2::from_angle(angle) * 13.0, SMALL, YELLOW));
                }
            }
            Pattern::Rain => {
                for _ in 0..count(10.0) {
                    let at = Vec2::new(self.rng.range(-ARENA.x, ARENA.x), ARENA.y + MARGIN);
                    let vel = Vec2::new(self.rng.range(-1.0, 1.0), -self.rng.range(6.0, 12.0));
                    shots.push((at, vel, SMALL, GREEN));
                }
            }
        }
        for (pos, vel, radius, color) in shots {
            let vel = vel * self.speed;
            self.bullets.push(Bullet {
                pos: pos + vel * ahead,
                vel,
                ball: Ball::new(radius),
                color,
            });
        }
    }

    /// Times [`hits`] over every bullet as they are now, with the ship as it moved over the
    /// last frame, as many times over as take [`TIMING`]: `None` if there are no bullets.
    fn time_hits(&self, dt: f32, at: f64) -> Option<Timing> {
        if self.bullets.is_empty() {
            return None;
        }
        // Times over between looks at the clock, which can take longer than a cast.
        let batch = CASTS_A_LOOK.div_ceil(self.bullets.len());
        // Start as the clock ticks, so that the time it gives is the time taken: a browser's
        // ticks only every 0.1 to 1 ms.
        let before = Instant::now();
        let mut started = Instant::now();
        while started == before {
            started = Instant::now();
        }
        let (mut passes, mut hit) = (0, 0);
        loop {
            for _ in 0..batch {
                // So that the compiler doesn't cast them only once.
                let bullets = black_box(&self.bullets);
                for b in bullets {
                    hit += usize::from(hits(b, self.ship, self.vel, dt));
                }
            }
            passes += batch;
            let took = started.elapsed();
            if took >= TIMING {
                black_box(hit);
                return Some(Timing {
                    at,
                    seconds: took.as_secs_f64(),
                    passes,
                    bullets: self.bullets.len(),
                });
            }
        }
    }

    /// The keys that aren't held down: pause and restart. Called before the side panel, so
    /// that the arrow keys go to the ship, not to the panel's focused widget.
    pub fn keys(&mut self, ctx: &egui::Context) {
        if ctx.text_edit_focused() {
            return;
        }
        let (pause, restart, steer) = ctx.input(|i| {
            let steer = [
                Key::ArrowLeft,
                Key::ArrowRight,
                Key::ArrowUp,
                Key::ArrowDown,
            ];
            let steer = steer.iter().any(|&key| i.key_down(key));
            (i.key_pressed(Key::P), i.key_pressed(Key::R), steer)
        });
        if pause {
            self.paused = !self.paused;
        }
        if restart {
            self.restart();
        }
        if steer {
            ctx.memory_mut(|memory| {
                if let Some(id) = memory.focused() {
                    memory.surrender_focus(id);
                }
                memory.move_focus(egui::FocusDirection::None);
            });
        }
    }

    pub fn side_panel(&mut self, ui: &mut egui::Ui) {
        ui.label(
            "Thousands of bullets, and every one is cast against the ship every frame, so \
             that none goes through it between two frames, however fast.",
        );
        ui.add_space(4.0);
        egui::Grid::new("bullet hell")
            .num_columns(2)
            .show(ui, |ui| {
                ui.label("Density");
                let density = egui::Slider::new(&mut self.density, 0.25..=64.0).logarithmic(true);
                ui.add(density);
                ui.end_row();
                ui.label("Speed");
                ui.add(egui::Slider::new(&mut self.speed, 0.25..=8.0).logarithmic(true));
                ui.end_row();
            });
        ui.horizontal(|ui| {
            if ui
                .button(if self.paused { "Play" } else { "Pause" })
                .clicked()
            {
                self.paused = !self.paused;
            }
            if ui.button("Restart").clicked() {
                self.restart();
            }
            if ui.button("Defaults").clicked() {
                (self.density, self.speed) = (DENSITY, SPEED);
            }
        });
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
                    "Arrow keys or WASD to move, and Shift to move slowly. Or drag anywhere.",
                    "Only the white dot at the ship's center is hit. A hit takes the bullet \
                     away, and counts.",
                    "P pauses, and R starts over.",
                    "Density and Speed change what the boss fires next.",
                    "The casts are timed apart, twice a second, over the bullets as they are. \
                     The numbers on the canvas are averages over the last two seconds.",
                ] {
                    ui.label(line);
                }
            });
    }

    pub fn canvas(&mut self, ui: &mut egui::Ui, cpu: Option<f32>) {
        let (response, painter) = ui.allocate_painter(ui.available_size(), Sense::drag());
        let view = View::fit(response.rect);
        let (dt, now) = ui.input(|i| (i.stable_dt.min(MAX_DT), i.time));
        // eframe's CPU time is of the frame before, which may have timed the casts.
        let cpu = cpu.map(|cpu| f64::from(cpu) - self.timed);
        self.timed = 0.0;
        if !self.paused && dt > 0.0 {
            let mut moved = view.world_vec(response.drag_delta());
            if !ui.ctx().text_edit_focused() {
                moved += ui.input(steering) * dt;
            }
            self.play(dt, moved);
            self.frames.push_back(Frame { at: now, cpu });
            let last = self.timings.back().map_or(f64::NEG_INFINITY, |t| t.at);
            if now - last >= TIME_EVERY {
                let begun = Instant::now();
                self.timings.extend(self.time_hits(dt, now));
                self.timed = begun.elapsed().as_secs_f64();
            }
            while self.frames.front().is_some_and(|f| f.at < now - WINDOW) {
                self.frames.pop_front();
            }
            while self.timings.front().is_some_and(|t| t.at < now - WINDOW) {
                self.timings.pop_front();
            }
        }
        self.paint(ui.ctx(), &painter, view);
        ui.ctx().request_repaint();
    }

    fn paint(&mut self, ctx: &egui::Context, painter: &egui::Painter, view: View) {
        let arena = Rect::from_two_pos(view.screen(-ARENA), view.screen(ARENA));
        painter.rect_filled(arena, 0.0, Color32::from_gray(12));
        let painter = painter.with_clip_rect(arena);

        let from = boss(self.time);
        let boss_color = [PINK, CYAN, GREEN, ROSE][phase(self.time) as usize];
        let center = view.screen(from);
        painter.circle_stroke(center, 0.45 * view.zoom, Stroke::new(2.0, boss_color));
        for j in 0..5 {
            let angle = self.time as f32 * 1.7 + j as f32 * TAU / 5.0;
            let tip = view.screen(from + Vec2::from_angle(angle) * 0.35);
            painter.line_segment([center, tip], Stroke::new(1.5, boss_color));
        }

        let texture = self.texture.get_or_insert_with(|| {
            let options = TextureOptions::LINEAR.with_mipmap_mode(Some(TextureFilter::Linear));
            ctx.load_texture("bullet", disk(), options)
        });
        let mut mesh = egui::Mesh::with_texture(texture.id());
        mesh.reserve_vertices(8 * self.bullets.len());
        mesh.reserve_triangles(4 * self.bullets.len());
        let uv = Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0));
        for b in &self.bullets {
            let (center, radius) = (view.screen(b.pos), b.ball.radius * view.zoom * DISK_EDGE);
            let quad = |r: f32| Rect::from_center_size(center, egui::Vec2::splat(2.0 * r));
            mesh.add_rect_with_uv(quad(radius), uv, b.color);
            mesh.add_rect_with_uv(quad(0.55 * radius), uv, Color32::WHITE);
        }
        painter.add(mesh);

        let hit = self.hit_at.is_some_and(|at| self.time - at < FLASH);
        let color = if hit { HIT } else { SHIP };
        let hull = [(0.0, 0.38), (-0.25, -0.22), (0.0, -0.1), (0.25, -0.22)]
            .map(|(x, y)| view.screen(self.ship + Vec2::new(x, y)));
        painter.add(egui::Shape::closed_line(
            hull.to_vec(),
            Stroke::new(1.5, color),
        ));
        let radius = HITBOX.radius * view.zoom;
        let ship = view.screen(self.ship);
        painter.circle(ship, radius, Color32::WHITE, Stroke::new(1.0, HIT));

        self.paint_stats(&painter, arena);
        if self.paused {
            let font = FontId::proportional(22.0);
            let text = "Paused: P to play";
            painter.text(arena.center(), Align2::CENTER_CENTER, text, font, TEXT);
        }
    }

    fn paint_stats(&self, painter: &egui::Painter, arena: Rect) {
        let mut lines = vec![format!("{} bullets", thousands(self.bullets.len()))];
        let seconds: f64 = self.timings.iter().map(|t| t.seconds).sum();
        let passes: usize = self.timings.iter().map(|t| t.passes).sum();
        let casts: usize = self.timings.iter().map(|t| t.passes * t.bullets).sum();
        if passes > 0 {
            lines.push(format!(
                "cast in {:.1} µs a frame, {:.1} ns each",
                seconds / passes as f64 * 1e6,
                seconds / casts as f64 * 1e9,
            ));
        }
        let cpu: Vec<f64> = self.frames.iter().filter_map(|f| f.cpu).collect();
        if let (Some(first), Some(last)) = (self.frames.front(), self.frames.back())
            && last.at > first.at
            && !cpu.is_empty()
        {
            lines.push(format!(
                "frame: {:.1} ms of CPU, at {:.0} fps",
                cpu.iter().sum::<f64>() / cpu.len() as f64 * 1e3,
                (self.frames.len() - 1) as f64 / (last.at - first.at),
            ));
        }
        if cfg!(debug_assertions) {
            lines.push("a debug build: cargo run --release for real times".into());
        }
        let at = arena.left_top() + egui::vec2(10.0, 8.0);
        label(painter, at, Align2::LEFT_TOP, lines.join("\n"));

        let mut score = format!("{:.1} s without a hit", self.since_hit);
        if self.best > self.since_hit {
            score += &format!(", best {:.1} s", self.best);
        }
        score += &format!("\n{} hits", thousands(self.times_hit));
        let at = arena.right_top() + egui::vec2(-10.0, 8.0);
        label(painter, at, Align2::RIGHT_TOP, score);
    }
}

/// Text on the canvas, on a dark backing that the bullets don't show through.
pub(crate) fn label(painter: &egui::Painter, at: Pos2, align: Align2, text: String) {
    let galley = painter.layout_no_wrap(text, FontId::monospace(13.0), TEXT);
    let rect = align.anchor_size(at, galley.size());
    let backing = Color32::from_black_alpha(200);
    painter.rect_filled(rect.expand(4.0), 3.0, backing);
    painter.galley(rect.min, galley, TEXT);
}

/// Where the arena is on the canvas: its center, and how many points a world unit is.
#[derive(Clone, Copy)]
struct View {
    center: Pos2,
    zoom: f32,
}

impl View {
    /// The whole arena, as large as fits in `rect`.
    fn fit(rect: Rect) -> Self {
        let zoom = (rect.width() / (2.0 * ARENA.x)).min(rect.height() / (2.0 * ARENA.y));
        Self {
            center: rect.center(),
            zoom: 0.96 * zoom.max(1e-3),
        }
    }

    fn screen(self, p: Vec2) -> Pos2 {
        self.center + egui::vec2(p.x, -p.y) * self.zoom
    }

    fn world_vec(self, v: egui::Vec2) -> Vec2 {
        Vec2::new(v.x, -v.y) / self.zoom
    }
}

/// The velocity the keys held down steer the ship at.
fn steering(input: &egui::InputState) -> Vec2 {
    let key = |keys: [Key; 2]| f32::from(u8::from(keys.iter().any(|&k| input.key_down(k))));
    let x = key([Key::ArrowRight, Key::D]) - key([Key::ArrowLeft, Key::A]);
    let y = key([Key::ArrowUp, Key::W]) - key([Key::ArrowDown, Key::S]);
    let speed = if input.modifiers.shift {
        FOCUSED_SPEED
    } else {
        SHIP_SPEED
    };
    Vec2::new(x, y).normalize_or_zero() * speed
}

/// The size of [`disk`] in pixels, and how far its edge is from its center, as a part of half
/// its size.
const DISK: usize = 32;
const DISK_EDGE: f32 = 16.0 / 15.5;

/// A white disk, with a smooth edge [`DISK_EDGE`] in: a bullet's texture, which its color
/// tints.
fn disk() -> egui::ColorImage {
    let half = DISK as f32 / 2.0;
    let pixels = (0..DISK * DISK)
        .map(|i| {
            let (x, y) = (
                (i % DISK) as f32 + 0.5 - half,
                (i / DISK) as f32 + 0.5 - half,
            );
            let alpha = (half / DISK_EDGE - x.hypot(y) + 0.5).clamp(0.0, 1.0);
            Color32::from_white_alpha((alpha * 255.0).round() as u8)
        })
        .collect();
    egui::ColorImage::new([DISK, DISK], pixels)
}

/// `n` with commas between its thousands.
fn thousands(n: usize) -> String {
    let digits = n.to_string();
    let mut out = String::new();
    for (i, digit) in digits.chars().enumerate() {
        if i > 0 && (digits.len() - i).is_multiple_of(3) {
            out.push(',');
        }
        out.push(digit);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn bullet(pos: Vec2, vel: Vec2) -> Bullet {
        Bullet {
            pos,
            vel,
            ball: Ball::new(SMALL),
            color: PINK,
        }
    }

    /// A frame's length, in seconds, which keeps the tests' sums exact.
    const DT: f32 = 1.0 / 64.0;

    #[test]
    fn a_bullet_faster_than_the_ship_is_wide_still_hits() {
        // In one frame, it goes from 10 below the ship to 10 above: it never overlaps the ship
        // at the start or the end of the frame.
        let mut bullets = vec![bullet(Vec2::new(0.0, -10.0), Vec2::new(0.0, 1280.0))];
        assert_eq!(step(&mut bullets, Vec2::ZERO, Vec2::ZERO, DT), 1);
        assert!(bullets.is_empty());
    }

    #[test]
    fn the_ship_moving_through_a_bullet_is_hit() {
        let mut bullets = vec![bullet(Vec2::ZERO, Vec2::ZERO)];
        let vel = Vec2::new(-640.0, 0.0);
        assert_eq!(step(&mut bullets, Vec2::new(5.0, 0.0), vel, DT), 1);
    }

    #[test]
    fn bullets_that_miss_move_on() {
        let mut bullets = vec![
            // It stops short of the ship.
            bullet(Vec2::new(0.0, -10.0), Vec2::new(0.0, 64.0)),
            // It passes the ship by.
            bullet(Vec2::new(1.0, -10.0), Vec2::new(0.0, 1280.0)),
            // The ship moves out of its way first.
            bullet(Vec2::new(0.0, 1.0), Vec2::new(0.0, -64.0)),
        ];
        let ship_vel = Vec2::new(64.0, 0.0);
        assert_eq!(step(&mut bullets, Vec2::ZERO, ship_vel, DT), 0);
        let at: Vec<Vec2> = bullets.iter().map(|b| b.pos).collect();
        assert_eq!(
            at,
            [
                Vec2::new(0.0, -9.0),
                Vec2::new(1.0, 10.0),
                Vec2::new(0.0, 0.0)
            ]
        );
    }

    #[test]
    fn the_side_panel_shows_all_the_collision_code() {
        let code = collision_code();
        assert!(code.starts_with("pub fn step("), "{code}");
        assert!(
            code.contains("\n}\n\n/// Whether bullet `b` hits"),
            "{code}"
        );
        assert!(code.ends_with("toi.is_some_and(|t| t <= 1.0)\n}"), "{code}");
    }

    #[test]
    fn volleys_are_each_fired_once() {
        let period = 0.3;
        let times: Vec<f64> = [(0.0, 0.25), (0.25, 0.65), (0.65, 0.9), (0.9, 0.95)]
            .into_iter()
            .flat_map(|(from, to)| volleys(from, to, period).map(|(_, at)| at))
            .collect();
        let expected: Vec<f64> = [1.0, 2.0, 3.0].map(|k| k * period).to_vec();
        assert_eq!(times, expected);
    }

    #[test]
    fn thousands_of_bullets_at_the_defaults() {
        let mut game = BulletHell::default();
        let mut least = usize::MAX;
        for frame in 0..60 * 4 * PHASE as usize {
            game.play(1.0 / 60.0, Vec2::ZERO);
            // Once each phase has filled the arena.
            if frame % (60 * PHASE as usize) > 60 * 3 {
                least = least.min(game.bullets.len());
            }
        }
        assert!(least >= 1000, "{least}");
    }

    #[test]
    fn timing_the_casts() {
        let mut game = BulletHell::default();
        assert!(game.time_hits(DT, 0.0).is_none());
        game.bullets = vec![bullet(Vec2::new(0.0, -10.0), Vec2::new(0.0, 1280.0)); 1000];
        let timing = game.time_hits(DT, 0.0).unwrap();
        assert!(timing.seconds >= TIMING.as_secs_f64());
        assert!(timing.passes >= 1);
        assert_eq!(timing.bullets, 1000);
        // Timing them leaves them as they were.
        assert_eq!(game.bullets[0].pos, Vec2::new(0.0, -10.0));
    }

    #[test]
    fn commas() {
        let cases = [
            (0, "0"),
            (999, "999"),
            (1000, "1,000"),
            (1_234_567, "1,234,567"),
        ];
        for (n, text) in cases {
            assert_eq!(thousands(n), text);
        }
    }
}
