use glam::Vec2;
use std::f32::consts::{FRAC_PI_2, PI};
use swarm_simulation::repulsion::RepulsionMap;
use swarm_simulation::simulation::Bounds;

fn best_dir(map: &RepulsionMap) -> Vec2 {
    Vec2::from_angle(map.best_angle())
}

#[test]
fn empty_map_prefers_angle_zero() {
    assert_eq!(RepulsionMap::new().best_angle(), 0.0);
}

#[test]
fn repulsor_points_best_direction_away() {
    for angle in [0.0, FRAC_PI_2, PI, -FRAC_PI_2, 1.0] {
        let mut map = RepulsionMap::new();
        map.add_repulsor(angle, 1.0, 0.5);
        let away = -Vec2::from_angle(angle);
        assert!(best_dir(&map).dot(away) > 0.95, "repulsor at {angle}");
    }
}

#[test]
fn stronger_repulsor_dominates() {
    let mut map = RepulsionMap::new();
    map.add_repulsor(0.0, 2.0, 0.5);
    map.add_repulsor(PI, 1.0, 0.5);
    assert!(best_dir(&map).x < 0.0);
}

#[test]
fn wall_repulsion_steers_away_from_left_wall() {
    let bounds = Bounds::new(1000.0, 1000.0);
    let mut map = RepulsionMap::new();
    map.add_wall_repulsion(Vec2::new(20.0, 500.0), &bounds, 150.0, 0.5);
    assert!(best_dir(&map).dot(Vec2::X) > 0.9);
}

#[test]
fn wall_repulsion_steers_away_from_bottom_wall() {
    let bounds = Bounds::new(1000.0, 1000.0);
    let mut map = RepulsionMap::new();
    map.add_wall_repulsion(Vec2::new(500.0, 980.0), &bounds, 150.0, 0.5);
    assert!(best_dir(&map).y < -0.5);
}

#[test]
fn wall_repulsion_steers_away_from_corner() {
    let bounds = Bounds::new(1000.0, 1000.0);
    let mut map = RepulsionMap::new();
    map.add_wall_repulsion(Vec2::new(20.0, 20.0), &bounds, 150.0, 0.5);
    let dir = best_dir(&map);
    assert!(dir.x > 0.0 && dir.y > 0.0, "dir={dir}");
}

#[test]
fn wall_repulsion_ignores_distant_walls() {
    let bounds = Bounds::new(1000.0, 1000.0);
    let mut map = RepulsionMap::new();
    map.add_wall_repulsion(Vec2::new(500.0, 500.0), &bounds, 150.0, 0.5);
    assert_eq!(map.best_angle(), 0.0);
}

#[test]
fn velocity_penalty_prefers_keeping_direction() {
    for angle in [0.0, FRAC_PI_2, PI, -FRAC_PI_2] {
        let velocity = Vec2::from_angle(angle) * 5.0;
        let mut map = RepulsionMap::new();
        map.add_velocity_penalty(velocity, 1.0, 1.0);
        assert!(
            best_dir(&map).dot(velocity.normalize()) > 0.95,
            "angle {angle}"
        );
    }
}

#[test]
fn velocity_penalty_ignores_near_zero_velocity() {
    let mut map = RepulsionMap::new();
    map.add_velocity_penalty(Vec2::new(-0.01, 0.0), 1.0, 1.0);
    assert_eq!(map.best_angle(), 0.0);
}
