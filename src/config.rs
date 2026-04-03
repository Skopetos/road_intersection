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
