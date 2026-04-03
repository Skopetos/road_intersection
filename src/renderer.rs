//! Top-level rendering module.
//!
//! Orchestrates all draw calls for each frame. Currently draws the road
//! layout only; future tasks will add vehicles, traffic lights, and the HUD.
//!
//! Drawing is performed in strict back-to-front layer order:
//! 1. Grass background (cleared in the game loop before calling this module)
//! 2. Road surfaces, intersection, lane markings, stop lines
//! 3. (Future) Traffic lights
//! 4. (Future) Vehicles
//! 5. (Future) HUD overlay

use sdl2::render::Canvas;
use sdl2::video::Window;

use crate::road;

/// Render the entire scene onto the canvas.
///
/// The canvas is expected to have already been cleared to the grass
/// background color before this function is called.
pub fn draw(canvas: &mut Canvas<Window>) -> Result<(), String> {
    road::draw_roads(canvas)?;
    Ok(())
}
