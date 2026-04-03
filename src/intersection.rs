//! Intersection path computation using cubic Bezier curves.
//!
//! For each combination of approach [`Direction`] and [`Route`], this module
//! precomputes a series of `(f64, f64)` waypoints **and** heading angles that
//! guide the vehicle through the intersection.
//!
//! ## Coordinate system
//!
//! The intersection occupies the rectangle (540, 540) to (660, 660).
//! Lane centers:
//!   - Southbound lane (Direction::North): x = 570
//!   - Northbound lane (Direction::South): x = 630
//!   - Westbound lane  (Direction::East):  y = 570
//!   - Eastbound lane  (Direction::West):  y = 630
//!
//! ## Bezier curves
//!
//! Each path is a cubic Bezier B(t) = (1-t)^3*P0 + 3*(1-t)^2*t*P1
//!   + 3*(1-t)*t^2*P2 + t^3*P3, sampled at `TURN_ARC_WAYPOINTS` points.
//!
//! The tangent B'(t) gives the heading at each sample, used to orient the
//! vehicle's rendered rectangle smoothly through turns.

use std::f64::consts::PI;

use crate::config::{
    BEZIER_LEFT_CONTROL_DIST, BEZIER_RIGHT_CONTROL_DIST, ROAD_EDGE_END, ROAD_EDGE_START,
    TURN_ARC_WAYPOINTS,
};
use crate::traffic_light::Direction;
use crate::vehicle::Route;

/// Lane center for the southbound lane (Direction::North), x-coordinate.
const SOUTHBOUND_X: f64 = 570.0;
/// Lane center for the northbound lane (Direction::South), x-coordinate.
const NORTHBOUND_X: f64 = 630.0;
/// Lane center for the westbound lane (Direction::East), y-coordinate.
const WESTBOUND_Y: f64 = 570.0;
/// Lane center for the eastbound lane (Direction::West), y-coordinate.
const EASTBOUND_Y: f64 = 630.0;

/// Edge coordinates of the intersection box.
const ISECT_TOP: f64 = ROAD_EDGE_START as f64; // 540
const ISECT_BOTTOM: f64 = ROAD_EDGE_END as f64; // 660
const ISECT_LEFT: f64 = ROAD_EDGE_START as f64; // 540
const ISECT_RIGHT: f64 = ROAD_EDGE_END as f64; // 660

// ---------------------------------------------------------------------------
// Bezier helpers
// ---------------------------------------------------------------------------

/// Evaluate a cubic Bezier curve at parameter `t`.
fn bezier_point(
    p0: (f64, f64),
    p1: (f64, f64),
    p2: (f64, f64),
    p3: (f64, f64),
    t: f64,
) -> (f64, f64) {
    let u = 1.0 - t;
    let u2 = u * u;
    let u3 = u2 * u;
    let t2 = t * t;
    let t3 = t2 * t;
    (
        u3 * p0.0 + 3.0 * u2 * t * p1.0 + 3.0 * u * t2 * p2.0 + t3 * p3.0,
        u3 * p0.1 + 3.0 * u2 * t * p1.1 + 3.0 * u * t2 * p2.1 + t3 * p3.1,
    )
}

/// Evaluate the tangent (first derivative) of a cubic Bezier at parameter `t`.
fn bezier_tangent(
    p0: (f64, f64),
    p1: (f64, f64),
    p2: (f64, f64),
    p3: (f64, f64),
    t: f64,
) -> (f64, f64) {
    let u = 1.0 - t;
    let u2 = u * u;
    let t2 = t * t;
    (
        3.0 * u2 * (p1.0 - p0.0) + 6.0 * u * t * (p2.0 - p1.0) + 3.0 * t2 * (p3.0 - p2.0),
        3.0 * u2 * (p1.1 - p0.1) + 6.0 * u * t * (p2.1 - p1.1) + 3.0 * t2 * (p3.1 - p2.1),
    )
}

/// Return the heading angle in radians from a tangent vector.
/// 0 = rightward (+x), PI/2 = downward (+y in screen coords).
fn heading_from_tangent(tangent: (f64, f64)) -> f64 {
    tangent.1.atan2(tangent.0)
}

/// Sample a cubic Bezier into waypoints and headings.
fn sample_bezier(
    p0: (f64, f64),
    p1: (f64, f64),
    p2: (f64, f64),
    p3: (f64, f64),
    n: usize,
) -> (Vec<(f64, f64)>, Vec<f64>) {
    let mut path = Vec::with_capacity(n);
    let mut headings = Vec::with_capacity(n);
    for i in 0..n {
        let t = (i as f64 + 1.0) / n as f64;
        path.push(bezier_point(p0, p1, p2, p3, t));
        headings.push(heading_from_tangent(bezier_tangent(p0, p1, p2, p3, t)));
    }
    (path, headings)
}

// ---------------------------------------------------------------------------
// Direction heading helpers
// ---------------------------------------------------------------------------

/// Unit vector for the direction a vehicle is traveling (screen coords).
fn direction_unit_vector(dir: Direction) -> (f64, f64) {
    match dir {
        Direction::North => (0.0, 1.0),  // heading south (down)
        Direction::South => (0.0, -1.0), // heading north (up)
        Direction::East => (-1.0, 0.0),  // heading west (left)
        Direction::West => (1.0, 0.0),   // heading east (right)
    }
}

// ---------------------------------------------------------------------------
// Entry / exit points for each direction+route
// ---------------------------------------------------------------------------

/// Entry point at the intersection edge for a given approach direction.
fn entry_point(dir: Direction) -> (f64, f64) {
    match dir {
        Direction::North => (SOUTHBOUND_X, ISECT_TOP),
        Direction::South => (NORTHBOUND_X, ISECT_BOTTOM),
        Direction::East => (ISECT_RIGHT, WESTBOUND_Y),
        Direction::West => (ISECT_LEFT, EASTBOUND_Y),
    }
}

/// Exit point and exit direction for each (approach direction, route) pair.
fn exit_info(dir: Direction, route: Route) -> ((f64, f64), Direction) {
    match route {
        Route::Straight => match dir {
            Direction::North => ((SOUTHBOUND_X, ISECT_BOTTOM), Direction::North),
            Direction::South => ((NORTHBOUND_X, ISECT_TOP), Direction::South),
            Direction::East => ((ISECT_LEFT, WESTBOUND_Y), Direction::East),
            Direction::West => ((ISECT_RIGHT, EASTBOUND_Y), Direction::West),
        },
        Route::Right => match dir {
            Direction::North => ((ISECT_LEFT, WESTBOUND_Y), Direction::East),
            Direction::South => ((ISECT_RIGHT, EASTBOUND_Y), Direction::West),
            Direction::East => ((NORTHBOUND_X, ISECT_TOP), Direction::South),
            Direction::West => ((SOUTHBOUND_X, ISECT_BOTTOM), Direction::North),
        },
        Route::Left => match dir {
            Direction::North => ((ISECT_RIGHT, EASTBOUND_Y), Direction::West),
            Direction::South => ((ISECT_LEFT, WESTBOUND_Y), Direction::East),
            Direction::East => ((SOUTHBOUND_X, ISECT_BOTTOM), Direction::North),
            Direction::West => ((NORTHBOUND_X, ISECT_TOP), Direction::South),
        },
    }
}

// ---------------------------------------------------------------------------
// Public API
// ---------------------------------------------------------------------------

/// Compute the waypoint path and per-waypoint headings through the
/// intersection for the given approach direction and route.
///
/// Returns:
/// - `Vec<(f64, f64)>` waypoints from intersection entry to exit.
/// - `Vec<f64>` heading angles (radians) at each waypoint.
/// - [`Direction`] the vehicle travels after completing the path.
pub fn compute_path(
    direction: Direction,
    route: Route,
) -> (Vec<(f64, f64)>, Vec<f64>, Direction) {
    let p0 = entry_point(direction);
    let (p3, exit_dir) = exit_info(direction, route);
    let entry_vec = direction_unit_vector(direction);
    let exit_vec = direction_unit_vector(exit_dir);

    let control_dist = match route {
        Route::Straight => {
            // For straight paths the control points are 1/3 and 2/3 along the line.
            let dx = p3.0 - p0.0;
            let dy = p3.1 - p0.1;
            let p1 = (p0.0 + dx / 3.0, p0.1 + dy / 3.0);
            let p2 = (p0.0 + 2.0 * dx / 3.0, p0.1 + 2.0 * dy / 3.0);
            let (path, headings) = sample_bezier(p0, p1, p2, p3, TURN_ARC_WAYPOINTS);
            return (path, headings, exit_dir);
        }
        Route::Right => BEZIER_RIGHT_CONTROL_DIST,
        Route::Left => BEZIER_LEFT_CONTROL_DIST,
    };

    // P1 = entry + control_dist in approach heading direction
    let p1 = (
        p0.0 + entry_vec.0 * control_dist,
        p0.1 + entry_vec.1 * control_dist,
    );
    // P2 = exit - control_dist in exit heading direction (i.e., back from exit)
    let p2 = (
        p3.0 - exit_vec.0 * control_dist,
        p3.1 - exit_vec.1 * control_dist,
    );

    let (path, headings) = sample_bezier(p0, p1, p2, p3, TURN_ARC_WAYPOINTS);
    (path, headings, exit_dir)
}

/// Return the heading angle in radians for a vehicle traveling in the given
/// direction on a straight road segment.
///
/// Convention: 0 = rightward (+x), PI/2 = downward (+y screen coords).
pub fn heading_for_direction(dir: Direction) -> f64 {
    match dir {
        Direction::North => PI / 2.0,        // heading south (down)
        Direction::South => -PI / 2.0,       // heading north (up)
        Direction::East => PI,               // heading west (left)
        Direction::West => 0.0,              // heading east (right)
    }
}

// ---------------------------------------------------------------------------
// Tests
// ---------------------------------------------------------------------------

#[cfg(test)]
mod tests {
    use super::*;

    /// Helper to check that a path ends near the expected exit.
    fn assert_path_endpoints(
        path: &[(f64, f64)],
        expected_exit: (f64, f64),
        tolerance: f64,
    ) {
        let last = path.last().expect("path should not be empty");
        assert!(
            (last.0 - expected_exit.0).abs() < tolerance
                && (last.1 - expected_exit.1).abs() < tolerance,
            "path end {:?} should be near {:?} (tolerance {})",
            last,
            expected_exit,
            tolerance,
        );
    }

    #[test]
    fn straight_north_path() {
        let (path, _headings, exit_dir) = compute_path(Direction::North, Route::Straight);
        assert_eq!(exit_dir, Direction::North);
        assert!(!path.is_empty());
        assert_path_endpoints(&path, (SOUTHBOUND_X, ISECT_BOTTOM), 1.0);
    }

    #[test]
    fn straight_south_path() {
        let (path, _headings, exit_dir) = compute_path(Direction::South, Route::Straight);
        assert_eq!(exit_dir, Direction::South);
        assert_path_endpoints(&path, (NORTHBOUND_X, ISECT_TOP), 1.0);
    }

    #[test]
    fn straight_east_path() {
        let (path, _headings, exit_dir) = compute_path(Direction::East, Route::Straight);
        assert_eq!(exit_dir, Direction::East);
        assert_path_endpoints(&path, (ISECT_LEFT, WESTBOUND_Y), 1.0);
    }

    #[test]
    fn straight_west_path() {
        let (path, _headings, exit_dir) = compute_path(Direction::West, Route::Straight);
        assert_eq!(exit_dir, Direction::West);
        assert_path_endpoints(&path, (ISECT_RIGHT, EASTBOUND_Y), 1.0);
    }

    #[test]
    fn right_turn_north_path() {
        let (path, _headings, exit_dir) = compute_path(Direction::North, Route::Right);
        assert_eq!(exit_dir, Direction::East);
        assert_path_endpoints(&path, (ISECT_LEFT, WESTBOUND_Y), 1.0);
    }

    #[test]
    fn right_turn_south_path() {
        let (path, _headings, exit_dir) = compute_path(Direction::South, Route::Right);
        assert_eq!(exit_dir, Direction::West);
        assert_path_endpoints(&path, (ISECT_RIGHT, EASTBOUND_Y), 1.0);
    }

    #[test]
    fn right_turn_east_path() {
        let (path, _headings, exit_dir) = compute_path(Direction::East, Route::Right);
        assert_eq!(exit_dir, Direction::South);
        assert_path_endpoints(&path, (NORTHBOUND_X, ISECT_TOP), 1.0);
    }

    #[test]
    fn right_turn_west_path() {
        let (path, _headings, exit_dir) = compute_path(Direction::West, Route::Right);
        assert_eq!(exit_dir, Direction::North);
        assert_path_endpoints(&path, (SOUTHBOUND_X, ISECT_BOTTOM), 1.0);
    }

    #[test]
    fn left_turn_north_path() {
        let (path, _headings, exit_dir) = compute_path(Direction::North, Route::Left);
        assert_eq!(exit_dir, Direction::West);
        assert_path_endpoints(&path, (ISECT_RIGHT, EASTBOUND_Y), 1.0);
    }

    #[test]
    fn left_turn_south_path() {
        let (path, _headings, exit_dir) = compute_path(Direction::South, Route::Left);
        assert_eq!(exit_dir, Direction::East);
        assert_path_endpoints(&path, (ISECT_LEFT, WESTBOUND_Y), 1.0);
    }

    #[test]
    fn left_turn_east_path() {
        let (path, _headings, exit_dir) = compute_path(Direction::East, Route::Left);
        assert_eq!(exit_dir, Direction::North);
        assert_path_endpoints(&path, (SOUTHBOUND_X, ISECT_BOTTOM), 1.0);
    }

    #[test]
    fn left_turn_west_path() {
        let (path, _headings, exit_dir) = compute_path(Direction::West, Route::Left);
        assert_eq!(exit_dir, Direction::South);
        assert_path_endpoints(&path, (NORTHBOUND_X, ISECT_TOP), 1.0);
    }

    #[test]
    fn all_paths_have_correct_waypoint_count() {
        let directions = [Direction::North, Direction::South, Direction::East, Direction::West];
        let routes = [Route::Straight, Route::Right, Route::Left];
        for &dir in &directions {
            for &route in &routes {
                let (path, headings, _) = compute_path(dir, route);
                assert_eq!(
                    path.len(),
                    TURN_ARC_WAYPOINTS,
                    "path for {:?}/{:?} should have {} waypoints",
                    dir,
                    route,
                    TURN_ARC_WAYPOINTS,
                );
                assert_eq!(
                    headings.len(),
                    TURN_ARC_WAYPOINTS,
                    "headings for {:?}/{:?} should have {} entries",
                    dir,
                    route,
                    TURN_ARC_WAYPOINTS,
                );
            }
        }
    }

    #[test]
    fn all_path_waypoints_stay_near_intersection() {
        let margin = 5.0;
        let directions = [Direction::North, Direction::South, Direction::East, Direction::West];
        let routes = [Route::Straight, Route::Right, Route::Left];
        for &dir in &directions {
            for &route in &routes {
                let (path, _, _) = compute_path(dir, route);
                for (i, &(x, y)) in path.iter().enumerate() {
                    assert!(
                        x >= ISECT_LEFT - margin && x <= ISECT_RIGHT + margin
                            && y >= ISECT_TOP - margin && y <= ISECT_BOTTOM + margin,
                        "waypoint {} of {:?}/{:?} at ({:.1}, {:.1}) is outside intersection bounds",
                        i, dir, route, x, y,
                    );
                }
            }
        }
    }

    #[test]
    fn headings_are_continuous_for_turns() {
        // Verify headings don't have huge jumps between consecutive waypoints.
        let directions = [Direction::North, Direction::South, Direction::East, Direction::West];
        let routes = [Route::Right, Route::Left];
        for &dir in &directions {
            for &route in &routes {
                let (_, headings, _) = compute_path(dir, route);
                for i in 1..headings.len() {
                    let diff = (headings[i] - headings[i - 1]).abs();
                    // Normalize to [-PI, PI]
                    let diff = if diff > PI { 2.0 * PI - diff } else { diff };
                    assert!(
                        diff < 0.5, // less than ~28 degrees per step
                        "heading jump too large at step {} for {:?}/{:?}: {:.3} rad",
                        i, dir, route, diff,
                    );
                }
            }
        }
    }
}
