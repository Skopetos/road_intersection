# Project: Road Intersection Simulation

## Goal

Build a real-time traffic intersection simulation in Rust using SDL2. Two roads cross to form
a four-way intersection. Vehicles spawn via keyboard input, obey traffic lights, maintain safe
distances, and choose random routes (straight, left turn, right turn). A smart traffic-light
algorithm adapts green-phase duration to measured congestion. The simulation must be visually
clear, smooth, and free of collisions.

## Stack

- Language: Rust (edition 2021)
- Graphics: SDL2 via the `sdl2` crate (v0.36+)
- Text rendering: `sdl2` TTF feature for HUD overlays
- Build: Cargo
- No external game engine — we own the game loop

## Architecture Overview

The codebase follows a **module-based architecture** with clear separation of concerns.
There is no full ECS framework; instead, each domain concept lives in its own module and
communicates through well-defined data structures passed through the central game loop.

```
src/
  main.rs              -- entry point, SDL2 init, owns the game loop
  config.rs            -- all constants (window size, lane widths, speeds, colors, timings)
  road.rs              -- road geometry, lane definitions, intersection boundaries
  traffic_light.rs     -- traffic light state machine, timer logic, smart algorithm
  vehicle.rs           -- vehicle struct, movement, route types, spawning logic
  intersection.rs      -- turn path computation, collision zones, right-of-way
  input.rs             -- SDL2 event handling, spawn commands, cooldown enforcement
  renderer.rs          -- all SDL2 draw calls (roads, vehicles, lights, HUD)
  simulation.rs        -- tick function that ties everything together each frame
  stats.rs             -- live counters (vehicles per lane, throughput, queue lengths)
```

### Module Responsibilities

**`config.rs`** — Single source of truth for every magic number. Window dimensions, lane
widths, vehicle dimensions, speeds, colors, timing constants. Every other module imports
from here. Nothing is hardcoded elsewhere.

**`road.rs`** — Defines the geometry of the two roads, the four lanes, the intersection
rectangle, lane markings, and stop-line positions. Provides helper functions like
`is_in_intersection(pos)` and `get_lane(direction)`.

**`traffic_light.rs`** — Owns the `TrafficLight` struct and the state machine. Exposes
`update(dt, lane_queues)` which handles phase cycling and the smart congestion algorithm.
The two-phase cycle (NS green / EW red, then swap) is the invariant; only durations change.

**`vehicle.rs`** — Owns the `Vehicle` struct, the `Route` and `VehicleState` enums, path
generation, and spawn logic. Spawning checks the cooldown timer and whether the spawn point
is clear before placing a new vehicle.

**`intersection.rs`** — Computes waypoint paths for turns (left, right, straight through).
Defines conflict zones within the intersection and provides `can_enter(vehicle, occupied_zones)`
to prevent collisions between crossing/turning vehicles.

**`input.rs`** — Translates SDL2 keyboard events into spawn commands. Enforces a per-lane
cooldown so holding a key does not spam vehicles. Maps arrow keys to directions, `r` to a
random direction, `Esc` to quit.

**`renderer.rs`** — Pure drawing module. Receives immutable references to all game state and
draws everything to the SDL2 canvas. Draws in layers: road background, lane markings,
intersection, stop lines, traffic lights, vehicles, HUD overlay.

**`simulation.rs`** — The orchestrator called once per frame. Calls into traffic_light,
vehicle, and intersection modules in the correct order. Handles the update sequence:
lights tick, vehicles decide (stop/go/turn), vehicles move, exited vehicles despawn.

**`stats.rs`** — Counts vehicles per lane, tracks throughput (vehicles that completed
traversal), records current light phase timings. Provides data for the HUD overlay.

## Key Data Structures

### `Direction` enum
```rust
enum Direction {
    North, // entering from north, traveling south (top to bottom)
    South, // entering from south, traveling north (bottom to top)
    East,  // entering from east, traveling west (right to left)
    West,  // entering from west, traveling east (left to right)
}
```

### `Route` enum
```rust
enum Route {
    Straight, // continue across the intersection
    Left,     // turn left
    Right,    // turn right
}
```
Color mapping:
- Straight: **White** (#FFFFFF)
- Left: **Cornflower Blue** (#6495ED)
- Right: **Yellow** (#FFD700)

### `VehicleState` enum
```rust
enum VehicleState {
    Approaching,    // moving toward the intersection
    Waiting,        // stopped at a red light
    InIntersection, // currently traversing the intersection
    Exiting,        // past the intersection, heading off-screen
    Despawned,      // marked for removal
}
```

### `Vehicle`
```rust
struct Vehicle {
    id: u64,
    pos: (f64, f64),             // center position in pixels
    velocity: f64,               // pixels per second (fixed at spawn)
    direction: Direction,        // approach direction
    route: Route,                // straight, left, or right
    color: (u8, u8, u8),        // RGB derived from route
    state: VehicleState,
    path: Vec<(f64, f64)>,       // precomputed waypoints
    path_index: usize,           // index of current target waypoint
}
```

### `TrafficLight`
```rust
struct TrafficLight {
    direction: Direction,        // which approach lane it controls
    state: LightState,           // Red or Green
    timer: f64,                  // seconds remaining in current phase
    green_duration: f64,         // adjustable by smart algorithm
    red_duration: f64,           // derived from the other pair's green
}
```

### `Lane`
```rust
struct Lane {
    direction: Direction,
    spawn_point: (f64, f64),     // where new vehicles appear
    stop_line: f64,              // x or y coordinate of the stop line
    capacity: usize,             // floor(lane_length / (vehicle_length + safety_gap))
}
```

## Game Loop

```
loop {
    dt = calculate_delta_time()

    // 1. Input — poll SDL2 events, queue spawn commands
    input::process_events(&mut event_pump, &mut spawn_queue, &mut running)

    // 2. Spawn — create vehicles from queued commands (respecting cooldown + space)
    vehicle::try_spawn(&mut vehicles, &spawn_queue, &lanes, dt)

    // 3. Traffic lights — tick timers, run smart algorithm
    traffic_light::update(&mut lights, &lanes, &vehicles, dt)

    // 4. Simulation tick — vehicle decisions + movement + intersection logic
    simulation::tick(&mut vehicles, &lights, &lanes, dt)
    //   a. For each vehicle in Approaching state: check light, stop or proceed
    //   b. Maintain safe following distance (decelerate if too close)
    //   c. For vehicles reaching the intersection: check conflict zones
    //   d. Move all vehicles along their waypoint paths by velocity * dt
    //   e. Transition states as appropriate

    // 5. Cleanup — mark exited vehicles as Despawned, remove from Vec
    vehicle::despawn_exited(&mut vehicles, window_bounds)

    // 6. Stats — update counters
    stats::update(&vehicles, &lights)

    // 7. Render — clear canvas, draw everything in layer order
    renderer::draw(&canvas, &roads, &vehicles, &lights, &stats)

    // 8. Frame cap — sleep to maintain 60 FPS target
    sleep_to_target_fps(60)
}
```

Target: 60 FPS. Delta-time (`dt`) drives all movement so the simulation is frame-rate
independent.

## SDL2 Integration Approach

- **Window**: 1200 x 1200 pixels (configurable in `config.rs`)
- **Rendering**: `sdl2::render::Canvas<Window>` with software rendering (no OpenGL requirement)
- **Input**: `sdl2::event::EventPump` polled each frame
- **Text** (for HUD/stats): `sdl2_ttf` crate for rendering text overlays
- **No textures initially**: vehicles are colored rectangles, roads are filled rects and lines.
  Sprite-based rendering is a bonus-phase item.

## Road Geometry

The window is 1200x1200. Roads are centered.

```
    Lane width:    60 px each (120 px total road width)
    Road center:   600 px (both axes)
    NS road:       x = 540..660, full window height
    EW road:       y = 540..660, full window width
    Intersection:  (540, 540) to (660, 660) — 120x120 px

    Lane breakdown:
      NS road left lane  (southbound, x=540..600): vehicles move top-to-bottom
      NS road right lane (northbound, x=600..660): vehicles move bottom-to-top
      EW road top lane   (westbound,  y=540..600): vehicles move right-to-left
      EW road bottom lane(eastbound,  y=600..660): vehicles move left-to-right
```

Stop lines sit at the intersection boundary:
- Southbound: y = 540
- Northbound: y = 660
- Westbound:  x = 660
- Eastbound:  x = 540

Vehicle spawn points are at the window edges along the appropriate lane.

## Scope

### In scope (core requirements)
- Two crossing roads with one lane per direction (4 lanes total)
- Traffic lights with red/green only at each intersection entry
- Vehicles spawn on keyboard input (arrow keys + `r` + `Esc`)
- Spawn cooldown to prevent spamming
- Three route types: straight, left turn, right turn
- Route indicated by vehicle color
- Fixed velocity per vehicle
- Safe following distance between vehicles
- Vehicles stop at red light, proceed at green
- Collision avoidance in intersection
- Smart traffic light algorithm reacting to congestion
- Vehicles despawn after exiting the window
- Dynamic lane capacity: `floor(lane_length / (vehicle_length + safety_gap))`

### In scope (polish)
- Statistics overlay (queue lengths, light timings, vehicle counts)
- Smooth rendering at 60 FPS
- Proper lane markings and visual clarity

### Out of scope (bonus, later)
- Sprite-based vehicles and animations
- Emergency vehicles
- More than 4 lanes
- Roundabouts or multi-intersection networks
- Sound

## Decisions

1. **No ECS crate** — the entity count is small (dozens of vehicles). A simple `Vec<Vehicle>`
   with ID-based references is sufficient and keeps the dependency tree minimal.

2. **Precomputed waypoint paths** — when a vehicle spawns, its full path (straight line or
   curved arc through the intersection) is computed upfront as a series of waypoints. This
   makes movement logic trivial: just advance toward the next waypoint.

3. **Two-phase traffic lights** — North/South get green simultaneously while East/West get red,
   then they swap. The smart algorithm adjusts the duration of each phase but does not change
   the fundamental two-phase cycle.

4. **Collision zones** — the intersection is divided into conflict zones. A vehicle entering a
   zone checks whether any other vehicle is currently occupying a conflicting zone. This avoids
   the complexity of continuous collision detection while remaining safe.

5. **Delta-time movement** — all positions update by `velocity * dt` to decouple simulation
   speed from frame rate.

6. **Spawn cooldown** — a minimum time interval (configurable) between spawns on the same lane
   prevents vehicle overlap at the entry point. Additionally, no spawn occurs if a vehicle is
   still too close to the spawn point.

7. **Layer-ordered rendering** — draw order is: grass background, road surfaces, lane markings,
   stop lines, intersection area, traffic lights, vehicles, HUD. This ensures correct visual
   layering without Z-buffer complexity.

8. **Incremental build strategy** — every task produces compilable, runnable code. The project
   grows from "a window opens" to "full simulation" in small, verifiable steps.
