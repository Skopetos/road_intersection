//! Traffic light state and positioning.
//!
//! Each traffic light is associated with a [`Direction`] (the direction vehicles
//! are **coming from** toward the intersection) and has a [`LightState`] that
//! determines whether approaching vehicles should stop or proceed.
//!
//! In this task the lights are static — North/South start green, East/West
//! start red. Cycling behaviour will be added in Task 4.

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

/// Create the initial set of four traffic lights.
///
/// North/South pair starts **Green** (vehicles heading southbound and northbound
/// may proceed). East/West pair starts **Red**.
pub fn create_initial_lights() -> Vec<TrafficLight> {
    vec![
        TrafficLight::new(Direction::North, LightState::Green),
        TrafficLight::new(Direction::South, LightState::Green),
        TrafficLight::new(Direction::East, LightState::Red),
        TrafficLight::new(Direction::West, LightState::Red),
    ]
}
