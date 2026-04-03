//! Vehicle types and movement logic.
//!
//! A vehicle is a colored rectangle that moves along a lane toward and through
//! the intersection. Each vehicle has a direction (which approach it comes from),
//! a route (straight, left, or right turn), and a state that tracks its progress
//! through the intersection lifecycle.
//!
//! For now (Task 5) vehicles move in a straight line at constant speed and
//! ignore traffic lights entirely.

use crate::config::{COLOR_ROUTE_LEFT, COLOR_ROUTE_RIGHT, COLOR_ROUTE_STRAIGHT, VEHICLE_SPEED};
use crate::traffic_light::Direction;

// ---------------------------------------------------------------------------
// Route
// ---------------------------------------------------------------------------

/// The planned route a vehicle will take through the intersection.
///
/// Each route maps to a distinct color so the viewer can tell at a glance
/// what the vehicle intends to do.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[allow(dead_code)] // Left and Right will be used in Task 7 (keyboard-controlled spawning).
pub enum Route {
    /// Continue straight through the intersection (White).
    Straight,
    /// Turn left through the intersection (Cornflower Blue).
    Left,
    /// Turn right through the intersection (Yellow / Gold).
    Right,
}

impl Route {
    /// Return the RGB color associated with this route.
    pub fn color(self) -> (u8, u8, u8) {
        match self {
            Route::Straight => COLOR_ROUTE_STRAIGHT,
            Route::Left => COLOR_ROUTE_LEFT,
            Route::Right => COLOR_ROUTE_RIGHT,
        }
    }
}

// ---------------------------------------------------------------------------
// VehicleState
// ---------------------------------------------------------------------------

/// Lifecycle state of a vehicle as it moves through the simulation.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[allow(dead_code)] // Waiting, InIntersection, Exiting used in Task 6+.
pub enum VehicleState {
    /// Vehicle is approaching the intersection but has not yet reached the stop line.
    Approaching,
    /// Vehicle is stopped at the stop line waiting for a green light.
    Waiting,
    /// Vehicle is currently crossing through the intersection.
    InIntersection,
    /// Vehicle has exited the intersection and is leaving the screen.
    Exiting,
}

// ---------------------------------------------------------------------------
// Vehicle
// ---------------------------------------------------------------------------

/// A single vehicle in the simulation.
///
/// The position `(pos.0, pos.1)` represents the center of the vehicle.
/// Movement is determined by `direction` (which approach the vehicle came from)
/// and `velocity` (pixels per second along the travel axis).
#[derive(Debug, Clone)]
#[allow(dead_code)] // Fields id, route, state read in later tasks (6+).
pub struct Vehicle {
    /// Unique identifier for this vehicle.
    pub id: u64,
    /// Center position of the vehicle in pixel coordinates.
    pub pos: (f64, f64),
    /// Speed in pixels per second along the travel axis. Always non-negative.
    pub velocity: f64,
    /// The approach direction this vehicle came from.
    pub direction: Direction,
    /// The route the vehicle will take through the intersection.
    pub route: Route,
    /// RGB color derived from the route.
    pub color: (u8, u8, u8),
    /// Current lifecycle state.
    pub state: VehicleState,
}

impl Vehicle {
    /// Create a new vehicle with the given parameters.
    ///
    /// The color is automatically derived from the route. The vehicle starts
    /// in the `Approaching` state at the default speed.
    pub fn new(id: u64, pos: (f64, f64), direction: Direction, route: Route) -> Self {
        Self {
            id,
            pos,
            velocity: VEHICLE_SPEED,
            direction,
            route,
            color: route.color(),
            state: VehicleState::Approaching,
        }
    }

    /// Advance the vehicle's position by `dt` seconds.
    ///
    /// The vehicle moves along the axis determined by its direction at its
    /// current velocity. For now this is a simple straight-line movement that
    /// ignores traffic lights and other vehicles.
    pub fn update(&mut self, dt: f64) {
        let distance = self.velocity * dt;

        match self.direction {
            // Coming from north, heading south (positive y).
            Direction::North => self.pos.1 += distance,
            // Coming from south, heading north (negative y).
            Direction::South => self.pos.1 -= distance,
            // Coming from east, heading west (negative x).
            Direction::East => self.pos.0 -= distance,
            // Coming from west, heading east (positive x).
            Direction::West => self.pos.0 += distance,
        }
    }
}

// ---------------------------------------------------------------------------
// Tests
// ---------------------------------------------------------------------------

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::SPAWN_NORTH;

    #[test]
    fn route_colors_are_correct() {
        assert_eq!(Route::Straight.color(), COLOR_ROUTE_STRAIGHT);
        assert_eq!(Route::Left.color(), COLOR_ROUTE_LEFT);
        assert_eq!(Route::Right.color(), COLOR_ROUTE_RIGHT);
    }

    #[test]
    fn vehicle_moves_south() {
        let mut v = Vehicle::new(1, SPAWN_NORTH, Direction::North, Route::Straight);
        let initial_y = v.pos.1;
        v.update(1.0);
        assert!(v.pos.1 > initial_y, "southbound vehicle should increase y");
    }

    #[test]
    fn vehicle_moves_north() {
        let mut v = Vehicle::new(2, (630.0, 1000.0), Direction::South, Route::Straight);
        let initial_y = v.pos.1;
        v.update(1.0);
        assert!(v.pos.1 < initial_y, "northbound vehicle should decrease y");
    }

    #[test]
    fn vehicle_moves_west() {
        let mut v = Vehicle::new(3, (1000.0, 570.0), Direction::East, Route::Straight);
        let initial_x = v.pos.0;
        v.update(1.0);
        assert!(v.pos.0 < initial_x, "westbound vehicle should decrease x");
    }

    #[test]
    fn vehicle_moves_east() {
        let mut v = Vehicle::new(4, (100.0, 630.0), Direction::West, Route::Straight);
        let initial_x = v.pos.0;
        v.update(1.0);
        assert!(v.pos.0 > initial_x, "eastbound vehicle should increase x");
    }

    #[test]
    fn new_vehicle_starts_approaching() {
        let v = Vehicle::new(1, SPAWN_NORTH, Direction::North, Route::Straight);
        assert_eq!(v.state, VehicleState::Approaching);
    }
}
