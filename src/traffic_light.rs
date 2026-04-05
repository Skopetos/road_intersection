//! Traffic light state machine and cycling logic.
//!
//! The intersection uses a Longest Queue First (LQF) algorithm: after each
//! all-red safety window the controller inspects per-direction vehicle queues
//! and gives green to the direction with the most waiting vehicles. On ties,
//! a round-robin order (N → E → S → W) ensures no direction is starved.
//!
//! Cycle:
//!   1. `Green(D)` — direction D has green, all others red  (dynamic duration)
//!   2. `AllRed`   — all lights red                          (ALL_RED_DURATION seconds)
//!   then repeat, picking the busiest direction next.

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
/// Either one direction has an exclusive green light or all lights are red
/// (the safety window between green phases).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TrafficPhase {
    /// One direction has green; all others are red.
    Green(Direction),
    /// All lights are red (safety window between green phases).
    AllRed,
}

impl TrafficPhase {
    /// Determine the [`LightState`] a given direction should show in this phase.
    fn light_state_for(self, direction: Direction) -> LightState {
        match self {
            TrafficPhase::Green(d) if d == direction => LightState::Green,
            _ => LightState::Red,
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

/// Round-robin service order used for tie-breaking in the LQF algorithm.
const DIRECTION_ORDER: [Direction; 4] = [
    Direction::North,
    Direction::East,
    Direction::South,
    Direction::West,
];

/// Pick the direction with the most waiting vehicles.
///
/// On ties, the direction that comes next in round-robin order after `last`
/// wins, ensuring no direction is permanently starved when all queues are equal.
fn pick_busiest_direction(queues: &QueueCounts, last: Direction) -> Direction {
    let start = DIRECTION_ORDER.iter().position(|&d| d == last).unwrap_or(0);

    let mut best_dir = DIRECTION_ORDER[(start + 1) % 4];
    let mut best_count = queues.for_direction(best_dir);

    for i in 2..=4 {
        let d = DIRECTION_ORDER[(start + i) % 4];
        let count = queues.for_direction(d);
        if count > best_count {
            best_count = count;
            best_dir = d;
        }
    }
    best_dir
}

/// Manages the coordinated cycling of all four traffic lights using a
/// Longest Queue First (LQF) strategy.
///
/// After each all-red safety window the controller picks the direction with
/// the longest waiting queue and gives it green. Ties are broken by
/// round-robin order (N → E → S → W) so no direction is permanently starved.
///
/// Each frame the caller passes delta time to [`TrafficController::update_with_queues`],
/// which ticks the timer and advances the phase when the timer expires.
#[derive(Debug)]
pub struct TrafficController {
    /// Current phase of the intersection cycle.
    phase: TrafficPhase,
    /// Seconds remaining in the current phase.
    timer: f64,
    /// The last direction that was given green; used for round-robin tie-breaking.
    last_green: Direction,
}

impl TrafficController {
    /// Create a new controller starting with North green and a full timer.
    pub fn new() -> Self {
        Self {
            phase: TrafficPhase::Green(Direction::North),
            timer: GREEN_DURATION,
            last_green: Direction::North,
        }
    }

    /// Advance the traffic light cycle by `dt` seconds using zero queues
    /// (round-robin fallback). Convenience wrapper around
    /// [`update_with_queues`](Self::update_with_queues).
    #[allow(dead_code)]
    pub fn update(&mut self, dt: f64) {
        self.update_with_queues(dt, &QueueCounts::default());
    }

    /// Advance the traffic light cycle by `dt` seconds using LQF scheduling.
    ///
    /// When a green phase expires the controller transitions to all-red.
    /// When all-red expires it inspects `queues` and gives green to the
    /// direction with the most waiting vehicles (ties broken by round-robin).
    /// Leftover time is carried forward so that durations remain accurate
    /// regardless of frame rate.
    pub fn update_with_queues(&mut self, dt: f64, queues: &QueueCounts) {
        let total = queues.north + queues.south + queues.east + queues.west;

        // No cars: hold the current green frozen; skip AllRed immediately.
        if total == 0 {
            match self.phase {
                TrafficPhase::Green(_) => return,
                TrafficPhase::AllRed => {
                    self.phase = TrafficPhase::Green(self.last_green);
                    self.timer = GREEN_DURATION;
                    return;
                }
            }
        }

        self.timer -= dt;

        // Handle the case where dt is large enough to skip through one or more
        // phases (e.g. during a lag spike). The while-loop drains excess time.
        while self.timer <= 0.0 {
            match self.phase {
                TrafficPhase::Green(d) => {
                    self.last_green = d;
                    self.phase = TrafficPhase::AllRed;
                    self.timer += ALL_RED_DURATION;
                }
                TrafficPhase::AllRed => {
                    let next_dir = pick_busiest_direction(queues, self.last_green);
                    self.phase = TrafficPhase::Green(next_dir);
                    self.timer += compute_green_duration(queues.for_direction(next_dir));
                }
            }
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

        // The initial Green(North) phase uses GREEN_DURATION. Tick just past it
        // into AllRed. A non-zero queue is required because the controller holds
        // green indefinitely when no vehicles are present.
        let queues = QueueCounts {
            north: 1,
            ..Default::default()
        };
        controller.update_with_queues(GREEN_DURATION + 0.01, &queues);
        controller.apply(&mut lights);

        for light in &lights {
            assert_eq!(light.state, LightState::Red, "all lights should be red");
        }
    }

    #[test]
    fn transitions_to_east_green_after_all_red() {
        let mut controller = TrafficController::new();
        let mut lights = create_initial_lights();

        // East has the only waiting vehicle, so LQF picks East after North.
        // A non-zero total is required to allow phase transitions (the controller
        // holds green when no vehicles are present).
        // Tick through Green(North) + AllRed into Green(East).
        let queues = QueueCounts {
            east: 1,
            ..Default::default()
        };
        controller.update_with_queues(GREEN_DURATION + ALL_RED_DURATION + 0.01, &queues);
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

        // With zero queues, round-robin cycles N → E → S → W → N.
        // Green phases after the first use MIN_GREEN_DURATION; the first uses
        // GREEN_DURATION.
        // Full cycle = GREEN_DURATION + ALL_RED + 3*(MIN_GREEN_DURATION + ALL_RED)
        let full_cycle =
            GREEN_DURATION + ALL_RED_DURATION + 3.0 * (MIN_GREEN_DURATION + ALL_RED_DURATION);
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
        // LQF: after initial Green(North) + AllRed, north still has 8 vehicles
        // so LQF picks North again with duration = MIN_GREEN + 8*0.5 = 5.0s.
        // Advance 4.5s into that second green — North should still be green.
        let queues = QueueCounts {
            north: 8,
            ..Default::default()
        };
        let mut controller = TrafficController::new();
        let mut lights = create_initial_lights();

        // GREEN_DURATION (initial) + ALL_RED + 4.5s into second North green.
        let tick = GREEN_DURATION + ALL_RED_DURATION + 4.5;
        controller.update_with_queues(tick, &queues);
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

        // Advance past the 5.0s green (only 0.5s remain) into AllRed.
        controller.update_with_queues(0.6, &queues);
        controller.apply(&mut lights);

        for light in &lights {
            assert_eq!(
                light.state,
                LightState::Red,
                "should be in all-red after extended green"
            );
        }
    }

    #[test]
    fn lqf_picks_busiest_direction() {
        // South has the most vehicles; LQF should skip the round-robin next
        // (East) and give green directly to South after the first AllRed.
        let queues = QueueCounts {
            south: 5,
            ..Default::default()
        };
        let mut controller = TrafficController::new();
        let mut lights = create_initial_lights();

        // Tick past initial Green(North) + AllRed.
        controller.update_with_queues(GREEN_DURATION + ALL_RED_DURATION + 0.01, &queues);
        controller.apply(&mut lights);

        for light in &lights {
            match light.direction {
                Direction::South => assert_eq!(
                    light.state,
                    LightState::Green,
                    "south should be green — LQF should pick the busiest queue"
                ),
                _ => assert_eq!(light.state, LightState::Red),
            }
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
