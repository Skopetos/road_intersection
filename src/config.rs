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
