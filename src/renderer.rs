//! Top-level rendering module.
//!
//! Orchestrates all draw calls for each frame. Draws every visual layer in
//! strict back-to-front order so that later layers paint on top of earlier ones.
//!
//! Layer order:
//! 1. Grass background (cleared in the game loop before calling this module)
//! 2. Road surfaces, intersection, lane markings, stop lines
//! 3. Traffic lights
//! 4. Vehicles (rendered as heading-rotated rectangles)

use sdl2::pixels::Color;
use sdl2::rect::Rect;
use sdl2::render::Canvas;
use sdl2::video::Window;

use crate::config::{
    COLOR_GREEN_BRIGHT, COLOR_GREEN_DIM, COLOR_LIGHT_HOUSING, COLOR_RED_BRIGHT,
    COLOR_RED_DIM, LIGHT_CIRCLE_OFFSET_1, LIGHT_CIRCLE_OFFSET_2, LIGHT_CIRCLE_RADIUS,
    LIGHT_LONG, LIGHT_MARGIN, LIGHT_SHORT, ROAD_EDGE_END, ROAD_EDGE_START,
    VEHICLE_LENGTH, VEHICLE_WIDTH,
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
    crate::hud::draw_hud(canvas)?;
    Ok(())
}

// ---------------------------------------------------------------------------
// Traffic lights
// ---------------------------------------------------------------------------

/// Draw all traffic lights onto the canvas.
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
    let (housing_rect, red_center, green_center) = match light.direction {
        Direction::North => {
            let x = ROAD_EDGE_START - LIGHT_MARGIN - LIGHT_SHORT as i32;
            let y = ROAD_EDGE_START - LIGHT_MARGIN - LIGHT_LONG as i32;
            let rect = Rect::new(x, y, LIGHT_SHORT, LIGHT_LONG);
            let cx = x + LIGHT_SHORT as i32 / 2;
            let red = (cx, y + LIGHT_CIRCLE_OFFSET_1);
            let green = (cx, y + LIGHT_CIRCLE_OFFSET_2);
            (rect, red, green)
        }
        Direction::South => {
            let x = ROAD_EDGE_END + LIGHT_MARGIN;
            let y = ROAD_EDGE_END + LIGHT_MARGIN;
            let rect = Rect::new(x, y, LIGHT_SHORT, LIGHT_LONG);
            let cx = x + LIGHT_SHORT as i32 / 2;
            let red = (cx, y + LIGHT_CIRCLE_OFFSET_2);
            let green = (cx, y + LIGHT_CIRCLE_OFFSET_1);
            (rect, red, green)
        }
        Direction::East => {
            let x = ROAD_EDGE_END + LIGHT_MARGIN;
            let y = ROAD_EDGE_START - LIGHT_MARGIN - LIGHT_SHORT as i32;
            let rect = Rect::new(x, y, LIGHT_LONG, LIGHT_SHORT);
            let cy = y + LIGHT_SHORT as i32 / 2;
            let red = (x + LIGHT_CIRCLE_OFFSET_2, cy);
            let green = (x + LIGHT_CIRCLE_OFFSET_1, cy);
            (rect, red, green)
        }
        Direction::West => {
            let x = ROAD_EDGE_START - LIGHT_MARGIN - LIGHT_LONG as i32;
            let y = ROAD_EDGE_END + LIGHT_MARGIN;
            let rect = Rect::new(x, y, LIGHT_LONG, LIGHT_SHORT);
            let cy = y + LIGHT_SHORT as i32 / 2;
            let red = (x + LIGHT_CIRCLE_OFFSET_1, cy);
            let green = (x + LIGHT_CIRCLE_OFFSET_2, cy);
            (rect, red, green)
        }
    };

    let housing_color = Color::RGB(
        COLOR_LIGHT_HOUSING.0,
        COLOR_LIGHT_HOUSING.1,
        COLOR_LIGHT_HOUSING.2,
    );
    canvas.set_draw_color(housing_color);
    canvas.fill_rect(housing_rect)?;

    let red_color = match light.state {
        LightState::Red => Color::RGB(COLOR_RED_BRIGHT.0, COLOR_RED_BRIGHT.1, COLOR_RED_BRIGHT.2),
        LightState::Green => Color::RGB(COLOR_RED_DIM.0, COLOR_RED_DIM.1, COLOR_RED_DIM.2),
    };
    draw_filled_circle(canvas, red_center.0, red_center.1, LIGHT_CIRCLE_RADIUS, red_color)?;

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
fn draw_vehicles(canvas: &mut Canvas<Window>, vehicles: &[Vehicle]) -> Result<(), String> {
    for vehicle in vehicles {
        draw_single_vehicle(canvas, vehicle)?;
    }
    Ok(())
}

/// Draw a single vehicle as a filled rotated rectangle.
///
/// The rectangle is `VEHICLE_LENGTH` x `VEHICLE_WIDTH`, centered on the
/// vehicle's position and rotated by its `heading` angle.
fn draw_single_vehicle(canvas: &mut Canvas<Window>, vehicle: &Vehicle) -> Result<(), String> {
    let color = Color::RGB(vehicle.color.0, vehicle.color.1, vehicle.color.2);
    canvas.set_draw_color(color);

    let half_len = VEHICLE_LENGTH / 2.0;
    let half_wid = VEHICLE_WIDTH / 2.0;
    let cx = vehicle.pos.0;
    let cy = vehicle.pos.1;
    let cos_h = vehicle.heading.cos();
    let sin_h = vehicle.heading.sin();

    // Compute the four corners of the rotated rectangle.
    // Local coordinates (before rotation): length along x, width along y.
    // Corners in local space: (+half_len, +half_wid), (+half_len, -half_wid),
    //                         (-half_len, -half_wid), (-half_len, +half_wid)
    let corners: [(f64, f64); 4] = [
        (
            cx + half_len * cos_h - half_wid * sin_h,
            cy + half_len * sin_h + half_wid * cos_h,
        ),
        (
            cx + half_len * cos_h + half_wid * sin_h,
            cy + half_len * sin_h - half_wid * cos_h,
        ),
        (
            cx - half_len * cos_h + half_wid * sin_h,
            cy - half_len * sin_h - half_wid * cos_h,
        ),
        (
            cx - half_len * cos_h - half_wid * sin_h,
            cy - half_len * sin_h + half_wid * cos_h,
        ),
    ];

    draw_filled_convex_polygon(canvas, &corners)?;

    Ok(())
}

/// Fill a convex polygon using horizontal scan-line rasterization.
///
/// The polygon is defined by its vertices in order. For each scan line (row
/// of pixels) that intersects the polygon, we compute the leftmost and
/// rightmost x-intercepts and draw a horizontal line between them.
fn draw_filled_convex_polygon(
    canvas: &mut Canvas<Window>,
    vertices: &[(f64, f64)],
) -> Result<(), String> {
    if vertices.is_empty() {
        return Ok(());
    }

    // Find the bounding y-range.
    let mut y_min = f64::MAX;
    let mut y_max = f64::MIN;
    for &(_, y) in vertices {
        if y < y_min {
            y_min = y;
        }
        if y > y_max {
            y_max = y;
        }
    }

    let y_start = y_min.floor() as i32;
    let y_end = y_max.ceil() as i32;
    let n = vertices.len();

    for y in y_start..=y_end {
        let yf = y as f64 + 0.5; // scan at the center of the pixel row
        let mut x_min = f64::MAX;
        let mut x_max = f64::MIN;

        for i in 0..n {
            let j = (i + 1) % n;
            let (x0, y0) = vertices[i];
            let (x1, y1) = vertices[j];

            // Check if this edge spans the current scan line.
            if (y0 <= yf && y1 > yf) || (y1 <= yf && y0 > yf) {
                // Compute x-intercept.
                let t = (yf - y0) / (y1 - y0);
                let x = x0 + t * (x1 - x0);
                if x < x_min {
                    x_min = x;
                }
                if x > x_max {
                    x_max = x;
                }
            }
        }

        if x_min <= x_max {
            canvas.draw_line(
                sdl2::rect::Point::new(x_min.round() as i32, y),
                sdl2::rect::Point::new(x_max.round() as i32, y),
            )?;
        }
    }

    Ok(())
}

// ---------------------------------------------------------------------------
// Circle helper
// ---------------------------------------------------------------------------

/// Draw a filled circle using the midpoint circle scan-line approach.
fn draw_filled_circle(
    canvas: &mut Canvas<Window>,
    cx: i32,
    cy: i32,
    radius: i32,
    color: Color,
) -> Result<(), String> {
    canvas.set_draw_color(color);

    for dy in -radius..=radius {
        let dx = ((radius * radius - dy * dy) as f64).sqrt() as i32;
        canvas.draw_line(
            sdl2::rect::Point::new(cx - dx, cy + dy),
            sdl2::rect::Point::new(cx + dx, cy + dy),
        )?;
    }

    Ok(())
}
