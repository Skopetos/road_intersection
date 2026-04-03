# Contract: Phased Task Breakdown

Every task below builds on previous tasks and produces **compilable, runnable code**.
After each task you can `cargo run` and see visible progress.

---

## Phase 1: Foundation

### Task 1 — Cargo Project + SDL2 Window

**Goal:** Create the Rust project, add SDL2 dependency, open a window.

**What to build:**
- `Cargo.toml` with `sdl2` dependency (features: `["bundled"]` for easy cross-platform build)
- `src/main.rs` — initialize SDL2, create an 800x800 window titled "Road Intersection"
- `src/config.rs` — define `WINDOW_WIDTH`, `WINDOW_HEIGHT`, `WINDOW_TITLE`, `FPS`
- Game loop: clear screen to dark green (grass), present canvas, cap at 60 FPS
- `Esc` key or window close exits cleanly

**What you see when you run it:**
An 800x800 window with a dark green background. It stays open until you press Esc or close it.
No flickering, clean shutdown.

**Files created:** `Cargo.toml`, `src/main.rs`, `src/config.rs`

---

### Task 2 — Draw the Road Layout

**Goal:** Render the two crossing roads with lane markings.

**What to build:**
- `src/road.rs` — road geometry structs and a `draw_roads(canvas, config)` function
- `src/renderer.rs` — begin the renderer module; for now it calls `draw_roads`
- Draw the north-south road as a dark gray rectangle spanning the full window height, 120px wide, centered
- Draw the east-west road as a dark gray rectangle spanning the full window width, 120px tall, centered
- Draw a dashed yellow center line dividing each road into two lanes
- Draw white lane edge markings on the outer edges of each road
- The intersection area (where roads overlap) should be a slightly lighter gray
- Draw stop lines (thick white lines) at each of the 4 intersection entries

**What you see when you run it:**
A green background with two dark gray roads crossing in the center. Yellow dashed center
lines, white edge lines, and white stop lines at each approach. The intersection square
is visible. Looks like a proper intersection from above.

**Files created:** `src/road.rs`, `src/renderer.rs`
**Files modified:** `src/main.rs` (call renderer), `src/config.rs` (add road geometry constants)

---

### Task 3 — Draw Static Traffic Lights

**Goal:** Place traffic lights at the 4 intersection entry points.

**What to build:**
- `src/traffic_light.rs` — `TrafficLight` struct with `direction`, `state` (Red/Green)
- Initialize 4 traffic lights: NS pair starts Green, EW pair starts Red
- `renderer.rs` — add `draw_traffic_lights(canvas, lights)` function
- Each light is drawn as a small rectangle near the stop line on the right side of its lane
- The rectangle contains two circles (top = red, bottom = green); the active one is bright, the other dim
- Position lights so they don't overlap the road or vehicles

**What you see when you run it:**
Same road layout, now with 4 traffic lights. North and South lights show green (bright green
circle, dim red circle). East and West lights show red (bright red circle, dim green circle).
Lights are static — they don't change yet.

**Files created:** `src/traffic_light.rs`
**Files modified:** `src/renderer.rs`, `src/main.rs`, `src/config.rs`

---

## Phase 2: Core Simulation

### Task 4 — Traffic Light State Machine

**Goal:** Traffic lights cycle between red and green on a timer.

**What to build:**
- `traffic_light.rs` — add `timer: f64`, `green_duration: f64`, `update(dt)` method
- Two-phase cycle: NS green + EW red for `green_duration` seconds, then swap
- Add a brief all-red phase (1 second) during transitions for safety
- `main.rs` — compute `dt` (delta time) each frame and pass to `traffic_light::update`

**What you see when you run it:**
Traffic lights now cycle. North/South show green for ~5 seconds while East/West show red.
Then a brief all-red moment. Then East/West go green and North/South go red. The cycle
repeats indefinitely. Transitions are smooth — no flicker.

**Files modified:** `src/traffic_light.rs`, `src/main.rs`, `src/config.rs`

---

### Task 5 — Spawn a Single Vehicle

**Goal:** A colored rectangle appears and moves across the screen.

**What to build:**
- `src/vehicle.rs` — `Vehicle` struct with `pos`, `velocity`, `direction`, `route`, `color`, `state`
- `Route` enum (Straight, Left, Right) with color mapping
- On startup, automatically spawn one test vehicle heading south (from top of screen)
- Vehicle moves at constant speed along its lane (straight route only for now)
- Vehicle passes through the intersection and off the bottom of the screen
- `renderer.rs` — add `draw_vehicles(canvas, vehicles)` — draw each vehicle as a colored rectangle

**What you see when you run it:**
Road layout with cycling traffic lights. A white rectangle (straight route) appears at the
top of the southbound lane and smoothly slides down the screen, through the intersection,
and off the bottom edge. It ignores traffic lights for now.

**Files created:** `src/vehicle.rs`
**Files modified:** `src/renderer.rs`, `src/main.rs`, `src/config.rs`

---

### Task 6 — Vehicle Stops at Red Light

**Goal:** Vehicles obey traffic signals.

**What to build:**
- `vehicle.rs` — add `VehicleState` enum (Approaching, Waiting, InIntersection, Exiting)
- When a vehicle in `Approaching` state reaches the stop line and the light is red: stop (set velocity to 0, transition to `Waiting`)
- When the light turns green: resume (transition to `InIntersection`, restore velocity)
- When past the intersection: transition to `Exiting`
- Spawn a test vehicle on a lane that starts with a red light so you can see it stop

**What you see when you run it:**
A vehicle approaches the intersection. If the light is red, it stops at the stop line and
waits. When the light turns green, it starts moving again and crosses through. If the light
is green on arrival, it drives straight through without stopping.

**Files modified:** `src/vehicle.rs`, `src/main.rs`, `src/traffic_light.rs` (expose state queries)

---

### Task 7 — Keyboard-Controlled Vehicle Spawning

**Goal:** Arrow keys spawn vehicles, `r` spawns from random direction.

**What to build:**
- `src/input.rs` — process SDL2 key events
  - `Up` arrow: spawn vehicle from south (heading north)
  - `Down` arrow: spawn vehicle from north (heading south)
  - `Left` arrow: spawn vehicle from east (heading west)
  - `Right` arrow: spawn vehicle from west (heading east)
  - `R` key: random direction
  - `Esc`: quit
- Each spawned vehicle gets a random route (Straight, Left, Right) and corresponding color
- Enforce a spawn cooldown per lane (~1 second) — holding a key does not spam vehicles
- Also check that the spawn point is clear (no vehicle within safety distance of spawn point)
- Remove the hardcoded test vehicle from previous tasks

**What you see when you run it:**
Press an arrow key — a colored rectangle appears at the corresponding window edge and begins
moving toward the intersection. The color tells you its route (white = straight, blue = left,
yellow = right). Vehicles stop at red lights and proceed on green. Pressing keys rapidly
does not create overlapping vehicles — the cooldown prevents spam. Press `r` for a random
direction. Press `Esc` to quit.

**Files created:** `src/input.rs`
**Files modified:** `src/main.rs`, `src/vehicle.rs`, `src/config.rs`

---

### Task 8 — Multiple Vehicles with Safe Following Distance

**Goal:** Multiple vehicles in the same lane maintain spacing.

**What to build:**
- `vehicle.rs` — following distance logic: each vehicle checks the vehicle ahead in its lane
- If the distance to the vehicle ahead is less than `SAFETY_GAP`, decelerate to 0
- If the distance increases again, resume normal speed
- Vehicles queue up behind a stopped vehicle at a red light
- The queue respects safe gaps — vehicles don't stack on top of each other

**What you see when you run it:**
Spawn several vehicles in the same direction by pressing the arrow key multiple times (with
cooldown gaps). Vehicles form an orderly queue when the light is red. When the light turns
green, the front vehicle moves first, then the next one follows after the gap opens up.
No overlapping, no tailgating. Looks like real traffic.

**Files modified:** `src/vehicle.rs`, `src/simulation.rs` (may introduce this module now),
`src/main.rs`

---

## Phase 3: Intersection Logic

### Task 9 — Vehicles Turning Left and Right

**Goal:** Vehicles follow their assigned route through the intersection.

**What to build:**
- `src/intersection.rs` — path computation for each (direction, route) combination
  - Straight: vehicle continues in a straight line across the intersection
  - Right turn: vehicle follows a quarter-circle arc turning right
  - Left turn: vehicle follows a quarter-circle arc turning left
- `vehicle.rs` — at spawn time, precompute the full `path: Vec<(f64, f64)>` (waypoints)
- Vehicle movement follows the waypoint path instead of a simple straight line
- After exiting the intersection, vehicle continues straight in its new direction

**What you see when you run it:**
Spawn vehicles with different routes. White vehicles go straight. Yellow vehicles smoothly
curve right. Blue vehicles smoothly curve left. The turning arcs look natural — vehicles
stay within the intersection area during turns. After turning, they continue straight off
the screen in their new direction.

**Files created:** `src/intersection.rs`
**Files modified:** `src/vehicle.rs`, `src/renderer.rs` (vehicles may need rotation),
`src/config.rs`

---

### Task 10 — Collision Avoidance in the Intersection

**Goal:** Vehicles do not collide while crossing or turning in the intersection.

**What to build:**
- `intersection.rs` — define conflict zones within the intersection
  - Divide the 120x120 intersection into a grid of zones (e.g., 2x2 or 3x3)
  - Map each (direction, route) to the zones it occupies during traversal
  - Define which zone combinations conflict (e.g., southbound-straight conflicts with eastbound-straight)
- Before a vehicle enters the intersection on green, check if its required zones are clear
- If zones are occupied by another vehicle, wait at the stop line even though the light is green
- Vehicles already in the intersection have priority — they finish before new ones enter conflicting zones

**What you see when you run it:**
Spawn vehicles from multiple directions simultaneously. Even with green lights, vehicles
wait their turn if another vehicle is crossing a conflicting path. A southbound left-turning
vehicle waits for a northbound straight vehicle to clear. No collisions occur inside the
intersection. The simulation handles complex multi-vehicle scenarios safely.

**Files modified:** `src/intersection.rs`, `src/vehicle.rs`, `src/simulation.rs`

---

### Task 11 — Vehicle Despawn and Cleanup

**Goal:** Vehicles are removed from the simulation after leaving the screen.

**What to build:**
- `vehicle.rs` — add `despawn_exited(vehicles, window_bounds)` function
- When a vehicle's position is fully outside the window bounds, mark it `Despawned`
- Remove `Despawned` vehicles from the `Vec<Vehicle>` each frame
- Ensure IDs are not reused (use a monotonic counter)
- Log or count total vehicles that have passed through (for stats later)

**What you see when you run it:**
Vehicles that exit the screen disappear cleanly. Spawning many vehicles over time does not
cause slowdown — the vehicle list stays small. You can run the simulation indefinitely
without memory growth.

**Files modified:** `src/vehicle.rs`, `src/main.rs`, `src/simulation.rs`

---

## Phase 4: Smart Traffic

### Task 12 — Congestion-Aware Traffic Light Algorithm

**Goal:** Traffic lights give longer green to busier lanes.

**What to build:**
- `traffic_light.rs` — smart algorithm:
  - Each phase, count waiting vehicles per lane group (NS vs EW)
  - Compute lane capacity: `floor(lane_length / (vehicle_length + safety_gap))`
  - If one group's queue exceeds 60% of capacity, extend its green phase
  - Minimum green time: 3 seconds. Maximum green time: 10 seconds
  - The algorithm adjusts `green_duration` dynamically each cycle
- Ensure the all-red safety phase is always respected

**What you see when you run it:**
Spam vehicles in one direction (e.g., keep pressing Up). The traffic light for that direction
stays green longer to clear the backlog. The other direction gets shorter green because it
has fewer vehicles. When traffic is balanced, both phases are roughly equal. The algorithm
prevents queues from overflowing the lane.

**Files modified:** `src/traffic_light.rs`, `src/vehicle.rs` (expose queue count helpers),
`src/config.rs`

---

### Task 13 — Statistics Overlay (HUD)

**Goal:** Display live simulation stats on screen.

**What to build:**
- `src/stats.rs` — `Stats` struct tracking:
  - Vehicle count per direction (waiting + in transit)
  - Total vehicles passed through
  - Current green duration for each phase
  - Current lane queue length vs capacity
- `renderer.rs` — add `draw_hud(canvas, stats)` using `sdl2_ttf` for text rendering
- Display stats as a semi-transparent overlay in a corner of the screen
- Show: "N: 3/8 | S: 1/8 | E: 5/8 | W: 2/8" (queue/capacity per lane)
- Show current phase: "NS: GREEN (7.2s)" or "EW: GREEN (3.1s)"
- Show total throughput: "Total: 42 vehicles"

**What you see when you run it:**
A text overlay in the top-left corner shows live statistics. Numbers update in real time as
vehicles spawn, queue, and pass through. You can see the smart algorithm's effect — green
durations change as traffic patterns shift. The overlay is readable but does not obstruct
the simulation.

**Files created:** `src/stats.rs`
**Files modified:** `src/renderer.rs`, `src/main.rs`, `src/simulation.rs`, `Cargo.toml` (add ttf feature if needed)

---

## Phase 5: Polish

### Task 14 — Visual Polish and Final Tuning

**Goal:** Make the simulation look professional and feel smooth.

**What to build:**
- Fine-tune all visual constants: lane widths, vehicle sizes, colors, stop line thickness
- Add directional indicators on vehicles (a small triangle or line showing heading)
- Smooth vehicle deceleration (ease into stops instead of abrupt halt)
- Add a subtle grid or road texture pattern to break up flat colors
- Ensure lane markings are dashed correctly (proper dash/gap ratio)
- Verify all edge cases: vehicles spawning while intersection is full, rapid key switching,
  all-red phase timing, left-turn conflicts
- Performance check: runs at stable 60 FPS with 20+ vehicles on screen

**What you see when you run it:**
The simulation looks polished. Roads have clear markings, vehicles have direction indicators,
stops are smooth rather than jarring. Everything feels intentional and well-tuned. The HUD
is clean and informative. Running stress tests (rapid spawning) shows no jank or crashes.

**Files modified:** potentially all files for tuning, but no structural changes

---

### Task 15 — Bonus: Sprite-Based Vehicles and Animations

**Goal:** Replace colored rectangles with actual vehicle sprites.

**What to build:**
- Download or create vehicle sprite assets (top-down car views)
- Load sprites as SDL2 textures
- Rotate sprites based on vehicle heading (use the waypoint direction vector)
- Add traffic light animations (fade transitions instead of instant switch)
- Optionally: add a start screen or pause functionality
- This task is entirely optional and only attempted after all core features work perfectly

**What you see when you run it:**
Instead of colored rectangles, actual car sprites drive through the intersection. They
rotate smoothly through turns. Traffic lights have subtle animations. The simulation
looks like a real traffic simulation tool.

**Files modified:** `src/renderer.rs`, `src/config.rs`, asset files in an `assets/` directory

---

## Task Dependency Graph

```
Task 1  (window)
  |
Task 2  (roads)
  |
Task 3  (static lights)
  |
Task 4  (light cycling)
  |
Task 5  (single vehicle)
  |
Task 6  (stop at red)
  |
Task 7  (keyboard spawn)
  |
Task 8  (following distance)
  |
  +-------+--------+
  |                 |
Task 9 (turning)  Task 11 (despawn)*
  |
Task 10 (intersection collision)
  |
Task 11 (despawn)
  |
Task 12 (smart lights)
  |
Task 13 (HUD/stats)
  |
Task 14 (polish)
  |
Task 15 (bonus sprites)
```

*Task 11 can be started as early as after Task 8 but is sequenced here for clarity.
All tasks are strictly sequential for simplicity — each builds on the last.

## Constraints

- All positions are in pixel coordinates (f64 for smooth sub-pixel movement).
- All time values are in seconds (f64).
- The game loop must never block — all logic runs within the frame budget (16.6ms at 60 FPS).
- No `unsafe` code unless absolutely required for SDL2 interop (and it should not be).
- Every `unwrap()` must be justified or replaced with proper error handling.
- Constants belong in `config.rs` — no magic numbers in logic code.
