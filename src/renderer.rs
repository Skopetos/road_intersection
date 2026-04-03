//! Top-level rendering module.
//!
//! Orchestrates all draw calls for each frame. Draws every visual layer in
//! strict back-to-front order so that later layers paint on top of earlier ones.
//!
//! Layer order:
//! 1. Grass background (cleared in the game loop before calling this module)
//! 2. Road surfaces, intersection, lane markings, stop lines
//! 3. Traffic lights
//! 4. (Future) Vehicles
//! 5. (Future) HUD overlay

use sdl2::pixels::Color;
use sdl2::rect::Rect;
use sdl2::render::Canvas;
use sdl2::video::Window;

use crate::config::{
    COLOR_GREEN_BRIGHT, COLOR_GREEN_DIM, COLOR_LIGHT_HOUSING, COLOR_RED_BRIGHT,
    COLOR_RED_DIM, LIGHT_CIRCLE_OFFSET_1, LIGHT_CIRCLE_OFFSET_2, LIGHT_CIRCLE_RADIUS,
    LIGHT_LONG, LIGHT_MARGIN, LIGHT_SHORT, ROAD_EDGE_END, ROAD_EDGE_START,
    VEHICLE_EW_HEIGHT, VEHICLE_EW_WIDTH, VEHICLE_NS_HEIGHT, VEHICLE_NS_WIDTH,
};
use crate::road;
use crate::traffic_light::{Direction, LightState, TrafficLight};
use crate::vehicle::Vehicle;

/// Render the entire scene onto the canvas.
///
/// The canvas is expected to have already been cleared to the grass
/// background color before this function is called.
///
/// Layer order: roads -> traffic lights -> vehicles.
pub fn draw(
    canvas: &mut Canvas<Window>,
    lights: &[TrafficLight],
    vehicles: &[Vehicle],
) -> Result<(), String> {
    road::draw_roads(canvas)?;
    draw_traffic_lights(canvas, lights)?;
    draw_vehicles(canvas, vehicles)?;
    Ok(())
}

// ---------------------------------------------------------------------------
// Traffic lights
// ---------------------------------------------------------------------------

/// Draw all traffic lights onto the canvas.
///
/// Each light is placed symmetrically at one of the four corners of the
/// intersection. The light is oriented to face the approaching driver:
///
/// ```text
///              Southbound ↓
///     [LIGHT]
///     ════════╬════╬════════
///             ║    ║        ← Westbound
///     ════════╬════╬════════
///                     [LIGHT]
///              ↑ Northbound
/// ```
///
/// - Southbound light → top-left corner, vertical, red on top (driver looks down)
/// - Northbound light → bottom-right corner, vertical, red on bottom from bird's eye
///   (driver looks up, sees red on top from their perspective)
/// - Westbound light  → top-right corner, horizontal, oriented for driver looking left
/// - Eastbound light  → bottom-left corner, horizontal, oriented for driver looking right
fn draw_traffic_lights(
    canvas: &mut Canvas<Window>,
    lights: &[TrafficLight],
) -> Result<(), String> {
    for light in lights {
        draw_single_light(canvas, light)?;
    }
    Ok(())
}

/// Draw one traffic light at its corner position, oriented for the approaching driver.
fn draw_single_light(canvas: &mut Canvas<Window>, light: &TrafficLight) -> Result<(), String> {
    // Determine housing rectangle position/size and circle centers based on direction.
    // Each light sits at a corner of the intersection, just outside the road edge.
    let (housing_rect, red_center, green_center) = match light.direction {
        Direction::North => {
            // Southbound drivers (coming from top). Light at top-left corner.
            // Vertical housing. Driver looks downward → red on top, green on bottom.
            let x = ROAD_EDGE_START - LIGHT_MARGIN - LIGHT_SHORT as i32;
            let y = ROAD_EDGE_START - LIGHT_MARGIN - LIGHT_LONG as i32;
            let rect = Rect::new(x, y, LIGHT_SHORT, LIGHT_LONG);
            let cx = x + LIGHT_SHORT as i32 / 2;
            let red = (cx, y + LIGHT_CIRCLE_OFFSET_1);
            let green = (cx, y + LIGHT_CIRCLE_OFFSET_2);
            (rect, red, green)
        }
        Direction::South => {
            // Northbound drivers (coming from bottom). Light at bottom-right corner.
            // Vertical housing. Driver looks upward → from bird's eye: green on top, red on bottom
            // (so the driver sees red on top from their perspective).
            let x = ROAD_EDGE_END + LIGHT_MARGIN;
            let y = ROAD_EDGE_END + LIGHT_MARGIN;
            let rect = Rect::new(x, y, LIGHT_SHORT, LIGHT_LONG);
            let cx = x + LIGHT_SHORT as i32 / 2;
            let red = (cx, y + LIGHT_CIRCLE_OFFSET_2);   // red at bottom (top for driver)
            let green = (cx, y + LIGHT_CIRCLE_OFFSET_1); // green at top (bottom for driver)
            (rect, red, green)
        }
        Direction::East => {
            // Westbound drivers (coming from right). Light at top-right corner.
            // Horizontal housing. Driver looks leftward → from bird's eye: green on left, red on right
            // (so driver sees red on top-equivalent from their perspective).
            let x = ROAD_EDGE_END + LIGHT_MARGIN;
            let y = ROAD_EDGE_START - LIGHT_MARGIN - LIGHT_SHORT as i32;
            let rect = Rect::new(x, y, LIGHT_LONG, LIGHT_SHORT);
            let cy = y + LIGHT_SHORT as i32 / 2;
            let red = (x + LIGHT_CIRCLE_OFFSET_2, cy);   // red on right (top for driver)
            let green = (x + LIGHT_CIRCLE_OFFSET_1, cy); // green on left (bottom for driver)
            (rect, red, green)
        }
        Direction::West => {
            // Eastbound drivers (coming from left). Light at bottom-left corner.
            // Horizontal housing. Driver looks rightward → from bird's eye: red on left, green on right
            // (so driver sees red on top-equivalent from their perspective).
            let x = ROAD_EDGE_START - LIGHT_MARGIN - LIGHT_LONG as i32;
            let y = ROAD_EDGE_END + LIGHT_MARGIN;
            let rect = Rect::new(x, y, LIGHT_LONG, LIGHT_SHORT);
            let cy = y + LIGHT_SHORT as i32 / 2;
            let red = (x + LIGHT_CIRCLE_OFFSET_1, cy);   // red on left (top for driver)
            let green = (x + LIGHT_CIRCLE_OFFSET_2, cy); // green on right (bottom for driver)
            (rect, red, green)
        }
    };

    // --- Draw housing rectangle ---
    let housing_color = Color::RGB(
        COLOR_LIGHT_HOUSING.0,
        COLOR_LIGHT_HOUSING.1,
        COLOR_LIGHT_HOUSING.2,
    );
    canvas.set_draw_color(housing_color);
    canvas.fill_rect(housing_rect)?;

    // --- Draw red circle ---
    let red_color = match light.state {
        LightState::Red => Color::RGB(COLOR_RED_BRIGHT.0, COLOR_RED_BRIGHT.1, COLOR_RED_BRIGHT.2),
        LightState::Green => Color::RGB(COLOR_RED_DIM.0, COLOR_RED_DIM.1, COLOR_RED_DIM.2),
    };
    draw_filled_circle(canvas, red_center.0, red_center.1, LIGHT_CIRCLE_RADIUS, red_color)?;

    // --- Draw green circle ---
    let green_color = match light.state {
        LightState::Green => {
            Color::RGB(COLOR_GREEN_BRIGHT.0, COLOR_GREEN_BRIGHT.1, COLOR_GREEN_BRIGHT.2)
        }
        LightState::Red => Color::RGB(COLOR_GREEN_DIM.0, COLOR_GREEN_DIM.1, COLOR_GREEN_DIM.2),
    };
    draw_filled_circle(canvas, green_center.0, green_center.1, LIGHT_CIRCLE_RADIUS, green_color)?;

    Ok(())
}

// ---------------------------------------------------------------------------
// Vehicles
// ---------------------------------------------------------------------------

/// Draw all vehicles onto the canvas.
///
/// Each vehicle is rendered as a colored rectangle whose dimensions depend on
/// its travel direction: taller for north/south-bound, wider for east/west-bound.
/// The rectangle is centered on the vehicle's `pos`.
fn draw_vehicles(canvas: &mut Canvas<Window>, vehicles: &[Vehicle]) -> Result<(), String> {
    for vehicle in vehicles {
        draw_single_vehicle(canvas, vehicle)?;
    }
    Ok(())
}

/// Draw a single vehicle as a colored rectangle centered on its position.
fn draw_single_vehicle(canvas: &mut Canvas<Window>, vehicle: &Vehicle) -> Result<(), String> {
    let (width, height) = match vehicle.direction {
        Direction::North | Direction::South => (VEHICLE_NS_WIDTH, VEHICLE_NS_HEIGHT),
        Direction::East | Direction::West => (VEHICLE_EW_WIDTH, VEHICLE_EW_HEIGHT),
    };

    // Convert center position to top-left corner for the SDL2 Rect.
    let x = vehicle.pos.0 as i32 - (width as i32 / 2);
    let y = vehicle.pos.1 as i32 - (height as i32 / 2);

    let color = Color::RGB(vehicle.color.0, vehicle.color.1, vehicle.color.2);
    canvas.set_draw_color(color);
    canvas.fill_rect(Rect::new(x, y, width, height))?;

    Ok(())
}

// ---------------------------------------------------------------------------
// Circle helper
// ---------------------------------------------------------------------------

/// Draw a filled circle using the midpoint circle scan-line approach.
///
/// SDL2 does not provide a native filled-circle primitive, so we draw
/// horizontal line spans for each row of the circle. This is efficient
/// and produces a clean anti-alias-free disc.
fn draw_filled_circle(
    canvas: &mut Canvas<Window>,
    cx: i32,
    cy: i32,
    radius: i32,
    color: Color,
) -> Result<(), String> {
    canvas.set_draw_color(color);

    // Scan from top to bottom of the circle's bounding box.
    for dy in -radius..=radius {
        // Horizontal half-width at this row, derived from the circle equation.
        let dx = ((radius * radius - dy * dy) as f64).sqrt() as i32;
        canvas.draw_line(
            sdl2::rect::Point::new(cx - dx, cy + dy),
            sdl2::rect::Point::new(cx + dx, cy + dy),
        )?;
    }

    Ok(())
}
