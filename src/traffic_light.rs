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

use crate::config::{ALL_RED_DURATION, GREEN_DURATION};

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
    /// Return the duration in seconds for this phase.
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

/// Manages the coordinated cycling of all four traffic lights.
///
/// Holds the current [`TrafficPhase`] and a countdown timer. Each frame the
/// caller passes delta time to [`TrafficController::update`], which ticks
/// the timer and advances the phase when the timer expires.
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

    /// Advance the traffic light cycle by `dt` seconds.
    ///
    /// When the timer expires the controller transitions to the next phase and
    /// carries any leftover time forward so that phase durations remain accurate
    /// regardless of frame rate.
    pub fn update(&mut self, dt: f64) {
        self.timer -= dt;

        // Handle the case where dt is large enough to skip through one or more
        // phases (e.g. during a lag spike). The while-loop drains excess time.
        while self.timer <= 0.0 {
            self.phase = self.phase.next();
            self.timer += self.phase.duration();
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

        // Tick past the green duration into all-red.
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

        // Tick through NorthGreen + AllRed1 into EastGreen.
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

        // One full cycle: 4 green phases + 4 all-red phases.
        let full_cycle = 4.0 * GREEN_DURATION + 4.0 * ALL_RED_DURATION;
        controller.update(full_cycle + 0.01);
        controller.apply(&mut lights);

        for light in &lights {
            match light.direction {
                Direction::North => assert_eq!(light.state, LightState::Green),
                _ => assert_eq!(light.state, LightState::Red),
            }
        }
    }
}
