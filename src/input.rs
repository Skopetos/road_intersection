//! Input handling for the road intersection simulation.
//!
//! Processes SDL2 keyboard events and translates them into simulation commands.
//! Arrow keys spawn vehicles from the corresponding direction, `R` spawns from
//! a random direction, and `Esc` quits the simulation.
//!
//! Key mapping (the key points toward the vehicle's heading):
//!   - `Up`    arrow: spawn from south (heading north)
//!   - `Down`  arrow: spawn from north (heading south)
//!   - `Left`  arrow: spawn from east  (heading west)
//!   - `Right` arrow: spawn from west  (heading east)
//!   - `R`    : spawn from a random direction
//!   - `Esc`  : quit the simulation

use rand::seq::SliceRandom;
use sdl2::event::Event;
use sdl2::keyboard::Keycode;
use sdl2::EventPump;

use crate::traffic_light::Direction;

/// All four cardinal directions, used for random selection.
const ALL_DIRECTIONS: [Direction; 4] = [
    Direction::North,
    Direction::South,
    Direction::East,
    Direction::West,
];

/// Result of processing one frame's worth of SDL2 events.
///
/// Contains a flag indicating whether the simulation should quit and an
/// optional spawn direction if a spawn key was pressed.
pub struct InputResult {
    /// `true` if the user requested to quit (Esc or window close).
    pub quit: bool,
    /// The direction to spawn a vehicle from, if a spawn key was pressed.
    pub spawn_direction: Option<Direction>,
}

/// Process all pending SDL2 events for this frame.
///
/// Iterates through the event queue and checks for quit events and spawn keys.
/// Only the **first** spawn key encountered in a single frame is honoured;
/// subsequent spawn keys in the same frame are ignored.
///
/// # Arguments
/// * `event_pump` - The SDL2 event pump to poll events from.
///
/// # Returns
/// An [`InputResult`] describing whether to quit and/or spawn a vehicle.
pub fn process_events(event_pump: &mut EventPump) -> InputResult {
    let mut result = InputResult {
        quit: false,
        spawn_direction: None,
    };

    for event in event_pump.poll_iter() {
        match event {
            // Window close button.
            Event::Quit { .. } => {
                result.quit = true;
            }
            // Key press events.
            Event::KeyDown {
                keycode: Some(keycode),
                repeat: false, // Ignore OS key-repeat; cooldown handles held keys.
                ..
            } => match keycode {
                Keycode::Escape => {
                    result.quit = true;
                }
                Keycode::Up => {
                    result.spawn_direction = Some(Direction::South);
                }
                Keycode::Down => {
                    result.spawn_direction = Some(Direction::North);
                }
                Keycode::Left => {
                    result.spawn_direction = Some(Direction::East);
                }
                Keycode::Right => {
                    result.spawn_direction = Some(Direction::West);
                }
                Keycode::R => {
                    let mut rng = rand::thread_rng();
                    if let Some(&dir) = ALL_DIRECTIONS.choose(&mut rng) {
                        result.spawn_direction = Some(dir);
                    }
                }
                _ => {}
            },
            _ => {}
        }
    }

    result
}

/// Return the spawn position for a vehicle approaching from the given direction.
///
/// This is a convenience function that maps a [`Direction`] to the corresponding
/// spawn-point constant defined in [`crate::config`].
pub fn spawn_position_for(direction: Direction) -> (f64, f64) {
    use crate::config::{SPAWN_EAST, SPAWN_NORTH, SPAWN_SOUTH, SPAWN_WEST};
    match direction {
        Direction::North => SPAWN_NORTH,
        Direction::South => SPAWN_SOUTH,
        Direction::East => SPAWN_EAST,
        Direction::West => SPAWN_WEST,
    }
}

/// Check whether the spawn point for a given direction is clear of other vehicles.
///
/// A spawn is blocked if any existing vehicle in the same lane is within
/// [`crate::config::SPAWN_SAFETY_DISTANCE`] pixels of the spawn point
/// (measured along the travel axis).
///
/// # Arguments
/// * `direction` - The approach direction to check.
/// * `vehicles`  - All currently active vehicles in the simulation.
///
/// # Returns
/// `true` if the spawn point is clear and a new vehicle can be placed there.
pub fn is_spawn_clear(direction: Direction, vehicles: &[crate::vehicle::Vehicle]) -> bool {
    use crate::config::SPAWN_SAFETY_DISTANCE;

    let spawn_pos = spawn_position_for(direction);

    for vehicle in vehicles {
        // Only consider vehicles in the same lane (same direction).
        if vehicle.direction != direction {
            continue;
        }

        // Compute distance along the travel axis between spawn point and vehicle.
        let dist = match direction {
            Direction::North | Direction::South => (vehicle.pos.1 - spawn_pos.1).abs(),
            Direction::East | Direction::West => (vehicle.pos.0 - spawn_pos.0).abs(),
        };

        if dist < SPAWN_SAFETY_DISTANCE {
            return false;
        }
    }

    true
}

// ---------------------------------------------------------------------------
// Tests
// ---------------------------------------------------------------------------

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::{SPAWN_NORTH, SPAWN_SAFETY_DISTANCE};
    use crate::vehicle::{Route, Vehicle};

    #[test]
    fn spawn_position_matches_config() {
        use crate::config::{SPAWN_EAST, SPAWN_SOUTH, SPAWN_WEST};
        assert_eq!(spawn_position_for(Direction::North), SPAWN_NORTH);
        assert_eq!(spawn_position_for(Direction::South), SPAWN_SOUTH);
        assert_eq!(spawn_position_for(Direction::East), SPAWN_EAST);
        assert_eq!(spawn_position_for(Direction::West), SPAWN_WEST);
    }

    #[test]
    fn spawn_clear_when_no_vehicles() {
        let vehicles: Vec<Vehicle> = vec![];
        assert!(is_spawn_clear(Direction::North, &vehicles));
        assert!(is_spawn_clear(Direction::South, &vehicles));
        assert!(is_spawn_clear(Direction::East, &vehicles));
        assert!(is_spawn_clear(Direction::West, &vehicles));
    }

    #[test]
    fn spawn_blocked_by_nearby_vehicle() {
        let spawn = spawn_position_for(Direction::North);
        // Place a vehicle very close to the spawn point.
        let v = Vehicle::new(1, (spawn.0, spawn.1 + 10.0), Direction::North, Route::Straight);
        let vehicles = vec![v];
        assert!(
            !is_spawn_clear(Direction::North, &vehicles),
            "spawn should be blocked when a vehicle is within safety distance"
        );
    }

    #[test]
    fn spawn_clear_when_vehicle_is_far() {
        let spawn = spawn_position_for(Direction::North);
        // Place a vehicle well beyond the safety distance.
        let v = Vehicle::new(
            1,
            (spawn.0, spawn.1 + SPAWN_SAFETY_DISTANCE + 100.0),
            Direction::North,
            Route::Straight,
        );
        let vehicles = vec![v];
        assert!(
            is_spawn_clear(Direction::North, &vehicles),
            "spawn should be clear when vehicles are far away"
        );
    }

    #[test]
    fn spawn_clear_ignores_other_lanes() {
        let spawn = spawn_position_for(Direction::North);
        // A vehicle in a different lane should not block this spawn.
        let v = Vehicle::new(1, (spawn.0, spawn.1 + 5.0), Direction::East, Route::Straight);
        let vehicles = vec![v];
        assert!(
            is_spawn_clear(Direction::North, &vehicles),
            "vehicles in other lanes should not block spawn"
        );
    }
}
