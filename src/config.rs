//! Application-wide constants for the road intersection simulation.
//!
//! Every tunable value lives here so that no magic numbers appear in logic code.
//! Other modules import from `config` rather than defining their own constants.

// ---------------------------------------------------------------------------
// Window
// ---------------------------------------------------------------------------

/// Window width in pixels.
pub const WINDOW_WIDTH: u32 = 1200;

/// Window height in pixels.
pub const WINDOW_HEIGHT: u32 = 1200;

/// Title shown in the window's title bar.
pub const WINDOW_TITLE: &str = "Road Intersection";

// ---------------------------------------------------------------------------
// Frame rate
// ---------------------------------------------------------------------------

/// Target frames per second. All frame-cap logic uses this value.
pub const FPS: u32 = 60;

/// Duration of a single frame in milliseconds, derived from `FPS`.
/// Used to cap the game loop so we don't burn CPU spinning faster than needed.
pub const FRAME_DURATION_MS: u32 = 1_000 / FPS;

// ---------------------------------------------------------------------------
// Colors (RGB)
// ---------------------------------------------------------------------------

/// Dark green background representing grass around the roads.
pub const COLOR_GRASS: (u8, u8, u8) = (34, 139, 34);

/// Dark gray for the road surface.
pub const COLOR_ROAD: (u8, u8, u8) = (50, 50, 50);

/// Slightly lighter gray for the intersection area where the two roads overlap.
pub const COLOR_INTERSECTION: (u8, u8, u8) = (70, 70, 70);

/// Yellow for dashed center-line dividers separating opposing lanes.
pub const COLOR_CENTER_LINE: (u8, u8, u8) = (255, 215, 0);

/// White for lane edge markings and stop lines.
pub const COLOR_LANE_EDGE: (u8, u8, u8) = (255, 255, 255);

// ---------------------------------------------------------------------------
// Road geometry
// ---------------------------------------------------------------------------

/// Width of a single lane in pixels.
pub const LANE_WIDTH: u32 = 60;

/// Total road width in pixels (two lanes side by side).
pub const ROAD_WIDTH: u32 = LANE_WIDTH * 2;

/// Center of the road on the x-axis (and y-axis, since the window is square).
pub const ROAD_CENTER: i32 = (WINDOW_WIDTH / 2) as i32;

/// Left/top edge of the road surface relative to the road center.
/// For the NS road this is the left x; for the EW road this is the top y.
pub const ROAD_EDGE_START: i32 = ROAD_CENTER - (ROAD_WIDTH as i32 / 2);

/// Right/bottom edge of the road surface.
pub const ROAD_EDGE_END: i32 = ROAD_CENTER + (ROAD_WIDTH as i32 / 2);

// ---------------------------------------------------------------------------
// Lane markings
// ---------------------------------------------------------------------------

/// Length of each dash in the dashed center line (pixels).
pub const CENTER_DASH_LENGTH: i32 = 20;

/// Gap between dashes in the dashed center line (pixels).
pub const CENTER_DASH_GAP: i32 = 15;

/// Thickness of the dashed center line (pixels).
pub const CENTER_LINE_THICKNESS: u32 = 2;

/// Thickness of the white edge lines along the outer edges of each road (pixels).
pub const EDGE_LINE_THICKNESS: u32 = 2;

/// Thickness of the white stop lines at intersection entries (pixels).
pub const STOP_LINE_THICKNESS: u32 = 4;

// ---------------------------------------------------------------------------
// Traffic light geometry
// ---------------------------------------------------------------------------

/// Size of a traffic light housing along its long axis (pixels).
/// Holds two circles (red + green) with padding.
pub const LIGHT_LONG: u32 = 50;

/// Size of a traffic light housing along its short axis (pixels).
pub const LIGHT_SHORT: u32 = 24;

/// Radius of each indicator circle inside the traffic light (pixels).
pub const LIGHT_CIRCLE_RADIUS: i32 = 8;

/// Offset from the start of the housing (along the long axis) to the first circle center.
pub const LIGHT_CIRCLE_OFFSET_1: i32 = 14;

/// Offset from the start of the housing (along the long axis) to the second circle center.
pub const LIGHT_CIRCLE_OFFSET_2: i32 = 36;

/// Gap between the traffic light housing and the road edge (pixels).
pub const LIGHT_MARGIN: i32 = 6;

// ---------------------------------------------------------------------------
// Traffic light colors
// ---------------------------------------------------------------------------

/// Dark housing rectangle background for the traffic light.
pub const COLOR_LIGHT_HOUSING: (u8, u8, u8) = (30, 30, 30);

/// Bright red — active red signal.
pub const COLOR_RED_BRIGHT: (u8, u8, u8) = (255, 0, 0);

/// Dim red — inactive red signal.
pub const COLOR_RED_DIM: (u8, u8, u8) = (80, 0, 0);

/// Bright green — active green signal.
pub const COLOR_GREEN_BRIGHT: (u8, u8, u8) = (0, 255, 0);

/// Dim green — inactive green signal.
pub const COLOR_GREEN_DIM: (u8, u8, u8) = (0, 80, 0);

// ---------------------------------------------------------------------------
// Traffic light timing
// ---------------------------------------------------------------------------

/// Default duration in seconds for a green phase when no queue data is
/// available. Retained as a fallback; the congestion-aware algorithm uses
/// `MIN_GREEN_DURATION`, `MAX_GREEN_DURATION`, and `GREEN_PER_VEHICLE`.
pub const GREEN_DURATION: f64 = 3.0;

/// Minimum green time in seconds for any direction, even if no vehicles are
/// waiting. Prevents the phase from being skipped entirely.
pub const MIN_GREEN_DURATION: f64 = 1.0;

/// Maximum green time in seconds for any direction. Caps the benefit of
/// congestion so that no single direction starves the others indefinitely.
pub const MAX_GREEN_DURATION: f64 = 8.0;

/// Extra green seconds granted per waiting vehicle in the direction that is
/// about to receive green. Combined with `MIN_GREEN_DURATION` and capped at
/// `MAX_GREEN_DURATION`.
pub const GREEN_PER_VEHICLE: f64 = 0.5;

/// Duration in seconds of the all-red safety phase between green phases.
/// All lights show red during this window to allow the intersection to clear.
pub const ALL_RED_DURATION: f64 = 0.5;

// ---------------------------------------------------------------------------
// Vehicle geometry
// ---------------------------------------------------------------------------

/// Width of a north/south-bound vehicle in pixels (narrower dimension).
pub const VEHICLE_NS_WIDTH: u32 = 20;

/// Height of a north/south-bound vehicle in pixels (longer dimension, along travel axis).
pub const VEHICLE_NS_HEIGHT: u32 = 40;

/// Width of an east/west-bound vehicle in pixels (longer dimension, along travel axis).
pub const VEHICLE_EW_WIDTH: u32 = 40;

/// Height of an east/west-bound vehicle in pixels (narrower dimension).
pub const VEHICLE_EW_HEIGHT: u32 = 20;

/// Default vehicle speed in pixels per second.
pub const VEHICLE_SPEED: f64 = 150.0;

/// Deceleration rate in pixels per second squared.
/// At 300.0 px/s², a vehicle travelling at `VEHICLE_SPEED` (150 px/s) comes to
/// a full stop in 0.5 seconds.
pub const DECELERATION_RATE: f64 = 300.0;

/// Acceleration rate in pixels per second squared.
/// At 200.0 px/s², a vehicle accelerates from rest to `VEHICLE_SPEED` (150 px/s)
/// in 0.75 seconds.
pub const ACCELERATION_RATE: f64 = 200.0;

// ---------------------------------------------------------------------------
// Vehicle spawn points (center positions for each approach direction)
// ---------------------------------------------------------------------------

/// Spawn position for a vehicle coming from the north (heading south).
/// Centered in the southbound lane (x = 540..600), just above the visible window.
pub const SPAWN_NORTH: (f64, f64) = (570.0, -20.0);

/// Spawn position for a vehicle coming from the south (heading north).
/// Centered in the northbound lane (x = 600..660), just below the visible window.
pub const SPAWN_SOUTH: (f64, f64) = (630.0, 1220.0);

/// Spawn position for a vehicle coming from the east (heading west).
/// Centered in the westbound lane (y = 540..600), just right of the visible window.
pub const SPAWN_EAST: (f64, f64) = (1220.0, 570.0);

/// Spawn position for a vehicle coming from the west (heading east).
/// Centered in the eastbound lane (y = 600..660), just left of the visible window.
pub const SPAWN_WEST: (f64, f64) = (-20.0, 630.0);

// ---------------------------------------------------------------------------
// Spawning
// ---------------------------------------------------------------------------

/// Minimum cooldown in seconds between spawning vehicles in the same lane.
/// Prevents key-holding from spamming overlapping vehicles.
pub const SPAWN_COOLDOWN_SECS: f64 = 1.0;

/// Margin in pixels beyond the window edge before a vehicle is despawned.
/// A vehicle whose center is more than this many pixels past any window edge
/// is considered fully off-screen and safe to remove from the simulation.
pub const DESPAWN_MARGIN: f64 = 50.0;

/// Minimum distance in pixels from the spawn point that must be clear of
/// other vehicles before a new vehicle can be spawned in that lane.
/// Prevents spawning on top of a slow-moving or recently spawned vehicle.
pub const SPAWN_SAFETY_DISTANCE: f64 = 80.0;

/// Minimum edge-to-edge gap in pixels between consecutive vehicles in the
/// same lane. When the distance from the trailing vehicle's front edge to
/// the leading vehicle's back edge drops below this value, the trailing
/// vehicle stops to maintain a safe following distance.
/// Set to 60.0 — enough for a visible gap between 40px-long vehicle rectangles.
pub const SAFETY_GAP: f64 = 60.0;

// ---------------------------------------------------------------------------
// Turn path geometry
// ---------------------------------------------------------------------------

/// Number of waypoints generated along each turn arc (or straight crossing)
/// through the intersection. More points produce smoother visual curves.
/// 20 points per quarter-circle arc is sufficient for a 120px intersection.
pub const TURN_ARC_WAYPOINTS: usize = 20;

/// Control point distance for right-turn Bezier curves (pixels).
/// P1 is this far along the entry heading from P0; P2 is this far back
/// along the exit heading from P3.
pub const BEZIER_RIGHT_CONTROL_DIST: f64 = 25.0;

/// Control point distance for left-turn Bezier curves (pixels).
/// Wider curve needs a longer control arm to look natural.
pub const BEZIER_LEFT_CONTROL_DIST: f64 = 50.0;

// ---------------------------------------------------------------------------
// Universal vehicle dimensions (heading-based rendering)
// ---------------------------------------------------------------------------

/// Length of every vehicle along its travel axis (pixels).
/// Used by the rotated-rectangle renderer; replaces the old per-direction
/// width/height pairs.
pub const VEHICLE_LENGTH: f64 = 40.0;

/// Width of every vehicle perpendicular to its travel axis (pixels).
pub const VEHICLE_WIDTH: f64 = 20.0;

// ---------------------------------------------------------------------------
// Route colors (RGB)
// ---------------------------------------------------------------------------

/// Color for vehicles following a straight route — White.
pub const COLOR_ROUTE_STRAIGHT: (u8, u8, u8) = (255, 255, 255);

/// Color for vehicles turning left — Cornflower Blue.
pub const COLOR_ROUTE_LEFT: (u8, u8, u8) = (100, 149, 237);

/// Color for vehicles turning right — Yellow / Gold.
pub const COLOR_ROUTE_RIGHT: (u8, u8, u8) = (255, 215, 0);

// ---------------------------------------------------------------------------
// Stop line positions (f64, for sub-pixel vehicle logic)
// ---------------------------------------------------------------------------
// These define where a vehicle's FRONT EDGE must stop at a red light.
// The vehicle center must be offset by half the vehicle length so the front
// edge sits exactly at the stop line.

/// Stop line y-coordinate for southbound vehicles (Direction::North).
/// The stop line is at the top edge of the intersection.
pub const STOP_LINE_SOUTH_BOUND: f64 = ROAD_EDGE_START as f64;

/// Stop line y-coordinate for northbound vehicles (Direction::South).
/// The stop line is at the bottom edge of the intersection.
pub const STOP_LINE_NORTH_BOUND: f64 = ROAD_EDGE_END as f64;

/// Stop line x-coordinate for westbound vehicles (Direction::East).
/// The stop line is at the right edge of the intersection.
pub const STOP_LINE_WEST_BOUND: f64 = ROAD_EDGE_END as f64;

/// Stop line x-coordinate for eastbound vehicles (Direction::West).
/// The stop line is at the left edge of the intersection.
pub const STOP_LINE_EAST_BOUND: f64 = ROAD_EDGE_START as f64;

// ---------------------------------------------------------------------------
// Intersection exit thresholds (f64)
// ---------------------------------------------------------------------------
// Once a vehicle's center passes these thresholds it has cleared the
// intersection and transitions to the Exiting state.
// Note: with waypoint-based path following (Task 9+), these constants are
// no longer used for state transitions. They are retained for potential use
// by future tasks (e.g. collision zone checks in Task 10).

/// Southbound vehicles exit the intersection when their center y > this value.
#[allow(dead_code)]
pub const EXIT_SOUTH_BOUND: f64 = ROAD_EDGE_END as f64;

/// Northbound vehicles exit the intersection when their center y < this value.
#[allow(dead_code)]
pub const EXIT_NORTH_BOUND: f64 = ROAD_EDGE_START as f64;

/// Westbound vehicles exit the intersection when their center x < this value.
#[allow(dead_code)]
pub const EXIT_WEST_BOUND: f64 = ROAD_EDGE_START as f64;

/// Eastbound vehicles exit the intersection when their center x > this value.
#[allow(dead_code)]
pub const EXIT_EAST_BOUND: f64 = ROAD_EDGE_END as f64;
