//! Road geometry definitions and drawing logic.
//!
//! This module defines the static geometry of the two crossing roads
//! (north-south and east-west), their lane markings, and the intersection
//! area. All pixel coordinates derive from constants in [`crate::config`].

use sdl2::pixels::Color;
use sdl2::rect::Rect;
use sdl2::render::Canvas;
use sdl2::video::Window;

use crate::config::{
    CENTER_DASH_GAP, CENTER_DASH_LENGTH, CENTER_LINE_THICKNESS, COLOR_CENTER_LINE,
    COLOR_INTERSECTION, COLOR_LANE_EDGE, COLOR_ROAD, EDGE_LINE_THICKNESS, LANE_WIDTH,
    ROAD_CENTER, ROAD_EDGE_END, ROAD_EDGE_START, ROAD_WIDTH, STOP_LINE_THICKNESS,
    WINDOW_HEIGHT, WINDOW_WIDTH,
};

/// Draw the complete road layout onto the canvas.
///
/// Drawing order (back to front):
/// 1. Road surfaces (dark gray)
/// 2. Intersection overlay (lighter gray)
/// 3. White edge lines along outer road borders
/// 4. Dashed yellow center lines dividing each road into two lanes
/// 5. White stop lines at each intersection entry
pub fn draw_roads(canvas: &mut Canvas<Window>) -> Result<(), String> {
    draw_road_surfaces(canvas)?;
    draw_intersection(canvas)?;
    draw_edge_lines(canvas)?;
    draw_center_lines(canvas)?;
    draw_stop_lines(canvas)?;
    Ok(())
}

// ---------------------------------------------------------------------------
// Road surfaces
// ---------------------------------------------------------------------------

/// Draw the two road rectangles (NS full-height strip, EW full-width strip).
fn draw_road_surfaces(canvas: &mut Canvas<Window>) -> Result<(), String> {
    let road_color = Color::RGB(COLOR_ROAD.0, COLOR_ROAD.1, COLOR_ROAD.2);
    canvas.set_draw_color(road_color);

    // North-south road: full window height, centered horizontally.
    canvas.fill_rect(Rect::new(
        ROAD_EDGE_START,
        0,
        ROAD_WIDTH,
        WINDOW_HEIGHT,
    ))?;

    // East-west road: full window width, centered vertically.
    canvas.fill_rect(Rect::new(
        0,
        ROAD_EDGE_START,
        WINDOW_WIDTH,
        ROAD_WIDTH,
    ))?;

    Ok(())
}

// ---------------------------------------------------------------------------
// Intersection overlay
// ---------------------------------------------------------------------------

/// Draw a lighter gray rectangle where the two roads overlap.
fn draw_intersection(canvas: &mut Canvas<Window>) -> Result<(), String> {
    let color = Color::RGB(
        COLOR_INTERSECTION.0,
        COLOR_INTERSECTION.1,
        COLOR_INTERSECTION.2,
    );
    canvas.set_draw_color(color);

    canvas.fill_rect(Rect::new(
        ROAD_EDGE_START,
        ROAD_EDGE_START,
        ROAD_WIDTH,
        ROAD_WIDTH,
    ))?;

    Ok(())
}

// ---------------------------------------------------------------------------
// Edge lines
// ---------------------------------------------------------------------------

/// Draw thin white lines along the outer edges of each road.
///
/// For the NS road: vertical lines at x = ROAD_EDGE_START and x = ROAD_EDGE_END.
/// For the EW road: horizontal lines at y = ROAD_EDGE_START and y = ROAD_EDGE_END.
/// Lines skip the intersection area so they do not overlap the intersection square.
fn draw_edge_lines(canvas: &mut Canvas<Window>) -> Result<(), String> {
    let edge_color = Color::RGB(COLOR_LANE_EDGE.0, COLOR_LANE_EDGE.1, COLOR_LANE_EDGE.2);
    canvas.set_draw_color(edge_color);

    let thickness = EDGE_LINE_THICKNESS as i32;

    // --- NS road vertical edge lines (skip intersection zone) ---

    // Left edge of NS road — above intersection.
    canvas.fill_rect(Rect::new(
        ROAD_EDGE_START - thickness,
        0,
        EDGE_LINE_THICKNESS,
        ROAD_EDGE_START as u32,
    ))?;
    // Left edge of NS road — below intersection.
    canvas.fill_rect(Rect::new(
        ROAD_EDGE_START - thickness,
        ROAD_EDGE_END,
        EDGE_LINE_THICKNESS,
        (WINDOW_HEIGHT as i32 - ROAD_EDGE_END) as u32,
    ))?;

    // Right edge of NS road — above intersection.
    canvas.fill_rect(Rect::new(
        ROAD_EDGE_END,
        0,
        EDGE_LINE_THICKNESS,
        ROAD_EDGE_START as u32,
    ))?;
    // Right edge of NS road — below intersection.
    canvas.fill_rect(Rect::new(
        ROAD_EDGE_END,
        ROAD_EDGE_END,
        EDGE_LINE_THICKNESS,
        (WINDOW_HEIGHT as i32 - ROAD_EDGE_END) as u32,
    ))?;

    // --- EW road horizontal edge lines (skip intersection zone) ---

    // Top edge of EW road — left of intersection.
    canvas.fill_rect(Rect::new(
        0,
        ROAD_EDGE_START - thickness,
        ROAD_EDGE_START as u32,
        EDGE_LINE_THICKNESS,
    ))?;
    // Top edge of EW road — right of intersection.
    canvas.fill_rect(Rect::new(
        ROAD_EDGE_END,
        ROAD_EDGE_START - thickness,
        (WINDOW_WIDTH as i32 - ROAD_EDGE_END) as u32,
        EDGE_LINE_THICKNESS,
    ))?;

    // Bottom edge of EW road — left of intersection.
    canvas.fill_rect(Rect::new(
        0,
        ROAD_EDGE_END,
        ROAD_EDGE_START as u32,
        EDGE_LINE_THICKNESS,
    ))?;
    // Bottom edge of EW road — right of intersection.
    canvas.fill_rect(Rect::new(
        ROAD_EDGE_END,
        ROAD_EDGE_END,
        (WINDOW_WIDTH as i32 - ROAD_EDGE_END) as u32,
        EDGE_LINE_THICKNESS,
    ))?;

    Ok(())
}

// ---------------------------------------------------------------------------
// Center lines (dashed yellow)
// ---------------------------------------------------------------------------

/// Draw dashed yellow center lines that divide each road into two lanes.
///
/// The NS road center line is a vertical dashed line at x = ROAD_CENTER.
/// The EW road center line is a horizontal dashed line at y = ROAD_CENTER.
/// Dashes skip the intersection area.
fn draw_center_lines(canvas: &mut Canvas<Window>) -> Result<(), String> {
    let center_color = Color::RGB(
        COLOR_CENTER_LINE.0,
        COLOR_CENTER_LINE.1,
        COLOR_CENTER_LINE.2,
    );
    canvas.set_draw_color(center_color);

    let half_thick = CENTER_LINE_THICKNESS as i32 / 2;
    let dash_stride = CENTER_DASH_LENGTH + CENTER_DASH_GAP;

    // --- NS road vertical center line ---
    // Above the intersection (y from 0 up to ROAD_EDGE_START).
    draw_vertical_dashes(canvas, ROAD_CENTER - half_thick, 0, ROAD_EDGE_START)?;
    // Below the intersection (y from ROAD_EDGE_END to window bottom).
    draw_vertical_dashes(canvas, ROAD_CENTER - half_thick, ROAD_EDGE_END, WINDOW_HEIGHT as i32)?;

    // --- EW road horizontal center line ---
    // Left of the intersection (x from 0 up to ROAD_EDGE_START).
    let mut x = 0;
    while x < ROAD_EDGE_START {
        let dash_end = (x + CENTER_DASH_LENGTH).min(ROAD_EDGE_START);
        let width = (dash_end - x) as u32;
        if width > 0 {
            canvas.fill_rect(Rect::new(
                x,
                ROAD_CENTER - half_thick,
                width,
                CENTER_LINE_THICKNESS,
            ))?;
        }
        x += dash_stride;
    }
    // Right of the intersection.
    let mut x = ROAD_EDGE_END;
    while x < WINDOW_WIDTH as i32 {
        let dash_end = (x + CENTER_DASH_LENGTH).min(WINDOW_WIDTH as i32);
        let width = (dash_end - x) as u32;
        if width > 0 {
            canvas.fill_rect(Rect::new(
                x,
                ROAD_CENTER - half_thick,
                width,
                CENTER_LINE_THICKNESS,
            ))?;
        }
        x += dash_stride;
    }

    Ok(())
}

/// Helper: draw vertical dashes along a column from `y_start` to `y_end`.
fn draw_vertical_dashes(
    canvas: &mut Canvas<Window>,
    x: i32,
    y_start: i32,
    y_end: i32,
) -> Result<(), String> {
    let dash_stride = CENTER_DASH_LENGTH + CENTER_DASH_GAP;
    let mut y = y_start;
    while y < y_end {
        let dash_bottom = (y + CENTER_DASH_LENGTH).min(y_end);
        let height = (dash_bottom - y) as u32;
        if height > 0 {
            canvas.fill_rect(Rect::new(x, y, CENTER_LINE_THICKNESS, height))?;
        }
        y += dash_stride;
    }
    Ok(())
}

// ---------------------------------------------------------------------------
// Stop lines
// ---------------------------------------------------------------------------

/// Draw thick white stop lines at each of the four intersection entries.
///
/// Each stop line spans the width of its respective lane (one lane, 60 px).
///
/// Positions:
///   - Southbound: horizontal line at y = ROAD_EDGE_START, spanning x = 540..600
///   - Northbound: horizontal line at y = ROAD_EDGE_END, spanning x = 600..660
///   - Westbound:  vertical line at x = ROAD_EDGE_END, spanning y = 540..600
///   - Eastbound:  vertical line at x = ROAD_EDGE_START, spanning y = 600..660
fn draw_stop_lines(canvas: &mut Canvas<Window>) -> Result<(), String> {
    let stop_color = Color::RGB(COLOR_LANE_EDGE.0, COLOR_LANE_EDGE.1, COLOR_LANE_EDGE.2);
    canvas.set_draw_color(stop_color);

    let thickness = STOP_LINE_THICKNESS;

    // Southbound stop line (vehicles traveling top-to-bottom, left lane x=540..600).
    // The line sits just above the intersection edge.
    canvas.fill_rect(Rect::new(
        ROAD_EDGE_START,
        ROAD_EDGE_START - thickness as i32,
        LANE_WIDTH,
        thickness,
    ))?;

    // Northbound stop line (vehicles traveling bottom-to-top, right lane x=600..660).
    // The line sits just below the intersection edge.
    canvas.fill_rect(Rect::new(
        ROAD_CENTER,
        ROAD_EDGE_END,
        LANE_WIDTH,
        thickness,
    ))?;

    // Westbound stop line (vehicles traveling right-to-left, top lane y=540..600).
    // The line sits just to the right of the intersection edge.
    canvas.fill_rect(Rect::new(
        ROAD_EDGE_END,
        ROAD_EDGE_START,
        thickness,
        LANE_WIDTH,
    ))?;

    // Eastbound stop line (vehicles traveling left-to-right, bottom lane y=600..660).
    // The line sits just to the left of the intersection edge.
    canvas.fill_rect(Rect::new(
        ROAD_EDGE_START - thickness as i32,
        ROAD_CENTER,
        thickness,
        LANE_WIDTH,
    ))?;

    Ok(())
}
