# Road Intersection Simulation

A real-time traffic intersection simulation built in Rust using SDL2. Two roads cross to form a four-way intersection where vehicles spawn via keyboard input, obey traffic lights, maintain safe distances, and follow assigned routes (straight, left turn, or right turn) through the intersection.

## Features

- **Four-way intersection** with two crossing roads, one lane per direction
- **Traffic lights** at each intersection entry with red/green signals
- **One-at-a-time green cycle** — only one direction gets green at a time, eliminating turning conflicts
- **Congestion-aware LQF algorithm** — after each all-red window the direction with the most waiting vehicles gets green; ties broken by round-robin (N → E → S → W)
- **Hold-green when idle** — when no vehicles are present the active green phase is held indefinitely; the cycle resumes as soon as vehicles appear
- **Dynamic green duration** — green duration scales with queue length (1s base + 0.5s per waiting vehicle, capped at 8s)
- **Keyboard-controlled spawning** — arrow keys spawn vehicles from corresponding directions, with random route assignment
- **Three route types** with color coding:
  - White — straight through
  - Cornflower Blue — left turn
  - Yellow/Gold — right turn
- **Cubic Bezier curve turning paths** for smooth, natural-looking vehicle trajectories
- **Smooth heading rotation** derived from Bezier tangent vectors during turns
- **Safe following distance** — vehicles queue orderly behind stopped vehicles with proper edge-to-edge gaps
- **Smooth deceleration and acceleration** — vehicles brake gradually approaching red lights and accelerate smoothly on green
- **Automatic despawn** — vehicles are removed from memory after exiting the screen
- **Frame-rate independent** — all movement uses delta time at 60 FPS target

## Requirements

- Rust (edition 2021)
- SDL2 development libraries installed on your system
- `rand` crate (included in dependencies)

### Installing SDL2

**Ubuntu/Debian:**

```bash
sudo apt install libsdl2-dev
```

**macOS (Homebrew):**

```bash
brew install sdl2
```

**Arch Linux:**

```bash
sudo pacman -S sdl2
```

## Building and Running

```bash
cargo build --release
cargo run --release
```

## Controls

| Key     | Action                                   |
| ------- | ---------------------------------------- |
| `Up`    | Spawn vehicle from south (heading north) |
| `Down`  | Spawn vehicle from north (heading south) |
| `Left`  | Spawn vehicle from east (heading west)   |
| `Right` | Spawn vehicle from west (heading east)   |
| `R`     | Spawn vehicle from a random direction    |
| `Esc`   | Quit the simulation                      |

A cooldown (1 second) prevents spamming vehicles in the same lane. Spawning is also blocked if a vehicle is too close to the spawn point.

## Architecture

The codebase follows a module-based architecture with clear separation of concerns:

```
src/
  main.rs           — entry point, SDL2 init, game loop
  config.rs         — all constants (window, roads, vehicles, timing, colors)
  road.rs           — road geometry and lane marking rendering
  traffic_light.rs  — traffic light state machine, phase cycling, congestion algorithm
  vehicle.rs        — vehicle struct, state machine, movement, Bezier path following
  intersection.rs   — cubic Bezier path computation for all direction/route combinations
  input.rs          — SDL2 event handling, spawn commands, cooldown enforcement
  renderer.rs       — all SDL2 draw calls (roads, lights, rotated vehicles)
  simulation.rs     — per-frame tick: following distance, vehicle updates, despawn
```

### Game Loop

Each frame follows this sequence:

1. **Input** — poll keyboard events, queue spawn commands
2. **Spawn** — create vehicles from queued commands (respecting cooldown and clearance)
3. **Simulate** — tick traffic lights, sort vehicles front-to-back, apply following distance, update positions
4. **Despawn** — remove vehicles that have exited the screen
5. **Render** — clear to grass, draw roads, traffic lights, vehicles
6. **Frame cap** — sleep to maintain 60 FPS target

### Traffic Light Cycle

The intersection uses a two-phase cycle with all-red safety windows:

```
Green(D) — direction D has green, all others red  (dynamic duration)
  → AllRed (0.5s)
  → Green(D') — LQF picks the busiest direction next
  → AllRed (0.5s)
  → ... repeat
```

The default round-robin order (N → E → S → W) is used for tie-breaking when queues are equal. When no vehicles are present the active green phase is held frozen; the timer resumes once any vehicle appears.

Green duration formula: `clamp(1.0 + 0.5 × queue_count, 1.0, 8.0)` seconds.

### Vehicle State Machine

```
Approaching → (red light) → Waiting → (green light) → InIntersection → Exiting → Despawned
                  (green light) ↗
```

- **Approaching**: moves toward stop line, decelerates smoothly if red
- **Waiting**: stopped at stop line, resumes on green with smooth acceleration
- **InIntersection**: follows precomputed Bezier waypoint path
- **Exiting**: continues straight off-screen, removed after passing window bounds

### Turning Paths

Vehicle turns use cubic Bezier curves with four control points:

- **P0**: intersection entry point
- **P1**: extends from entry along approach heading
- **P2**: extends back from exit along exit heading
- **P3**: intersection exit point

Right turns use 25px control arms (tight curve), left turns use 50px (wider curve). The heading angle is derived from the Bezier tangent at each point, giving smooth rotation throughout the turn.

## Configuration

All constants are centralized in `src/config.rs`:

| Constant       | Value     | Description                             |
| -------------- | --------- | --------------------------------------- |
| Window size    | 1200x1200 | Simulation window dimensions            |
| Lane width     | 60px      | Width of each lane                      |
| Vehicle speed  | 150 px/s  | Constant travel speed                   |
| Deceleration   | 300 px/s² | Braking rate                            |
| Acceleration   | 200 px/s² | Resume rate                             |
| Safety gap     | 60px      | Minimum edge-to-edge following distance |
| Spawn cooldown | 1.0s      | Minimum time between spawns per lane    |
| Min green      | 1.0s      | Minimum green phase duration            |
| Max green      | 8.0s      | Maximum green phase duration            |

## Testing

```bash
cargo test
```

The project includes 52 unit tests covering traffic light cycling, vehicle movement, following distance, Bezier path computation, spawn clearance, despawn logic, and congestion-aware timing.
