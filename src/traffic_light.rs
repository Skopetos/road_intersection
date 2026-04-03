//! Traffic light state machine and cycling logic.
//!
//! The intersection uses an eight-phase cycle that gives each direction its own
//! exclusive green phase, with an all-red safety window between each transition.
//! This prevents any possibility of turning conflicts since only one direction's
//! vehicles move through the intersection at a time.
//!
//! Cycle:
//!   1. `NorthGreen` — North light green, all others red   (GREEN_DURATION seconds)
//!   2. `AllRed1`    — all lights red                       (ALL_RED_DURATION seconds)
//!   3. `EastGreen`  — East light green, all others red     (GREEN_DURATION seconds)
//!   4. `AllRed2`    — all lights red                       (ALL_RED_DURATION seconds)
//!   5. `SouthGreen` — South light green, all others red    (GREEN_DURATION seconds)
//!   6. `AllRed3`    — all lights red                       (ALL_RED_DURATION seconds)
//!   7. `WestGreen`  — West light green, all others red     (GREEN_DURATION seconds)
//!   8. `AllRed4`    — all lights red                       (ALL_RED_DURATION seconds)
//!
//! The cycle then repeats from phase 1.

use crate::config::{
    ALL_RED_DURATION, GREEN_DURATION, GREEN_PER_VEHICLE, MAX_GREEN_DURATION, MIN_GREEN_DURATION,
};

// ---------------------------------------------------------------------------
// Direction
// ---------------------------------------------------------------------------

/// Cardinal direction from which a vehicle approaches the intersection.
///
/// `North` means the vehicle is coming **from** the north (i.e. heading south).
/// This enum is reusable across traffic lights, vehicles, and intersection logic.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Direction {
    /// Vehicle approaches from the north (heading southbound).
    North,
    /// Vehicle approaches from the south (heading northbound).
    South,
    /// Vehicle approaches from the east (heading westbound).
    East,
    /// Vehicle approaches from the west (heading eastbound).
    West,
}

// ---------------------------------------------------------------------------
// LightState
// ---------------------------------------------------------------------------

/// The current signal shown by a traffic light.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LightState {
    /// Vehicles must stop.
    Red,
    /// Vehicles may proceed.
    Green,
}

// ---------------------------------------------------------------------------
// TrafficPhase
// ---------------------------------------------------------------------------

/// Represents the current phase of the intersection-wide traffic cycle.
///
/// Each direction gets its own exclusive green phase, separated by all-red
/// safety windows. The cycle proceeds in strict order:
/// `NorthGreen` → `AllRed1` → `EastGreen` → `AllRed2` → `SouthGreen` →
/// `AllRed3` → `WestGreen` → `AllRed4` → `NorthGreen` → …
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TrafficPhase {
    /// Only the North light is green (southbound vehicles may proceed).
    NorthGreen,
    /// All lights red (safety window after North, before East).
    AllRed1,
    /// Only the East light is green (westbound vehicles may proceed).
    EastGreen,
    /// All lights red (safety window after East, before South).
    AllRed2,
    /// Only the South light is green (northbound vehicles may proceed).
    SouthGreen,
    /// All lights red (safety window after South, before West).
    AllRed3,
    /// Only the West light is green (eastbound vehicles may proceed).
    WestGreen,
    /// All lights red (safety window after West, before North).
    AllRed4,
}

impl TrafficPhase {
    /// Return the fixed duration in seconds for this phase (used as a fallback
    /// for green phases when no queue data is available, and always used for
    /// all-red phases).
    fn duration(self) -> f64 {
        match self {
            TrafficPhase::NorthGreen
            | TrafficPhase::EastGreen
            | TrafficPhase::SouthGreen
            | TrafficPhase::WestGreen => GREEN_DURATION,
            TrafficPhase::AllRed1
            | TrafficPhase::AllRed2
            | TrafficPhase::AllRed3
            | TrafficPhase::AllRed4 => ALL_RED_DURATION,
        }
    }

    /// Return the [`Direction`] that has a green light during this phase, or
    /// `None` for all-red phases.
    fn green_direction(self) -> Option<Direction> {
        match self {
            TrafficPhase::NorthGreen => Some(Direction::North),
            TrafficPhase::EastGreen => Some(Direction::East),
            TrafficPhase::SouthGreen => Some(Direction::South),
            TrafficPhase::WestGreen => Some(Direction::West),
            _ => None,
        }
    }

    /// Return the next phase in the cycle.
    fn next(self) -> TrafficPhase {
        match self {
            TrafficPhase::NorthGreen => TrafficPhase::AllRed1,
            TrafficPhase::AllRed1 => TrafficPhase::EastGreen,
            TrafficPhase::EastGreen => TrafficPhase::AllRed2,
            TrafficPhase::AllRed2 => TrafficPhase::SouthGreen,
            TrafficPhase::SouthGreen => TrafficPhase::AllRed3,
            TrafficPhase::AllRed3 => TrafficPhase::WestGreen,
            TrafficPhase::WestGreen => TrafficPhase::AllRed4,
            TrafficPhase::AllRed4 => TrafficPhase::NorthGreen,
        }
    }

    /// Determine the [`LightState`] a given direction should show in this phase.
    fn light_state_for(self, direction: Direction) -> LightState {
        match self {
            TrafficPhase::NorthGreen => {
                if direction == Direction::North {
                    LightState::Green
                } else {
                    LightState::Red
                }
            }
            TrafficPhase::EastGreen => {
                if direction == Direction::East {
                    LightState::Green
                } else {
                    LightState::Red
                }
            }
            TrafficPhase::SouthGreen => {
                if direction == Direction::South {
                    LightState::Green
                } else {
                    LightState::Red
                }
            }
            TrafficPhase::WestGreen => {
                if direction == Direction::West {
                    LightState::Green
                } else {
                    LightState::Red
                }
            }
            TrafficPhase::AllRed1
            | TrafficPhase::AllRed2
            | TrafficPhase::AllRed3
            | TrafficPhase::AllRed4 => LightState::Red,
        }
    }
}

// ---------------------------------------------------------------------------
// TrafficLight
// ---------------------------------------------------------------------------

/// A single traffic light positioned at one entry of the intersection.
#[derive(Debug, Clone)]
pub struct TrafficLight {
    /// The approach direction this light controls.
    pub direction: Direction,
    /// Current signal state.
    pub state: LightState,
}

impl TrafficLight {
    /// Create a new traffic light for the given direction and initial state.
    pub fn new(direction: Direction, state: LightState) -> Self {
        Self { direction, state }
    }
}

// ---------------------------------------------------------------------------
// TrafficController
// ---------------------------------------------------------------------------

/// Per-direction queue counts passed to the traffic controller each frame
/// so it can compute congestion-aware green durations.
#[derive(Debug, Clone, Copy, Default)]
pub struct QueueCounts {
    /// Number of vehicles waiting/approaching from the north (heading south).
    pub north: usize,
    /// Number of vehicles waiting/approaching from the south (heading north).
    pub south: usize,
    /// Number of vehicles waiting/approaching from the east (heading west).
    pub east: usize,
    /// Number of vehicles waiting/approaching from the west (heading east).
    pub west: usize,
}

impl QueueCounts {
    /// Return the queue count for the given direction.
    pub fn for_direction(&self, dir: Direction) -> usize {
        match dir {
            Direction::North => self.north,
            Direction::South => self.south,
            Direction::East => self.east,
            Direction::West => self.west,
        }
    }
}

/// Compute the dynamic green duration for a direction based on its queue length.
///
/// Formula: `clamp(MIN_GREEN_DURATION + queue_count * GREEN_PER_VEHICLE, MIN_GREEN_DURATION, MAX_GREEN_DURATION)`
///
/// If no vehicles are waiting the direction still gets `MIN_GREEN_DURATION` to
/// avoid completely skipping it (a vehicle may arrive mid-phase).
fn compute_green_duration(queue_count: usize) -> f64 {
    let raw = MIN_GREEN_DURATION + queue_count as f64 * GREEN_PER_VEHICLE;
    raw.clamp(MIN_GREEN_DURATION, MAX_GREEN_DURATION)
}

/// Manages the coordinated cycling of all four traffic lights.
///
/// Holds the current [`TrafficPhase`] and a countdown timer. Each frame the
/// caller passes delta time to [`TrafficController::update`], which ticks
/// the timer and advances the phase when the timer expires.
///
/// When queue counts are provided via [`TrafficController::update_with_queues`],
/// the controller computes a congestion-aware green duration at the start of
/// each green phase. Busier directions receive longer green time (up to
/// `MAX_GREEN_DURATION`), while idle directions get `MIN_GREEN_DURATION`.
#[derive(Debug)]
pub struct TrafficController {
    /// Current phase of the intersection cycle.
    phase: TrafficPhase,
    /// Seconds remaining in the current phase.
    timer: f64,
}

impl TrafficController {
    /// Create a new controller starting in the `NorthGreen` phase with a full timer.
    pub fn new() -> Self {
        let phase = TrafficPhase::NorthGreen;
        Self {
            phase,
            timer: phase.duration(),
        }
    }

    /// Advance the traffic light cycle by `dt` seconds (fixed-duration fallback).
    ///
    /// When the timer expires the controller transitions to the next phase and
    /// carries any leftover time forward so that phase durations remain accurate
    /// regardless of frame rate. Green phases use `MIN_GREEN_DURATION` (zero
    /// queues). This method is a convenience wrapper around
    /// [`update_with_queues`](Self::update_with_queues).
    #[allow(dead_code)]
    pub fn update(&mut self, dt: f64) {
        self.update_with_queues(dt, &QueueCounts::default());
    }

    /// Advance the traffic light cycle by `dt` seconds using congestion-aware
    /// green durations derived from the given queue counts.
    ///
    /// When the timer expires and the next phase is a green phase, its duration
    /// is computed from the queue length for that direction. All-red phases
    /// always use the fixed `ALL_RED_DURATION`.
    pub fn update_with_queues(&mut self, dt: f64, queues: &QueueCounts) {
        self.timer -= dt;

        // Handle the case where dt is large enough to skip through one or more
        // phases (e.g. during a lag spike). The while-loop drains excess time.
        while self.timer <= 0.0 {
            self.phase = self.phase.next();
            self.timer += Self::phase_duration(self.phase, queues);
        }
    }

    /// Compute the duration for a phase, using congestion-aware timing for
    /// green phases and fixed timing for all-red phases.
    fn phase_duration(phase: TrafficPhase, queues: &QueueCounts) -> f64 {
        if let Some(dir) = phase.green_direction() {
            compute_green_duration(queues.for_direction(dir))
        } else {
            ALL_RED_DURATION
        }
    }

    /// Apply the current phase to a slice of [`TrafficLight`]s, setting each
    /// light's state to match the active phase.
    pub fn apply(&self, lights: &mut [TrafficLight]) {
        for light in lights.iter_mut() {
            light.state = self.phase.light_state_for(light.direction);
        }
    }

    /// Query the current [`LightState`] for a given approach direction.
    ///
    /// This allows vehicles to check whether their light is red or green
    /// without needing direct access to the traffic light slice.
    pub fn light_state_for_direction(&self, direction: Direction) -> LightState {
        self.phase.light_state_for(direction)
    }
}

// ---------------------------------------------------------------------------
// Convenience constructors
// ---------------------------------------------------------------------------

/// Create the initial set of four traffic lights.
///
/// All lights start **Red** since the controller will immediately apply the
/// correct state for the initial `NorthGreen` phase.
pub fn create_initial_lights() -> Vec<TrafficLight> {
    vec![
        TrafficLight::new(Direction::North, LightState::Red),
        TrafficLight::new(Direction::South, LightState::Red),
        TrafficLight::new(Direction::East, LightState::Red),
        TrafficLight::new(Direction::West, LightState::Red),
    ]
}

// ---------------------------------------------------------------------------
// Tests
// ---------------------------------------------------------------------------

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn initial_phase_is_north_green() {
        let controller = TrafficController::new();
        let mut lights = create_initial_lights();
        controller.apply(&mut lights);

        for light in &lights {
            match light.direction {
                Direction::North => assert_eq!(light.state, LightState::Green),
                _ => assert_eq!(light.state, LightState::Red),
            }
        }
    }

    #[test]
    fn transitions_to_all_red_after_green() {
        let mut controller = TrafficController::new();
        let mut lights = create_initial_lights();

        // The initial NorthGreen phase uses the fixed GREEN_DURATION (set at
        // construction time). Tick just past it into AllRed1.
        controller.update(GREEN_DURATION + 0.01);
        controller.apply(&mut lights);

        for light in &lights {
            assert_eq!(light.state, LightState::Red, "all lights should be red");
        }
    }

    #[test]
    fn transitions_to_east_green_after_all_red() {
        let mut controller = TrafficController::new();
        let mut lights = create_initial_lights();

        // Tick through NorthGreen (fixed GREEN_DURATION) + AllRed1 into EastGreen.
        controller.update(GREEN_DURATION + ALL_RED_DURATION + 0.01);
        controller.apply(&mut lights);

        for light in &lights {
            match light.direction {
                Direction::East => assert_eq!(light.state, LightState::Green),
                _ => assert_eq!(light.state, LightState::Red),
            }
        }
    }

    #[test]
    fn full_cycle_returns_to_north_green() {
        let mut controller = TrafficController::new();
        let mut lights = create_initial_lights();

        // With zero queues (default update), green phases after the initial one
        // use MIN_GREEN_DURATION. The first NorthGreen uses the fixed
        // GREEN_DURATION set at construction.
        // Cycle: GREEN_DURATION + ALL_RED + 3*(MIN_GREEN_DURATION + ALL_RED)
        let full_cycle = GREEN_DURATION
            + ALL_RED_DURATION
            + 3.0 * (MIN_GREEN_DURATION + ALL_RED_DURATION);
        controller.update(full_cycle + 0.01);
        controller.apply(&mut lights);

        for light in &lights {
            match light.direction {
                Direction::North => assert_eq!(light.state, LightState::Green),
                _ => assert_eq!(light.state, LightState::Red),
            }
        }
    }

    #[test]
    fn congestion_extends_green_duration() {
        // With 8 waiting vehicles at 0.5s each: 2.0 + 8*0.5 = 6.0s green.
        let queues = QueueCounts {
            north: 8,
            ..Default::default()
        };
        let mut controller = TrafficController::new();
        let mut lights = create_initial_lights();

        // Advance past the initial fixed NorthGreen into AllRed1, then into
        // EastGreen (0 queue → MIN_GREEN), then AllRed2, then SouthGreen (0),
        // AllRed3, WestGreen (0), AllRed4, and back to NorthGreen.
        // This time NorthGreen should get the congestion-aware duration.
        let first_cycle = GREEN_DURATION
            + ALL_RED_DURATION
            + 3.0 * (MIN_GREEN_DURATION + ALL_RED_DURATION);
        // Now we are at the start of the second NorthGreen with 8 vehicles.
        // The congestion-aware duration = MIN_GREEN + 8*0.5 = 1.0 + 4.0 = 5.0.
        // Advance 4.5s — should still be in NorthGreen.
        controller.update_with_queues(first_cycle + 4.5, &queues);
        controller.apply(&mut lights);

        for light in &lights {
            match light.direction {
                Direction::North => assert_eq!(
                    light.state,
                    LightState::Green,
                    "north should still be green with extended duration"
                ),
                _ => assert_eq!(light.state, LightState::Red),
            }
        }

        // Advance past the 5.0s green into AllRed1.
        controller.update_with_queues(0.6, &queues);
        controller.apply(&mut lights);

        for light in &lights {
            assert_eq!(light.state, LightState::Red, "should be in all-red after extended green");
        }
    }

    #[test]
    fn green_duration_capped_at_maximum() {
        // With 100 vehicles: 2.0 + 100*0.5 = 52.0, but capped at MAX_GREEN_DURATION (8.0).
        let duration = compute_green_duration(100);
        assert!(
            (duration - MAX_GREEN_DURATION).abs() < f64::EPSILON,
            "green duration should be capped at MAX_GREEN_DURATION"
        );
    }

    #[test]
    fn green_duration_minimum_with_no_vehicles() {
        let duration = compute_green_duration(0);
        assert!(
            (duration - MIN_GREEN_DURATION).abs() < f64::EPSILON,
            "green duration with 0 vehicles should be MIN_GREEN_DURATION"
        );
    }

    #[test]
    fn green_duration_scales_with_queue() {
        // 4 vehicles: 2.0 + 4*0.5 = 4.0
        let duration = compute_green_duration(4);
        let expected = MIN_GREEN_DURATION + 4.0 * GREEN_PER_VEHICLE;
        assert!(
            (duration - expected).abs() < f64::EPSILON,
            "expected {expected}, got {duration}"
        );
    }

    #[test]
    fn queue_counts_for_direction() {
        let q = QueueCounts {
            north: 3,
            south: 5,
            east: 1,
            west: 7,
        };
        assert_eq!(q.for_direction(Direction::North), 3);
        assert_eq!(q.for_direction(Direction::South), 5);
        assert_eq!(q.for_direction(Direction::East), 1);
        assert_eq!(q.for_direction(Direction::West), 7);
    }
}
