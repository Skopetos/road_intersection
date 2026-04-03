//! Vehicle types and movement logic.
//!
//! A vehicle is a colored rectangle that moves along a lane toward and through
//! the intersection. Each vehicle has a direction (which approach it comes from),
//! a route (straight, left, or right turn), and a state that tracks its progress
//! through the intersection lifecycle.
//!
//! State machine:
//!   `Approaching` → vehicle moves toward the stop line, checking the traffic light.
//!     - Red light at stop line → transition to `Waiting` (velocity = 0).
//!     - Green light at stop line → transition to `InIntersection` (keep moving).
//!   `Waiting` → vehicle is stopped at the stop line.
//!     - Light turns green → transition to `InIntersection` (restore velocity).
//!   `InIntersection` → vehicle is crossing through the intersection.
//!     - Past the far edge → transition to `Exiting`.
//!   `Exiting` → vehicle has cleared the intersection and is leaving the screen.

use crate::config::{
    COLOR_ROUTE_LEFT, COLOR_ROUTE_RIGHT, COLOR_ROUTE_STRAIGHT, EXIT_EAST_BOUND, EXIT_NORTH_BOUND,
    EXIT_SOUTH_BOUND, EXIT_WEST_BOUND, STOP_LINE_EAST_BOUND, STOP_LINE_NORTH_BOUND,
    STOP_LINE_SOUTH_BOUND, STOP_LINE_WEST_BOUND, VEHICLE_EW_HEIGHT, VEHICLE_EW_WIDTH,
    VEHICLE_NS_HEIGHT, VEHICLE_NS_WIDTH, VEHICLE_SPEED,
};
use crate::traffic_light::{Direction, LightState};

// ---------------------------------------------------------------------------
// Route
// ---------------------------------------------------------------------------

/// The planned route a vehicle will take through the intersection.
///
/// Each route maps to a distinct color so the viewer can tell at a glance
/// what the vehicle intends to do.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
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
pub struct Vehicle {
    /// Unique identifier for this vehicle.
    #[allow(dead_code)] // Read in Task 8+ (following distance, collision avoidance).
    pub id: u64,
    /// Center position of the vehicle in pixel coordinates.
    pub pos: (f64, f64),
    /// Speed in pixels per second along the travel axis. Always non-negative.
    pub velocity: f64,
    /// The approach direction this vehicle came from.
    pub direction: Direction,
    /// The route the vehicle will take through the intersection.
    #[allow(dead_code)] // Read in Task 9 (turning logic).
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

    /// Return the half-length of this vehicle along its travel axis.
    ///
    /// North/south-bound vehicles are taller (`VEHICLE_NS_HEIGHT`), so their
    /// half-length is half the height. East/west-bound vehicles are wider
    /// (`VEHICLE_EW_WIDTH`), so their half-length is half the width.
    fn half_length(&self) -> f64 {
        match self.direction {
            Direction::North | Direction::South => VEHICLE_NS_HEIGHT as f64 / 2.0,
            Direction::East | Direction::West => VEHICLE_EW_WIDTH as f64 / 2.0,
        }
    }

    /// Return the half-width of this vehicle perpendicular to its travel axis.
    #[allow(dead_code)] // Will be used in later tasks for collision detection.
    fn half_width(&self) -> f64 {
        match self.direction {
            Direction::North | Direction::South => VEHICLE_NS_WIDTH as f64 / 2.0,
            Direction::East | Direction::West => VEHICLE_EW_HEIGHT as f64 / 2.0,
        }
    }

    /// Return the position of this vehicle's **front edge** along the travel axis.
    ///
    /// "Front" means the edge facing the direction of travel:
    /// - Southbound (Direction::North): larger y
    /// - Northbound (Direction::South): smaller y
    /// - Westbound  (Direction::East):  smaller x
    /// - Eastbound  (Direction::West):  larger x
    pub fn front_position(&self) -> f64 {
        match self.direction {
            Direction::North => self.pos.1 + self.half_length(), // southbound: front is at max y
            Direction::South => self.pos.1 - self.half_length(), // northbound: front is at min y
            Direction::East => self.pos.0 - self.half_length(),  // westbound: front is at min x
            Direction::West => self.pos.0 + self.half_length(),  // eastbound: front is at max x
        }
    }

    /// Return the position of this vehicle's **back edge** along the travel axis.
    ///
    /// "Back" means the trailing edge, opposite to the direction of travel.
    pub fn back_position(&self) -> f64 {
        match self.direction {
            Direction::North => self.pos.1 - self.half_length(), // southbound: back is at min y
            Direction::South => self.pos.1 + self.half_length(), // northbound: back is at max y
            Direction::East => self.pos.0 + self.half_length(), // westbound: back is at min x (back at max x)
            Direction::West => self.pos.0 - self.half_length(), // eastbound: back is at min x
        }
    }

    /// Compute the stop position (vehicle center) for the given direction.
    ///
    /// The stop line marks where the vehicle's **front edge** must rest.
    /// Since `pos` is the vehicle center, we offset by half the vehicle length
    /// so the front edge aligns with the stop line.
    fn stop_center_position(direction: Direction) -> f64 {
        match direction {
            // Southbound: front edge at y = STOP_LINE_SOUTH_BOUND, center is half-height above.
            Direction::North => STOP_LINE_SOUTH_BOUND - (VEHICLE_NS_HEIGHT as f64 / 2.0),
            // Northbound: front edge at y = STOP_LINE_NORTH_BOUND, center is half-height below.
            Direction::South => STOP_LINE_NORTH_BOUND + (VEHICLE_NS_HEIGHT as f64 / 2.0),
            // Westbound: front edge at x = STOP_LINE_WEST_BOUND, center is half-width to the right.
            Direction::East => STOP_LINE_WEST_BOUND + (VEHICLE_EW_WIDTH as f64 / 2.0),
            // Eastbound: front edge at x = STOP_LINE_EAST_BOUND, center is half-width to the left.
            Direction::West => STOP_LINE_EAST_BOUND - (VEHICLE_EW_WIDTH as f64 / 2.0),
        }
    }

    /// Return `true` if the vehicle has reached or passed the stop line.
    ///
    /// Comparison direction depends on the approach: southbound vehicles
    /// increase y, northbound decrease y, etc.
    fn has_reached_stop_line(&self) -> bool {
        let stop = Self::stop_center_position(self.direction);
        match self.direction {
            Direction::North => self.pos.1 >= stop,
            Direction::South => self.pos.1 <= stop,
            Direction::East => self.pos.0 <= stop,
            Direction::West => self.pos.0 >= stop,
        }
    }

    /// Return `true` if the vehicle has crossed completely through the
    /// intersection (past the far edge).
    fn has_exited_intersection(&self) -> bool {
        match self.direction {
            Direction::North => self.pos.1 >= EXIT_SOUTH_BOUND,
            Direction::South => self.pos.1 <= EXIT_NORTH_BOUND,
            Direction::East => self.pos.0 <= EXIT_WEST_BOUND,
            Direction::West => self.pos.0 >= EXIT_EAST_BOUND,
        }
    }

    /// Clamp the vehicle center so its front edge sits exactly at the stop line.
    fn clamp_to_stop_line(&mut self) {
        let stop = Self::stop_center_position(self.direction);
        match self.direction {
            Direction::North => self.pos.1 = stop,
            Direction::South => self.pos.1 = stop,
            Direction::East => self.pos.0 = stop,
            Direction::West => self.pos.0 = stop,
        }
    }

    /// Move the vehicle along its travel axis by the current velocity.
    fn advance(&mut self, dt: f64) {
        let distance = self.velocity * dt;
        match self.direction {
            Direction::North => self.pos.1 += distance,
            Direction::South => self.pos.1 -= distance,
            Direction::East => self.pos.0 -= distance,
            Direction::West => self.pos.0 += distance,
        }
    }

    /// Advance the vehicle by `dt` seconds, obeying the given traffic light state.
    ///
    /// The `light` parameter is the current [`LightState`] for this vehicle's
    /// approach direction. The vehicle uses its internal state machine to decide
    /// whether to move, stop, or resume.
    pub fn update(&mut self, dt: f64, light: LightState) {
        match self.state {
            VehicleState::Approaching => {
                self.advance(dt);

                if self.has_reached_stop_line() {
                    match light {
                        LightState::Red => {
                            // Stop at the stop line and wait.
                            self.clamp_to_stop_line();
                            self.velocity = 0.0;
                            self.state = VehicleState::Waiting;
                        }
                        LightState::Green => {
                            // Proceed through the intersection without stopping.
                            self.state = VehicleState::InIntersection;
                        }
                    }
                }
            }
            VehicleState::Waiting => {
                if light == LightState::Green {
                    // Light turned green — resume movement.
                    self.velocity = VEHICLE_SPEED;
                    self.state = VehicleState::InIntersection;
                }
                // Otherwise remain stopped (velocity is already 0).
            }
            VehicleState::InIntersection => {
                self.advance(dt);

                if self.has_exited_intersection() {
                    self.state = VehicleState::Exiting;
                }
            }
            VehicleState::Exiting => {
                // Continue moving off-screen at full speed.
                self.advance(dt);
            }
        }
    }
}

// ---------------------------------------------------------------------------
// Tests
// ---------------------------------------------------------------------------

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::{SPAWN_EAST, SPAWN_NORTH};

    #[test]
    fn route_colors_are_correct() {
        assert_eq!(Route::Straight.color(), COLOR_ROUTE_STRAIGHT);
        assert_eq!(Route::Left.color(), COLOR_ROUTE_LEFT);
        assert_eq!(Route::Right.color(), COLOR_ROUTE_RIGHT);
    }

    #[test]
    fn vehicle_moves_south_on_green() {
        let mut v = Vehicle::new(1, SPAWN_NORTH, Direction::North, Route::Straight);
        let initial_y = v.pos.1;
        v.update(1.0, LightState::Green);
        assert!(v.pos.1 > initial_y, "southbound vehicle should increase y");
    }

    #[test]
    fn vehicle_moves_north_on_green() {
        let mut v = Vehicle::new(2, (630.0, 1000.0), Direction::South, Route::Straight);
        let initial_y = v.pos.1;
        v.update(1.0, LightState::Green);
        assert!(v.pos.1 < initial_y, "northbound vehicle should decrease y");
    }

    #[test]
    fn vehicle_moves_west_on_green() {
        let mut v = Vehicle::new(3, (1000.0, 570.0), Direction::East, Route::Straight);
        let initial_x = v.pos.0;
        v.update(1.0, LightState::Green);
        assert!(v.pos.0 < initial_x, "westbound vehicle should decrease x");
    }

    #[test]
    fn vehicle_moves_east_on_green() {
        let mut v = Vehicle::new(4, (100.0, 630.0), Direction::West, Route::Straight);
        let initial_x = v.pos.0;
        v.update(1.0, LightState::Green);
        assert!(v.pos.0 > initial_x, "eastbound vehicle should increase x");
    }

    #[test]
    fn new_vehicle_starts_approaching() {
        let v = Vehicle::new(1, SPAWN_NORTH, Direction::North, Route::Straight);
        assert_eq!(v.state, VehicleState::Approaching);
    }

    #[test]
    fn vehicle_stops_at_red_light() {
        // Westbound vehicle (Direction::East) approaching the stop line.
        // Place it close to the stop line so one large step reaches it.
        let mut v = Vehicle::new(5, SPAWN_EAST, Direction::East, Route::Straight);

        // Drive toward the intersection under a red light.
        // Distance from spawn (x=1220) to stop center (~680) is ~540px at 150 px/s.
        // Need ~3.6 seconds. Use 250 frames at 0.016s = 4.0 seconds.
        for _ in 0..250 {
            v.update(0.016, LightState::Red);
        }

        assert_eq!(
            v.state,
            VehicleState::Waiting,
            "vehicle should be waiting at red"
        );
        assert!(
            (v.velocity - 0.0).abs() < f64::EPSILON,
            "vehicle velocity should be zero while waiting"
        );

        // The front edge should be at the stop line. For westbound (Direction::East),
        // the front edge is at pos.x - half_width.
        let front_edge = v.pos.0 - (VEHICLE_EW_WIDTH as f64 / 2.0);
        assert!(
            (front_edge - STOP_LINE_WEST_BOUND).abs() < 1.0,
            "front edge ({front_edge}) should be at stop line ({STOP_LINE_WEST_BOUND})"
        );
    }

    #[test]
    fn vehicle_resumes_on_green() {
        // Place a southbound vehicle right at the stop line, already waiting.
        let stop_y = Vehicle::stop_center_position(Direction::North);
        let mut v = Vehicle::new(6, (570.0, stop_y), Direction::North, Route::Straight);
        v.velocity = 0.0;
        v.state = VehicleState::Waiting;

        // Signal turns green.
        v.update(0.016, LightState::Green);

        assert_eq!(
            v.state,
            VehicleState::InIntersection,
            "vehicle should enter the intersection on green"
        );
        assert!(
            v.velocity > 0.0,
            "vehicle velocity should be restored after green"
        );
    }

    #[test]
    fn vehicle_drives_through_on_green() {
        // Southbound vehicle starting well before the stop line.
        let mut v = Vehicle::new(7, (570.0, 100.0), Direction::North, Route::Straight);

        // Drive with green light — should pass through without stopping.
        for _ in 0..500 {
            v.update(0.016, LightState::Green);
        }

        // Should have transitioned through InIntersection into Exiting.
        assert_eq!(
            v.state,
            VehicleState::Exiting,
            "vehicle should have exited the intersection"
        );
    }

    #[test]
    fn vehicle_transitions_to_exiting() {
        // Place vehicle inside the intersection, heading south.
        let mut v = Vehicle::new(8, (570.0, 600.0), Direction::North, Route::Straight);
        v.state = VehicleState::InIntersection;

        // Advance enough to cross the far edge.
        for _ in 0..100 {
            v.update(0.016, LightState::Green);
        }

        assert_eq!(v.state, VehicleState::Exiting);
    }
}
