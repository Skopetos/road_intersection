//! On-screen HUD overlay: controls list and route colour legend.
//!
//! Uses a hand-coded 5×7 bitmap font rendered with SDL2 `fill_rect` calls —
//! no extra dependencies required.

use sdl2::pixels::Color;
use sdl2::rect::Rect;
use sdl2::render::{BlendMode, Canvas};
use sdl2::video::Window;

use crate::config::{COLOR_ROUTE_LEFT, COLOR_ROUTE_RIGHT, COLOR_ROUTE_STRAIGHT};

/// Pixel scale factor: each font pixel is rendered as a SCALE×SCALE square.
const SCALE: i32 = 2;
const CHAR_W: i32 = 5 * SCALE;
const CHAR_H: i32 = 7 * SCALE;
const CHAR_SPACING: i32 = CHAR_W + SCALE;
const LINE_SPACING: i32 = CHAR_H + SCALE * 3;

// ---------------------------------------------------------------------------
// 5×7 bitmap glyph table
// ---------------------------------------------------------------------------

/// Returns the 7-row bitmap for a character.
/// Each row is a `u8` where bit 4 = leftmost pixel, bit 0 = rightmost pixel.
fn glyph(c: char) -> [u8; 7] {
    match c.to_ascii_uppercase() {
        ' ' => [0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00],
        'A' => [0x04, 0x0A, 0x11, 0x1F, 0x11, 0x11, 0x11],
        'B' => [0x1E, 0x11, 0x11, 0x1E, 0x11, 0x11, 0x1E],
        'C' => [0x0E, 0x11, 0x10, 0x10, 0x10, 0x11, 0x0E],
        'D' => [0x1E, 0x11, 0x11, 0x11, 0x11, 0x11, 0x1E],
        'E' => [0x1F, 0x10, 0x10, 0x1E, 0x10, 0x10, 0x1F],
        'F' => [0x1F, 0x10, 0x10, 0x1E, 0x10, 0x10, 0x10],
        'G' => [0x0E, 0x11, 0x10, 0x17, 0x11, 0x11, 0x0E],
        'H' => [0x11, 0x11, 0x11, 0x1F, 0x11, 0x11, 0x11],
        'I' => [0x0E, 0x04, 0x04, 0x04, 0x04, 0x04, 0x0E],
        'J' => [0x07, 0x02, 0x02, 0x02, 0x02, 0x12, 0x0C],
        'K' => [0x11, 0x12, 0x14, 0x18, 0x14, 0x12, 0x11],
        'L' => [0x10, 0x10, 0x10, 0x10, 0x10, 0x10, 0x1F],
        'M' => [0x11, 0x1B, 0x15, 0x11, 0x11, 0x11, 0x11],
        'N' => [0x11, 0x19, 0x15, 0x13, 0x11, 0x11, 0x11],
        'O' => [0x0E, 0x11, 0x11, 0x11, 0x11, 0x11, 0x0E],
        'P' => [0x1E, 0x11, 0x11, 0x1E, 0x10, 0x10, 0x10],
        'Q' => [0x0E, 0x11, 0x11, 0x11, 0x15, 0x12, 0x0D],
        'R' => [0x1E, 0x11, 0x11, 0x1E, 0x14, 0x12, 0x11],
        'S' => [0x0E, 0x11, 0x10, 0x0E, 0x01, 0x11, 0x0E],
        'T' => [0x1F, 0x04, 0x04, 0x04, 0x04, 0x04, 0x04],
        'U' => [0x11, 0x11, 0x11, 0x11, 0x11, 0x11, 0x0E],
        'V' => [0x11, 0x11, 0x11, 0x11, 0x0A, 0x0A, 0x04],
        'W' => [0x11, 0x11, 0x11, 0x15, 0x15, 0x1B, 0x11],
        'X' => [0x11, 0x0A, 0x04, 0x04, 0x0A, 0x11, 0x00],
        'Y' => [0x11, 0x0A, 0x04, 0x04, 0x04, 0x04, 0x04],
        'Z' => [0x1F, 0x01, 0x02, 0x04, 0x08, 0x10, 0x1F],
        '-' => [0x00, 0x00, 0x00, 0x1F, 0x00, 0x00, 0x00],
        '/' => [0x01, 0x02, 0x04, 0x04, 0x08, 0x10, 0x00],
        _ => [0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00],
    }
}

// ---------------------------------------------------------------------------
// Low-level draw helpers
// ---------------------------------------------------------------------------

fn draw_char(
    canvas: &mut Canvas<Window>,
    c: char,
    x: i32,
    y: i32,
    color: Color,
) -> Result<(), String> {
    let rows = glyph(c);
    canvas.set_draw_color(color);
    for (row_idx, &row_bits) in rows.iter().enumerate() {
        for col in 0u8..5 {
            if row_bits & (0x10u8 >> col) != 0 {
                let px = x + col as i32 * SCALE;
                let py = y + row_idx as i32 * SCALE;
                canvas.fill_rect(Rect::new(px, py, SCALE as u32, SCALE as u32))?;
            }
        }
    }
    Ok(())
}

fn draw_string(
    canvas: &mut Canvas<Window>,
    text: &str,
    x: i32,
    y: i32,
    color: Color,
) -> Result<(), String> {
    let mut cx = x;
    for c in text.chars() {
        draw_char(canvas, c, cx, y, color)?;
        cx += CHAR_SPACING;
    }
    Ok(())
}

// ---------------------------------------------------------------------------
// Public HUD entry point
// ---------------------------------------------------------------------------

/// Draw the on-screen HUD panel in the top-left corner of the window.
///
/// Shows the key-binding controls and a route colour legend.
/// Uses only SDL2 primitives — no extra crates required.
pub fn draw_hud(canvas: &mut Canvas<Window>) -> Result<(), String> {
    let pad: i32 = 8;
    let panel_x: i32 = 10;
    let panel_y: i32 = 10;
    let panel_w: u32 = 200;
    let panel_h: u32 = 248;
    let text_x = panel_x + pad;

    let white = Color::RGB(255, 255, 255);
    let header = Color::RGB(160, 160, 160);

    // --- Semi-transparent background panel ---------------------------------
    canvas.set_blend_mode(BlendMode::Blend);
    canvas.set_draw_color(Color::RGBA(0, 0, 0, 175));
    canvas.fill_rect(Rect::new(panel_x, panel_y, panel_w, panel_h))?;
    canvas.set_blend_mode(BlendMode::None);

    let mut y = panel_y + pad;

    // --- Controls section --------------------------------------------------
    draw_string(canvas, "CONTROLS", text_x, y, header)?;
    y += LINE_SPACING + 3;

    draw_string(canvas, "UP    SOUTH", text_x, y, white)?;
    y += LINE_SPACING;
    draw_string(canvas, "DOWN  NORTH", text_x, y, white)?;
    y += LINE_SPACING;
    draw_string(canvas, "LEFT  EAST", text_x, y, white)?;
    y += LINE_SPACING;
    draw_string(canvas, "RIGHT WEST", text_x, y, white)?;
    y += LINE_SPACING;
    draw_string(canvas, "R     RANDOM", text_x, y, white)?;
    y += LINE_SPACING;
    draw_string(canvas, "ESC   QUIT", text_x, y, white)?;
    y += LINE_SPACING + 8;

    // --- Route legend section ----------------------------------------------
    draw_string(canvas, "ROUTES", text_x, y, header)?;
    y += LINE_SPACING + 3;

    let box_size = CHAR_H as u32;
    let label_x = text_x + box_size as i32 + pad;

    let c_straight = Color::RGB(
        COLOR_ROUTE_STRAIGHT.0,
        COLOR_ROUTE_STRAIGHT.1,
        COLOR_ROUTE_STRAIGHT.2,
    );
    let c_left = Color::RGB(COLOR_ROUTE_LEFT.0, COLOR_ROUTE_LEFT.1, COLOR_ROUTE_LEFT.2);
    let c_right = Color::RGB(
        COLOR_ROUTE_RIGHT.0,
        COLOR_ROUTE_RIGHT.1,
        COLOR_ROUTE_RIGHT.2,
    );

    canvas.set_draw_color(c_straight);
    canvas.fill_rect(Rect::new(text_x, y, box_size, box_size))?;
    draw_string(canvas, "STRAIGHT", label_x, y, c_straight)?;
    y += LINE_SPACING;

    canvas.set_draw_color(c_left);
    canvas.fill_rect(Rect::new(text_x, y, box_size, box_size))?;
    draw_string(canvas, "LEFT", label_x, y, c_left)?;
    y += LINE_SPACING;

    canvas.set_draw_color(c_right);
    canvas.fill_rect(Rect::new(text_x, y, box_size, box_size))?;
    draw_string(canvas, "RIGHT", label_x, y, c_right)?;

    Ok(())
}
