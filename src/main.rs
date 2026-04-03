//! Entry point for the Road Intersection simulation.
//!
//! Responsibilities:
//!   1. Initialize SDL2 subsystems (video).
//!   2. Create an 800x800 window with a canvas for rendering.
//!   3. Run the game loop: handle input, update simulation, render, cap FPS.
//!   4. Shut down cleanly on `Esc` or window-close.

mod config;
mod input;
mod renderer;
mod road;
mod traffic_light;
mod vehicle;

use config::{COLOR_GRASS, FRAME_DURATION_MS, SPAWN_COOLDOWN_SECS, WINDOW_HEIGHT, WINDOW_TITLE, WINDOW_WIDTH};
use rand::seq::SliceRandom;
use sdl2::pixels::Color;
use std::collections::HashMap;
use std::time::Instant;
use traffic_light::Direction;
use vehicle::{Route, Vehicle};

/// All routes a vehicle can take, used for random selection at spawn time.
const ALL_ROUTES: [Route; 3] = [Route::Straight, Route::Left, Route::Right];

fn main() -> Result<(), String> {
    // -----------------------------------------------------------------------
    // 1. SDL2 initialization
    // -----------------------------------------------------------------------
    let sdl_context = sdl2::init()?;
    let video_subsystem = sdl_context.video()?;

    let window = video_subsystem
        .window(WINDOW_TITLE, WINDOW_WIDTH, WINDOW_HEIGHT)
        .position_centered()
        .build()
        .map_err(|e| e.to_string())?;

    let mut canvas = window
        .into_canvas()
        .present_vsync() // hardware vsync when available
        .build()
        .map_err(|e| e.to_string())?;

    let mut event_pump = sdl_context.event_pump()?;

    // -----------------------------------------------------------------------
    // 2. Initialize simulation state
    // -----------------------------------------------------------------------
    let grass_color = Color::RGB(COLOR_GRASS.0, COLOR_GRASS.1, COLOR_GRASS.2);

    // Create the four traffic lights (NS green, EW red) and their controller.
    let mut traffic_lights = traffic_light::create_initial_lights();
    let mut light_controller = traffic_light::TrafficController::new();

    // Vehicle list grows dynamically as the player spawns vehicles via keyboard.
    let mut vehicles: Vec<Vehicle> = Vec::new();

    // Monotonically increasing ID counter for unique vehicle identification.
    let mut next_vehicle_id: u64 = 1;

    // Per-direction spawn cooldown timers. Each entry tracks the remaining
    // cooldown in seconds before another vehicle can be spawned in that lane.
    let mut spawn_cooldowns: HashMap<Direction, f64> = HashMap::new();

    // -----------------------------------------------------------------------
    // 3. Game loop
    // -----------------------------------------------------------------------
    let mut running = true;

    // Track the previous frame's timestamp so we can compute delta time.
    let mut last_frame_time = Instant::now();

    while running {
        // --- Delta time ----------------------------------------------------
        let now = Instant::now();
        let delta_time = now.duration_since(last_frame_time).as_secs_f64();
        last_frame_time = now;

        // --- Event handling ------------------------------------------------
        let input_result = input::process_events(&mut event_pump);

        if input_result.quit {
            running = false;
        }

        // --- Spawn logic ---------------------------------------------------
        // Tick down all active cooldowns.
        for cooldown in spawn_cooldowns.values_mut() {
            *cooldown -= delta_time;
        }

        // Attempt to spawn a vehicle if a spawn key was pressed.
        if let Some(direction) = input_result.spawn_direction {
            let cooldown = spawn_cooldowns.get(&direction).copied().unwrap_or(0.0);

            if cooldown <= 0.0 && input::is_spawn_clear(direction, &vehicles) {
                // Pick a random route for this vehicle.
                let mut rng = rand::thread_rng();
                let route = ALL_ROUTES
                    .choose(&mut rng)
                    .copied()
                    .unwrap_or(Route::Straight);

                let spawn_pos = input::spawn_position_for(direction);
                let vehicle = Vehicle::new(next_vehicle_id, spawn_pos, direction, route);
                vehicles.push(vehicle);

                next_vehicle_id += 1;
                spawn_cooldowns.insert(direction, SPAWN_COOLDOWN_SECS);
            }
        }

        // --- Update simulation state ---------------------------------------
        light_controller.update(delta_time);
        light_controller.apply(&mut traffic_lights);

        // Update all vehicle positions, passing the relevant traffic light state.
        for vehicle in &mut vehicles {
            let light = light_controller.light_state_for_direction(vehicle.direction);
            vehicle.update(delta_time, light);
        }

        // --- Render --------------------------------------------------------
        // Clear the entire canvas to dark green (grass).
        canvas.set_draw_color(grass_color);
        canvas.clear();

        // Draw the road layout, traffic lights, and vehicles.
        renderer::draw(&mut canvas, &traffic_lights, &vehicles)?;

        // Present the back-buffer to the screen.
        canvas.present();

        // --- Frame cap -----------------------------------------------------
        // If the frame finished faster than the target duration, sleep the
        // remainder to avoid wasting CPU cycles.
        let frame_elapsed_ms = now.elapsed().as_millis() as u32;
        if frame_elapsed_ms < FRAME_DURATION_MS {
            std::thread::sleep(std::time::Duration::from_millis(
                (FRAME_DURATION_MS - frame_elapsed_ms) as u64,
            ));
        }
    }

    // SDL2 resources are dropped automatically here - clean shutdown.
    Ok(())
}
