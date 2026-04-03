//! Vehicle types and movement logic.
//!
//! A vehicle is a colored rectangle that moves along a lane toward and through
//! the intersection. Each vehicle has a direction (which approach it comes from),
//! a route (straight, left, or right turn), and a state that tracks its progress
//! through the intersection lifecycle.
//!
//! State machine:
//!   `Approaching` -> vehicle moves toward the stop line, checking the traffic light.
//!     - Red light at stop line -> transition to `Waiting` (velocity = 0).
//!     - Green light at stop line -> transition to `InIntersection` (keep moving).
//!   `Waiting` -> vehicle is stopped at the stop line.
//!     - Light turns green -> transition to `InIntersection` (restore velocity).
//!   `InIntersection` -> vehicle is crossing through the intersection.
//!     - Past the last waypoint -> transition to `Exiting`.
//!   `Exiting` -> vehicle has cleared the intersection and is leaving the screen.

use crate::config::{
    ACCELERATION_RATE, COLOR_ROUTE_LEFT, COLOR_ROUTE_RIGHT, COLOR_ROUTE_STRAIGHT,
    DECELERATION_RATE, EXIT_EAST_BOUND, EXIT_NORTH_BOUND, EXIT_SOUTH_BOUND, EXIT_WEST_BOUND,
    STOP_LINE_EAST_BOUND, STOP_LINE_NORTH_BOUND, STOP_LINE_SOUTH_BOUND, STOP_LINE_WEST_BOUND,
    VEHICLE_EW_HEIGHT, VEHICLE_EW_WIDTH, VEHICLE_NS_HEIGHT, VEHICLE_NS_WIDTH, VEHICLE_SPEED,
};
use crate::intersection;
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
///
/// The `heading` field (radians) controls the rendered rotation of the vehicle
/// rectangle. It is derived from the direction for straight segments and from
/// the Bezier tangent while inside the intersection.
#[derive(Debug, Clone)]
pub struct Vehicle {
    /// Unique identifier for this vehicle.
    #[allow(dead_code)]
    pub id: u64,
    /// Center position of the vehicle in pixel coordinates.
    pub pos: (f64, f64),
    /// Current speed in pixels per second. Smoothly transitions between 0.0
    /// and `VEHICLE_SPEED` via acceleration and deceleration.
    pub velocity: f64,
    /// Desired speed in pixels per second. The vehicle accelerates or
    /// decelerates toward this value each frame.
    pub target_velocity: f64,
    /// The approach direction this vehicle came from (updated to exit direction after turn).
    pub direction: Direction,
    /// The route the vehicle will take through the intersection.
    #[allow(dead_code)]
    pub route: Route,
    /// RGB color derived from the route.
    pub color: (u8, u8, u8),
    /// Current lifecycle state.
    pub state: VehicleState,
    /// Heading angle in radians. 0 = rightward (+x), PI/2 = downward (+y).
    pub heading: f64,
    /// Precomputed waypoints through the intersection.
    pub path: Vec<(f64, f64)>,
    /// Heading angle at each waypoint (from Bezier tangent).
    pub path_headings: Vec<f64>,
    /// Index of the next waypoint the vehicle is moving toward.
    pub path_index: usize,
    /// The direction the vehicle will travel after completing its path.
    exit_direction: Direction,
}

impl Vehicle {
    /// Create a new vehicle with the given parameters.
    ///
    /// The color is automatically derived from the route. The vehicle starts
    /// in the `Approaching` state at `VEHICLE_SPEED`. The intersection path
    /// and headings are precomputed at construction time.
    pub fn new(id: u64, pos: (f64, f64), direction: Direction, route: Route) -> Self {
        let (path, path_headings, exit_direction) =
            intersection::compute_path(direction, route);
        let heading = intersection::heading_for_direction(direction);
        Self {
            id,
            pos,
            velocity: VEHICLE_SPEED,
            target_velocity: VEHICLE_SPEED,
            direction,
            route,
            color: route.color(),
            state: VehicleState::Approaching,
            heading,
            path,
            path_headings,
            path_index: 0,
            exit_direction,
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
    #[allow(dead_code)]
    fn half_width(&self) -> f64 {
        match self.direction {
            Direction::North | Direction::South => VEHICLE_NS_WIDTH as f64 / 2.0,
            Direction::East | Direction::West => VEHICLE_EW_HEIGHT as f64 / 2.0,
        }
    }

    /// Return the position of this vehicle's **front edge** along the travel axis.
    pub fn front_position(&self) -> f64 {
        match self.direction {
            Direction::North => self.pos.1 + self.half_length(),
            Direction::South => self.pos.1 - self.half_length(),
            Direction::East => self.pos.0 - self.half_length(),
            Direction::West => self.pos.0 + self.half_length(),
        }
    }

    /// Return the position of this vehicle's **back edge** along the travel axis.
    pub fn back_position(&self) -> f64 {
        match self.direction {
            Direction::North => self.pos.1 - self.half_length(),
            Direction::South => self.pos.1 + self.half_length(),
            Direction::East => self.pos.0 + self.half_length(),
            Direction::West => self.pos.0 - self.half_length(),
        }
    }

    /// Compute the stop position (vehicle center) for the given direction.
    fn stop_center_position(direction: Direction) -> f64 {
        match direction {
            Direction::North => STOP_LINE_SOUTH_BOUND - (VEHICLE_NS_HEIGHT as f64 / 2.0),
            Direction::South => STOP_LINE_NORTH_BOUND + (VEHICLE_NS_HEIGHT as f64 / 2.0),
            Direction::East => STOP_LINE_WEST_BOUND + (VEHICLE_EW_WIDTH as f64 / 2.0),
            Direction::West => STOP_LINE_EAST_BOUND - (VEHICLE_EW_WIDTH as f64 / 2.0),
        }
    }

    /// Return `true` if the vehicle has reached or passed the stop line.
    fn has_reached_stop_line(&self) -> bool {
        let stop = Self::stop_center_position(self.direction);
        match self.direction {
            Direction::North => self.pos.1 >= stop,
            Direction::South => self.pos.1 <= stop,
            Direction::East => self.pos.0 <= stop,
            Direction::West => self.pos.0 >= stop,
        }
    }

    /// Return `true` if the vehicle has crossed completely through the intersection.
    #[allow(dead_code)]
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

    /// Compute the braking distance required to stop from the current velocity.
    ///
    /// Uses the kinematic formula: d = v² / (2 * a).
    fn braking_distance(&self) -> f64 {
        self.velocity * self.velocity / (2.0 * DECELERATION_RATE)
    }

    /// Return the signed distance from this vehicle's front edge to the stop
    /// line. Positive means the stop line is still ahead; negative means it has
    /// been passed.
    ///
    /// Because `stop_center_position` already accounts for the half-length
    /// offset (it is the center position at which the front edge touches the
    /// stop line), the distance from the front edge to the stop line is simply
    /// the distance from the current center to `stop_center_position` along the
    /// travel axis.
    fn distance_to_stop_line(&self) -> f64 {
        let stop_center = Self::stop_center_position(self.direction);
        match self.direction {
            // Southbound (increasing y): stop is ahead when stop_center > pos.y
            Direction::North => stop_center - self.pos.1,
            // Northbound (decreasing y): stop is ahead when pos.y > stop_center
            Direction::South => self.pos.1 - stop_center,
            // Westbound (decreasing x): stop is ahead when pos.x > stop_center
            Direction::East => self.pos.0 - stop_center,
            // Eastbound (increasing x): stop is ahead when stop_center > pos.x
            Direction::West => stop_center - self.pos.0,
        }
    }

    /// Smoothly adjust `velocity` toward `target_velocity` using the configured
    /// acceleration and deceleration rates.
    fn apply_smooth_velocity(&mut self, dt: f64) {
        if self.velocity < self.target_velocity {
            self.velocity = (self.velocity + ACCELERATION_RATE * dt).min(self.target_velocity);
        } else if self.velocity > self.target_velocity {
            self.velocity = (self.velocity - DECELERATION_RATE * dt).max(self.target_velocity);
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

    /// Move the vehicle along its precomputed waypoint path through the
    /// intersection, updating heading from the Bezier tangent at each waypoint.
    fn follow_path(&mut self, dt: f64) {
        let mut remaining_distance = self.velocity * dt;

        while remaining_distance > 0.0 {
            if self.path_index >= self.path.len() {
                // All waypoints consumed — switch to exit direction.
                self.direction = self.exit_direction;
                self.heading = intersection::heading_for_direction(self.exit_direction);
                self.state = VehicleState::Exiting;
                let leftover_dt = remaining_distance / self.velocity;
                self.advance(leftover_dt);
                return;
            }

            let target = self.path[self.path_index];
            let dx = target.0 - self.pos.0;
            let dy = target.1 - self.pos.1;
            let dist_to_target = (dx * dx + dy * dy).sqrt();

            // Guard against zero-distance waypoints (floating point edge case).
            if dist_to_target < f64::EPSILON {
                if self.path_index < self.path_headings.len() {
                    self.heading = self.path_headings[self.path_index];
                }
                self.path_index += 1;
                continue;
            }

            if remaining_distance >= dist_to_target {
                // We can reach this waypoint — snap to it and deduct the distance.
                self.pos = target;
                if self.path_index < self.path_headings.len() {
                    self.heading = self.path_headings[self.path_index];
                }
                remaining_distance -= dist_to_target;
                self.path_index += 1;
            } else {
                // Move toward the waypoint but don't reach it yet.
                let ratio = remaining_distance / dist_to_target;
                self.pos.0 += dx * ratio;
                self.pos.1 += dy * ratio;
                // Interpolate heading from movement direction.
                self.heading = dy.atan2(dx);
                remaining_distance = 0.0;
            }
        }
    }

    /// Advance the vehicle by `dt` seconds, obeying the given traffic light state.
    ///
    /// Vehicles smoothly decelerate when approaching a red light or a stopped
    /// vehicle ahead, and smoothly accelerate when the light turns green or the
    /// gap opens up. Vehicles inside the intersection or exiting always travel
    /// at `VEHICLE_SPEED`.
    pub fn update(&mut self, dt: f64, light: LightState) {
        match self.state {
            VehicleState::Approaching => {
                // Determine target velocity based on the traffic light.
                // Following-distance targets are applied separately in
                // `apply_following_distance` before this method is called.
                if light == LightState::Red {
                    let dist = self.distance_to_stop_line();
                    let brake_dist = self.braking_distance();

                    if dist <= 0.0 {
                        // Already at or past the stop line — hard stop.
                        self.velocity = 0.0;
                        self.target_velocity = 0.0;
                        self.clamp_to_stop_line();
                        self.state = VehicleState::Waiting;
                        return;
                    }

                    // If we decelerated to zero but stopped just short of the
                    // stop line (due to discrete time steps), snap forward.
                    // The threshold is generous enough to cover the overshoot
                    // from discrete braking at any reasonable frame rate.
                    if self.velocity < f64::EPSILON && dist < 5.0 {
                        self.velocity = 0.0;
                        self.target_velocity = 0.0;
                        self.clamp_to_stop_line();
                        self.state = VehicleState::Waiting;
                        return;
                    }

                    if dist <= brake_dist + 1.0 {
                        // Within braking distance — decelerate toward zero.
                        self.target_velocity = 0.0;
                    }
                    // If further away than braking distance, keep current
                    // target_velocity (which may have been set by following
                    // distance logic).
                } else {
                    // Green light — target full speed (following distance may
                    // override this, but that is applied before update).
                    if self.target_velocity < VEHICLE_SPEED {
                        self.target_velocity = VEHICLE_SPEED;
                    }
                }

                // Smoothly adjust velocity toward target.
                self.apply_smooth_velocity(dt);

                // Move forward.
                self.advance(dt);

                // Check if we reached the stop line.
                if self.has_reached_stop_line() {
                    match light {
                        LightState::Red => {
                            self.clamp_to_stop_line();
                            self.velocity = 0.0;
                            self.target_velocity = 0.0;
                            self.state = VehicleState::Waiting;
                        }
                        LightState::Green => {
                            // Ensure full speed when entering the intersection.
                            self.velocity = self.velocity.max(VEHICLE_SPEED);
                            self.target_velocity = VEHICLE_SPEED;
                            self.state = VehicleState::InIntersection;
                        }
                    }
                }
            }
            VehicleState::Waiting => {
                if light == LightState::Green {
                    self.target_velocity = VEHICLE_SPEED;
                    // Apply one frame of acceleration so the vehicle starts
                    // moving immediately rather than waiting a frame.
                    self.apply_smooth_velocity(dt);
                    self.state = VehicleState::InIntersection;
                }
            }
            VehicleState::InIntersection => {
                // Always travel at full speed through the intersection.
                self.velocity = VEHICLE_SPEED;
                self.target_velocity = VEHICLE_SPEED;
                self.follow_path(dt);
            }
            VehicleState::Exiting => {
                // Always travel at full speed when exiting.
                self.velocity = VEHICLE_SPEED;
                self.target_velocity = VEHICLE_SPEED;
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
        let mut v = Vehicle::new(5, SPAWN_EAST, Direction::East, Route::Straight);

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

        let front_edge = v.pos.0 - (VEHICLE_EW_WIDTH as f64 / 2.0);
        assert!(
            (front_edge - STOP_LINE_WEST_BOUND).abs() < 1.0,
            "front edge ({front_edge}) should be at stop line ({STOP_LINE_WEST_BOUND})"
        );
    }

    #[test]
    fn vehicle_resumes_on_green() {
        let stop_y = Vehicle::stop_center_position(Direction::North);
        let mut v = Vehicle::new(6, (570.0, stop_y), Direction::North, Route::Straight);
        v.velocity = 0.0;
        v.target_velocity = 0.0;
        v.state = VehicleState::Waiting;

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
        let mut v = Vehicle::new(7, (570.0, 100.0), Direction::North, Route::Straight);

        for _ in 0..500 {
            v.update(0.016, LightState::Green);
        }

        assert_eq!(
            v.state,
            VehicleState::Exiting,
            "vehicle should have exited the intersection"
        );
    }

    #[test]
    fn vehicle_transitions_to_exiting() {
        let mut v = Vehicle::new(8, (570.0, 600.0), Direction::North, Route::Straight);
        v.state = VehicleState::InIntersection;

        for _ in 0..100 {
            v.update(0.016, LightState::Green);
        }

        assert_eq!(v.state, VehicleState::Exiting);
    }

    #[test]
    fn heading_is_set_on_construction() {
        use std::f64::consts::PI;
        let v = Vehicle::new(9, SPAWN_NORTH, Direction::North, Route::Straight);
        assert!((v.heading - PI / 2.0).abs() < 0.01, "north heading should be PI/2");

        let v = Vehicle::new(10, (630.0, 1000.0), Direction::South, Route::Straight);
        assert!((v.heading - (-PI / 2.0)).abs() < 0.01, "south heading should be -PI/2");
    }

    #[test]
    fn velocity_stays_within_bounds() {
        // Drive a vehicle through a red->green cycle and verify velocity is
        // always between 0.0 and VEHICLE_SPEED (inclusive). With smooth
        // deceleration, intermediate values are expected.
        let mut v = Vehicle::new(11, SPAWN_NORTH, Direction::North, Route::Straight);
        for _ in 0..200 {
            v.update(0.016, LightState::Red);
            assert!(
                v.velocity >= -f64::EPSILON && v.velocity <= VEHICLE_SPEED + f64::EPSILON,
                "velocity must be between 0 and VEHICLE_SPEED, got {}",
                v.velocity,
            );
        }
        for _ in 0..200 {
            v.update(0.016, LightState::Green);
            assert!(
                v.velocity >= -f64::EPSILON && v.velocity <= VEHICLE_SPEED + f64::EPSILON,
                "velocity must be between 0 and VEHICLE_SPEED, got {}",
                v.velocity,
            );
        }
    }
}
