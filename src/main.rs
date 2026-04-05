//! Entry point for the Road Intersection simulation.
//!
//! Responsibilities:
//!   1. Initialize SDL2 subsystems (video).
//!   2. Create an 800x800 window with a canvas for rendering.
//!   3. Run the game loop: handle input, update simulation, render, cap FPS.
//!   4. Shut down cleanly on `Esc` or window-close.

mod config;
mod hud;
mod input;
mod intersection;
mod renderer;
mod road;
mod simulation;
mod traffic_light;
mod vehicle;

use config::{
    COLOR_GRASS, FRAME_DURATION_MS, SPAWN_COOLDOWN_SECS, WINDOW_HEIGHT, WINDOW_TITLE, WINDOW_WIDTH,
};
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

    // Running total of vehicles that have been despawned after leaving the
    // screen. Available for a future HUD display (Task 13).
    let mut _total_throughput: u64 = 0;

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
        // The simulation module handles traffic light cycling, following-distance
        // checks, per-vehicle state-machine updates, and despawn in one step.
        let despawned = simulation::tick(
            &mut vehicles,
            &mut light_controller,
            &mut traffic_lights,
            delta_time,
        );
        _total_throughput += despawned as u64;

        // Update window title with live throughput counter (only when it changes).
        if despawned > 0 {
            let title = format!("{} | Through: {}", WINDOW_TITLE, _total_throughput);
            canvas.window_mut().set_title(&title).unwrap_or(());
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
