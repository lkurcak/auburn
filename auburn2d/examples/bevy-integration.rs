//! auburn2d in a bevy app: with the `bevy` feature, its shapes are components, and bevy's
//! `Transform` places them.
//!
//! Two characters start out overlapping, and step away from each other along the shortest way
//! out until they part, printing where they are each update. Then the app exits.
//!
//! `cargo run -p auburn2d --example bevy-integration --features bevy`
use std::time::Duration;

use auburn2d::prelude::*;
use bevy::app::ScheduleRunnerPlugin;
use bevy::prelude::*;

/// How far each of two overlapping characters steps away from the other in an update.
///
/// A game steps by `Time`'s delta, in `FixedUpdate`: here each update is a step, so that the
/// example prints the same on every run.
const STEP: f32 = 0.1;

fn main() {
    App::new()
        // No window drives the updates, so the app updates 60 times a second until a system
        // asks it to exit.
        .add_plugins(ScheduleRunnerPlugin::run_loop(Duration::from_secs_f64(
            1.0 / 60.0,
        )))
        .add_systems(Startup, setup)
        .add_systems(Update, (print_where_they_are, step_apart).chain())
        .run();
}

fn setup(mut commands: Commands) {
    // Two balls of radius 0.5, 0.5 apart, overlap by 0.5.
    commands.spawn((Name::new("One"), Ball::new(0.5), Transform::IDENTITY));
    commands.spawn((
        Name::new("Two"),
        Ball::new(0.5),
        Transform::from_xyz(0.3, 0.4, 0.0),
    ));
}

fn print_where_they_are(characters: Query<(&Name, &Transform), With<Ball>>) {
    let places: Vec<String> = characters
        .iter()
        .map(|(name, at)| format!("{name} at {:.2}", at.translation.truncate()))
        .collect();
    println!("{}", places.join(", "));
}

/// Steps each pair of characters that overlap away from each other, and exits once none do.
fn step_apart(mut characters: Query<(&Ball, &mut Transform)>, mut exit: MessageWriter<AppExit>) {
    let mut overlap = false;
    let mut pairs = characters.iter_combinations_mut::<2>();
    while let Some([(a, mut a_at), (b, mut b_at)]) = pairs.fetch_next() {
        // The shortest way out of `b` for `a`, if they overlap. Shapes that only touch overlap
        // by a zero vector, with no way to step along, and so have parted.
        let way_out = a.at(&*a_at).penetrates(&b.at(&*b_at));
        let Some(way_out) = way_out.and_then(Vec2::try_normalize) else {
            continue;
        };
        overlap = true;
        let step = (STEP * way_out).extend(0.0);
        a_at.translation += step;
        b_at.translation -= step;
    }
    if !overlap {
        println!("They have parted.");
        exit.write(AppExit::Success);
    }
}
