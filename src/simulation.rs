//! Per-frame simulation update logic.
//!
//! The [`tick`] function is the single entry point called each frame from the
//! game loop. It advances traffic lights, sorts vehicles front-to-back within
//! each lane, computes safe following distances, and then updates every vehicle.
//!
//! ## Following distance
//!
//! Vehicles in the same lane must maintain a minimum edge-to-edge gap
//! ([`SAFETY_GAP`]). The gap is measured from the
//! trailing vehicle's front edge to the leading vehicle's back edge. When a
//! trailing vehicle gets too close it stops (velocity = 0). When the gap opens
//! up again it resumes at normal speed.
//!
//! Processing order matters: vehicles are sorted front-to-back so the leading
//! vehicle decides first (it checks the traffic light), and trailing vehicles
//! react to the leader's updated position.

use crate::config::{
    DECELERATION_RATE, DESPAWN_MARGIN, SAFETY_GAP, VEHICLE_SPEED, WINDOW_HEIGHT, WINDOW_WIDTH,
};
use crate::traffic_light::{Direction, LightState, QueueCounts, TrafficController, TrafficLight};
use crate::vehicle::{Vehicle, VehicleState};

/// Advance the entire simulation by `dt` seconds.
///
/// This function replaces the inline vehicle-update loop that previously lived
/// in `main.rs`. It handles:
///
/// 1. Traffic light cycling (`controller.update` + `controller.apply`).
/// 2. Sorting vehicles front-to-back per lane.
/// 3. Following-distance checks (trailing vehicles stop when too close).
/// 4. Individual vehicle updates (traffic-light obedience, movement).
/// 5. Despawning vehicles that have left the screen.
///
/// Returns the number of vehicles despawned this tick (for throughput tracking).
///
/// # Arguments
/// * `vehicles` - Mutable vec of all active vehicles in the simulation.
/// * `light_controller` - The traffic controller managing signal phases.
/// * `traffic_lights` - The four traffic light structs (updated in-place).
/// * `dt` - Elapsed time in seconds since the previous frame.
pub fn tick(
    vehicles: &mut Vec<Vehicle>,
    light_controller: &mut TrafficController,
    traffic_lights: &mut [TrafficLight],
    dt: f64,
) -> usize {
    // --- 1. Advance traffic lights (congestion-aware) ----------------------
    let queues = count_waiting_vehicles(vehicles);
    light_controller.update_with_queues(dt, &queues);
    light_controller.apply(traffic_lights);

    // --- 2. Sort vehicles front-to-back per lane --------------------------
    // We build an index list sorted so that, within each direction, the
    // vehicle closest to the intersection (i.e. "in front") comes first.
    // This lets us process leaders before followers.
    sort_front_to_back(vehicles);

    // --- Intersection clearance guard ------------------------------------
    // Track which approach directions currently have a vehicle mid-crossing.
    // A vehicle from direction A must not enter the intersection while any
    // vehicle from direction B ≠ A is still crossing: their bezier paths can
    // converge to the same exit lane, causing a collision at the exit point.
    //
    // NOTE: vehicles from the *same* direction can coexist in the intersection
    // safely — they entered the same lane and are sequenced by following distance
    // before ever reaching the stop line, so their paths never cross.
    let mut dirs_in_intersection = [false; 4]; // indexed by direction_order()
    for v in vehicles.iter() {
        if v.state == VehicleState::InIntersection {
            dirs_in_intersection[direction_order(v.direction) as usize] = true;
        }
    }
    let any_in_intersection = dirs_in_intersection.iter().any(|&b| b);

    // --- 3 & 4. Update each vehicle, checking the one ahead ---------------
    // Because we sorted front-to-back, when we process vehicle i the vehicle
    // at index i-1 (if it shares the same direction) is the one directly
    // ahead, and it has already been updated this frame.
    //
    // We iterate by index because we need to peek at the previous vehicle.
    let len = vehicles.len();
    for i in 0..len {
        let raw_light = light_controller.light_state_for_direction(vehicles[i].direction);

        // Hold a Waiting or Approaching vehicle at the stop line while any
        // vehicle from a *different* direction is still crossing. Same-direction
        // vehicles are already spaced by following-distance and can coexist.
        let my_dir_idx = direction_order(vehicles[i].direction) as usize;
        let should_block = any_in_intersection
            && !dirs_in_intersection[my_dir_idx]
            && matches!(
                vehicles[i].state,
                VehicleState::Waiting | VehicleState::Approaching
            );
        let light = if should_block {
            LightState::Red
        } else {
            raw_light
        };

        // Find the vehicle directly ahead in the same lane (if any).
        // Because the vec is sorted front-to-back per direction, the vehicle
        // ahead is the closest preceding index with the same direction.
        let ahead_back_pos = find_vehicle_ahead_back_position(vehicles, i);

        // Decide whether the trailing vehicle must stop for following distance.
        apply_following_distance(&mut vehicles[i], light, ahead_back_pos);

        // Run the normal per-vehicle state-machine update.
        vehicles[i].update(dt, light);
    }

    // --- 5. Remove vehicles that have left the screen --------------------
    despawn_exited(vehicles)
}

/// Remove vehicles whose center is more than [`DESPAWN_MARGIN`] pixels
/// past any window edge.
///
/// Only vehicles in the [`VehicleState::Exiting`] state are candidates for
/// removal — other states should never be off-screen.
///
/// Returns the number of vehicles removed this call.
fn despawn_exited(vehicles: &mut Vec<Vehicle>) -> usize {
    let before = vehicles.len();

    let x_min = -DESPAWN_MARGIN;
    let x_max = WINDOW_WIDTH as f64 + DESPAWN_MARGIN;
    let y_min = -DESPAWN_MARGIN;
    let y_max = WINDOW_HEIGHT as f64 + DESPAWN_MARGIN;

    vehicles.retain(|v| {
        // Only despawn vehicles that are in the Exiting state.
        if v.state != VehicleState::Exiting {
            return true;
        }
        // Keep the vehicle if its center is still within the padded bounds.
        v.pos.0 > x_min && v.pos.0 < x_max && v.pos.1 > y_min && v.pos.1 < y_max
    });

    before - vehicles.len()
}

/// Count the number of vehicles in the `Approaching` or `Waiting` state for
/// each direction. These are the vehicles that are queued up and will benefit
/// from a longer green phase.
///
/// Vehicles that are `InIntersection` or `Exiting` are excluded because they
/// are already committed to crossing and do not contribute to queue pressure.
fn count_waiting_vehicles(vehicles: &[Vehicle]) -> QueueCounts {
    let mut counts = QueueCounts::default();
    for v in vehicles {
        if v.state == VehicleState::Approaching || v.state == VehicleState::Waiting {
            match v.direction {
                Direction::North => counts.north += 1,
                Direction::South => counts.south += 1,
                Direction::East => counts.east += 1,
                Direction::West => counts.west += 1,
            }
        }
    }
    counts
}

/// Sort the vehicle vec so that within each direction group, the vehicle
/// closest to the intersection (the "front" of the queue) comes first.
///
/// "Closest to the intersection" depends on direction:
/// - Southbound (Direction::North): largest y first
/// - Northbound (Direction::South): smallest y first
/// - Westbound  (Direction::East):  smallest x first
/// - Eastbound  (Direction::West):  largest x first
fn sort_front_to_back(vehicles: &mut [Vehicle]) {
    vehicles.sort_by(|a, b| {
        // Primary sort: group by direction (deterministic ordering).
        let dir_ord = direction_order(a.direction).cmp(&direction_order(b.direction));
        if dir_ord != std::cmp::Ordering::Equal {
            return dir_ord;
        }
        // Secondary sort: front-to-back within the same direction.
        // "Front" = closer to / further into the intersection.
        match a.direction {
            // Southbound: higher y is further along → descending y
            Direction::North => b
                .pos
                .1
                .partial_cmp(&a.pos.1)
                .unwrap_or(std::cmp::Ordering::Equal),
            // Northbound: lower y is further along → ascending y
            Direction::South => a
                .pos
                .1
                .partial_cmp(&b.pos.1)
                .unwrap_or(std::cmp::Ordering::Equal),
            // Westbound: lower x is further along → ascending x
            Direction::East => a
                .pos
                .0
                .partial_cmp(&b.pos.0)
                .unwrap_or(std::cmp::Ordering::Equal),
            // Eastbound: higher x is further along → descending x
            Direction::West => b
                .pos
                .0
                .partial_cmp(&a.pos.0)
                .unwrap_or(std::cmp::Ordering::Equal),
        }
    });
}

/// Map each direction to a stable integer for deterministic grouping in the sort.
fn direction_order(dir: Direction) -> u8 {
    match dir {
        Direction::North => 0,
        Direction::South => 1,
        Direction::East => 2,
        Direction::West => 3,
    }
}

/// Scan backwards from index `i` to find the nearest vehicle ahead in the same
/// lane. Returns the back-edge position of that vehicle (along the travel axis),
/// or `None` if there is no vehicle ahead.
///
/// Because the vec is sorted front-to-back per direction, the vehicle ahead is
/// the closest preceding index that shares the same direction.
fn find_vehicle_ahead_back_position(vehicles: &[Vehicle], i: usize) -> Option<f64> {
    let current_dir = vehicles[i].direction;
    // Walk backwards; due to the sort, the first match is the vehicle directly ahead.
    for j in (0..i).rev() {
        if vehicles[j].direction == current_dir {
            return Some(vehicles[j].back_position());
        }
    }
    None
}

/// Apply following-distance logic to a vehicle before its normal update.
///
/// Instead of instantly snapping velocity, this sets the `target_velocity` so
/// the vehicle smoothly decelerates when approaching a vehicle ahead and
/// smoothly accelerates when the gap opens up. If the gap is critically small
/// the vehicle is hard-stopped to prevent overlap.
///
/// Vehicles already in the intersection or exiting are exempt from
/// following-distance constraints (they have committed to crossing).
fn apply_following_distance(vehicle: &mut Vehicle, light: LightState, ahead_back: Option<f64>) {
    // Vehicles inside or past the intersection are not constrained by
    // following distance — they must keep moving to clear the intersection.
    if vehicle.state == VehicleState::InIntersection || vehicle.state == VehicleState::Exiting {
        return;
    }

    if let Some(ahead_back_pos) = ahead_back {
        let my_front = vehicle.front_position();

        // Compute edge-to-edge gap. The sign convention depends on direction:
        // the gap is positive when there is space between them.
        let gap = match vehicle.direction {
            // Southbound: vehicle ahead has larger y; gap = ahead_back - my_front
            Direction::North => ahead_back_pos - my_front,
            // Northbound: vehicle ahead has smaller y; gap = my_front - ahead_back
            Direction::South => my_front - ahead_back_pos,
            // Westbound: vehicle ahead has smaller x; gap = my_front - ahead_back
            Direction::East => my_front - ahead_back_pos,
            // Eastbound: vehicle ahead has larger x; gap = ahead_back - my_front
            Direction::West => ahead_back_pos - my_front,
        };

        if gap < SAFETY_GAP * 0.5 {
            // Critically close — hard stop to prevent overlap.
            vehicle.velocity = 0.0;
            vehicle.target_velocity = 0.0;
            return;
        }

        // Compute the braking distance at the current velocity.
        let brake_dist = vehicle.velocity * vehicle.velocity / (2.0 * DECELERATION_RATE);

        // The effective distance we need to stop within is the gap minus the
        // safety gap (we want to come to rest with SAFETY_GAP still remaining).
        let stopping_room = gap - SAFETY_GAP;

        if stopping_room <= 0.0 {
            // Already within or at the safety gap — hard stop.
            vehicle.velocity = 0.0;
            vehicle.target_velocity = 0.0;
            return;
        }

        if stopping_room <= brake_dist + 1.0 {
            // Within braking distance of the safety gap — decelerate to zero.
            vehicle.target_velocity = 0.0;
            return;
        }

        // Sufficient gap — allow full speed (unless the traffic light logic
        // in vehicle.update() overrides this).
    }

    // If we reach here the gap is sufficient (or there is no vehicle ahead).
    // Set target to full speed so the vehicle can accelerate back.
    // However, do NOT override a Waiting vehicle's target — the traffic
    // light state machine handles that transition.
    if vehicle.state == VehicleState::Waiting {
        if light == LightState::Green {
            vehicle.target_velocity = VEHICLE_SPEED;
        }
    } else if vehicle.state == VehicleState::Approaching && vehicle.target_velocity < VEHICLE_SPEED
    {
        // Vehicle was slowed by following distance — gap has opened, allow
        // it to accelerate back to full speed.
        vehicle.target_velocity = VEHICLE_SPEED;
    }
}

// ---------------------------------------------------------------------------
// Tests
// ---------------------------------------------------------------------------

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::{SAFETY_GAP, SPAWN_NORTH, VEHICLE_LENGTH, VEHICLE_SPEED};
    use crate::traffic_light::LightState;
    use crate::vehicle::Route;

    /// Helper: create a southbound vehicle at the given y position.
    fn southbound_vehicle(id: u64, y: f64) -> Vehicle {
        Vehicle::new(id, (SPAWN_NORTH.0, y), Direction::North, Route::Straight)
    }

    #[test]
    fn vehicles_sorted_front_to_back_southbound() {
        let mut vehicles = vec![
            southbound_vehicle(1, 100.0), // further from intersection
            southbound_vehicle(2, 400.0), // closer to intersection
            southbound_vehicle(3, 250.0), // middle
        ];
        sort_front_to_back(&mut vehicles);
        // Southbound: higher y = further along = front of queue
        assert_eq!(vehicles[0].id, 2); // y=400 first
        assert_eq!(vehicles[1].id, 3); // y=250 second
        assert_eq!(vehicles[2].id, 1); // y=100 last
    }

    #[test]
    fn trailing_vehicle_stops_when_too_close() {
        // Place two southbound vehicles with a gap smaller than SAFETY_GAP.
        let half_len = VEHICLE_LENGTH / 2.0;
        let leader_y = 300.0;
        let follower_y = leader_y - half_len - half_len - (SAFETY_GAP / 2.0);
        // Edge-to-edge gap = leader_back - follower_front
        //   leader_back  = leader_y - half_len
        //   follower_front = follower_y + half_len
        //   gap = (leader_y - half_len) - (follower_y + half_len) = SAFETY_GAP / 2.0

        let mut follower = southbound_vehicle(2, follower_y);
        let ahead_back = leader_y - half_len;

        apply_following_distance(&mut follower, LightState::Red, Some(ahead_back));

        assert!(
            follower.velocity.abs() < f64::EPSILON,
            "trailing vehicle should stop when gap < SAFETY_GAP"
        );
    }

    #[test]
    fn trailing_vehicle_moves_when_gap_sufficient() {
        let half_len = VEHICLE_LENGTH / 2.0;
        let leader_y = 400.0;
        // Place follower far enough behind.
        let follower_y = leader_y - half_len - half_len - SAFETY_GAP - 50.0;

        let mut follower = southbound_vehicle(2, follower_y);
        let ahead_back = leader_y - half_len;

        apply_following_distance(&mut follower, LightState::Red, Some(ahead_back));

        // With smooth deceleration, the velocity is not altered when the gap is
        // sufficient — only target_velocity is set. The vehicle keeps its
        // current velocity (VEHICLE_SPEED from construction).
        assert!(
            follower.velocity > 0.0,
            "trailing vehicle should keep its velocity when gap >= SAFETY_GAP"
        );
        assert!(
            (follower.target_velocity - VEHICLE_SPEED).abs() < f64::EPSILON,
            "target_velocity should remain VEHICLE_SPEED when gap is sufficient"
        );
    }

    #[test]
    fn vehicles_queue_at_red_light() {
        // Simulate two southbound vehicles approaching a red light.
        //
        // With LQF enabled, the test vehicles (Direction::North) contribute to
        // the north queue count, so the controller re-prioritises North sooner
        // than a fixed round-robin would. To avoid the light turning green during
        // the test window, we use vehicles close to the stop line so they stop
        // quickly, and limit ticks to < 94 frames (the earliest North can turn
        // green given the East-green remainder and the AllRed window).
        let mut vehicles = vec![
            southbound_vehicle(1, 510.0), // 10 px before braking zone — stops in ~31 frames
            southbound_vehicle(2, 410.0), // queues up behind vehicle 1 — stops in ~55 frames
        ];

        let mut light_controller = TrafficController::new();
        let mut traffic_lights = crate::traffic_light::create_initial_lights();

        // Advance past the North-green phase into Green(East). A non-zero east
        // queue is required to allow phase transitions — the controller holds
        // green indefinitely when no vehicles are present. Using east:1 ensures
        // LQF picks East after AllRed, giving North a red light for the test.
        let advance_time = crate::config::GREEN_DURATION + crate::config::ALL_RED_DURATION + 0.01;
        let seed_queues = crate::traffic_light::QueueCounts {
            east: 1,
            ..Default::default()
        };
        light_controller.update_with_queues(advance_time, &seed_queues);
        light_controller.apply(&mut traffic_lights);

        // Confirm North is now red.
        assert_eq!(
            light_controller.light_state_for_direction(Direction::North),
            LightState::Red,
        );

        // Run 75 frames (1.2 s). The East-green phase has ~0.99 s remaining,
        // AllRed follows for 0.5 s. LQF gives North green at ~94 frames.
        // 75 frames keeps us safely inside the red window for North.
        for _ in 0..75 {
            tick(
                &mut vehicles,
                &mut light_controller,
                &mut traffic_lights,
                0.016,
            );
        }

        // All vehicles should have stopped (Waiting or Approaching with velocity 0).
        for v in &vehicles {
            assert!(
                v.velocity.abs() < f64::EPSILON,
                "vehicle {} should be stopped (velocity={}, state={:?})",
                v.id,
                v.velocity,
                v.state
            );
        }

        // Vehicles should not overlap: check pairwise edge-to-edge gaps.
        // Sort front-to-back first.
        let mut sorted = vehicles.clone();
        sort_front_to_back(&mut sorted);
        for i in 1..sorted.len() {
            let ahead_back = sorted[i - 1].back_position();
            let my_front = sorted[i].front_position();
            let gap = ahead_back - my_front; // southbound: ahead has higher y
            assert!(
                gap >= SAFETY_GAP - 3.0, // allow small tolerance for dt-based movement overshoot
                "gap between vehicle {} and {} is {}, expected >= {}",
                sorted[i - 1].id,
                sorted[i].id,
                gap,
                SAFETY_GAP
            );
        }
    }

    #[test]
    fn intersection_vehicles_not_constrained_by_following() {
        let mut v = southbound_vehicle(1, 590.0);
        v.state = VehicleState::InIntersection;
        v.velocity = VEHICLE_SPEED;

        // Even with a vehicle "ahead" very close, an in-intersection vehicle
        // should not be stopped.
        apply_following_distance(&mut v, LightState::Green, Some(595.0));

        assert!(
            v.velocity > 0.0,
            "in-intersection vehicle should not be stopped by following distance"
        );
    }

    #[test]
    fn despawn_removes_exiting_vehicles_past_window() {
        // Place an Exiting vehicle well past the bottom edge of the window.
        let mut v = southbound_vehicle(1, 1300.0);
        v.state = VehicleState::Exiting;

        let mut vehicles = vec![v];
        let removed = despawn_exited(&mut vehicles);

        assert_eq!(removed, 1, "vehicle past bottom edge should be despawned");
        assert!(vehicles.is_empty(), "vehicle list should be empty");
    }

    #[test]
    fn despawn_keeps_exiting_vehicles_still_on_screen() {
        // Place an Exiting vehicle still within the visible window.
        let mut v = southbound_vehicle(2, 800.0);
        v.state = VehicleState::Exiting;

        let mut vehicles = vec![v];
        let removed = despawn_exited(&mut vehicles);

        assert_eq!(removed, 0, "on-screen vehicle should not be despawned");
        assert_eq!(vehicles.len(), 1);
    }

    #[test]
    fn despawn_does_not_remove_non_exiting_vehicles() {
        // An Approaching vehicle off-screen (e.g. just spawned) must not be removed.
        let v = southbound_vehicle(3, -30.0);
        assert_eq!(v.state, VehicleState::Approaching);

        let mut vehicles = vec![v];
        let removed = despawn_exited(&mut vehicles);

        assert_eq!(removed, 0, "non-Exiting vehicle should never be despawned");
        assert_eq!(vehicles.len(), 1);
    }

    #[test]
    fn tick_returns_despawn_count() {
        // Place an Exiting vehicle far off-screen so it gets removed in one tick.
        let mut v = southbound_vehicle(1, 1500.0);
        v.state = VehicleState::Exiting;

        let mut vehicles = vec![v];
        let mut light_controller = TrafficController::new();
        let mut traffic_lights = crate::traffic_light::create_initial_lights();

        let despawned = tick(
            &mut vehicles,
            &mut light_controller,
            &mut traffic_lights,
            0.016,
        );
        assert_eq!(despawned, 1, "tick should report one despawned vehicle");
        assert!(vehicles.is_empty());
    }

    #[test]
    fn following_distance_resumes_after_gap_opens() {
        let half_len = VEHICLE_LENGTH / 2.0;
        let mut follower = southbound_vehicle(2, 100.0);

        // First: close gap → vehicle hard-stops (gap < SAFETY_GAP).
        let close_back = 100.0 + half_len + (SAFETY_GAP / 2.0);
        apply_following_distance(&mut follower, LightState::Green, Some(close_back));
        assert!(follower.velocity.abs() < f64::EPSILON, "should stop");
        assert!(
            follower.target_velocity.abs() < f64::EPSILON,
            "target should be zero when stopped by following distance"
        );

        // Second: gap opens → target velocity restored so vehicle can accelerate.
        let far_back = 100.0 + half_len + SAFETY_GAP + 50.0;
        apply_following_distance(&mut follower, LightState::Green, Some(far_back));
        assert!(
            (follower.target_velocity - VEHICLE_SPEED).abs() < f64::EPSILON,
            "target_velocity should be restored when gap opens"
        );
    }
}
