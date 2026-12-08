use glam::Vec2;
use std::rc::Rc;
use swarm_simulation::ship::ShipConfig;
use swarm_simulation::simulation::Bounds;
use swarm_simulation::swarm::{Swarm, SwarmConfig};

const SELF_POS: Vec2 = Vec2::new(1000.0, 1000.0);
const ENEMY_POS: Vec2 = Vec2::new(1200.0, 1000.0);

fn spawn(id: u32, pos: Vec2, ships: u32, config: SwarmConfig) -> Swarm {
    Swarm::spawn(
        id,
        pos,
        ships,
        Rc::new(config),
        Rc::new(ShipConfig::default()),
    )
}

/// Decides for a swarm of `own` ships facing one enemy swarm of `enemy` ships.
fn decide_against(own: u32, enemy: u32) -> (Swarm, Option<Vec2>) {
    let me = spawn(0, SELF_POS, own, SwarmConfig::default());
    let other = spawn(1, ENEMY_POS, enemy, SwarmConfig::default());
    let dist = me.center.distance(other.center);
    let target = me
        .decide(&[(&other, dist)], &Bounds::new(2000.0, 2000.0))
        .map(|decision| decision.target);
    (me, target)
}

fn assert_flees(own: u32, enemy: u32) {
    let (me, target) = decide_against(own, enemy);
    let flee_dir = (target.expect("should flee") - me.center).normalize();
    assert!(flee_dir.dot(Vec2::NEG_X) > 0.9, "flee_dir={flee_dir}");
}

#[test]
fn flees_from_larger_enemy() {
    assert_flees(10, 20);
}

#[test]
fn flees_from_equal_sized_enemy() {
    assert_flees(10, 10);
}

#[test]
fn flees_from_slightly_smaller_enemy_within_size_difference() {
    // 4 ships smaller, prey_size_difference is 5
    assert_flees(20, 16);
}

#[test]
fn flees_from_enemy_exactly_at_size_difference() {
    assert_flees(20, 15);
}

#[test]
fn chases_much_smaller_enemy() {
    let (_, target) = decide_against(20, 2);
    assert_eq!(target, Some(ENEMY_POS));
}

#[test]
fn chases_enemy_just_beyond_size_difference() {
    let (_, target) = decide_against(20, 14);
    assert_eq!(target, Some(ENEMY_POS));
}

#[test]
fn no_decision_without_nearby_swarms() {
    let me = spawn(0, SELF_POS, 10, SwarmConfig::default());
    assert!(me.decide(&[], &Bounds::new(2000.0, 2000.0)).is_none());
}

fn first_step_speeds(num_ships: u32, config: SwarmConfig) -> Vec<f32> {
    let mut swarm = spawn(0, Vec2::ZERO, num_ships, config);
    swarm.set_target(Vec2::new(100_000.0, 0.0));
    swarm.movement();
    swarm.ships.iter().map(|(ship, _)| ship.speed()).collect()
}

#[test]
fn accel_factor_is_one_for_single_ship() {
    let max_accel = ShipConfig::default().max_accel;
    let speeds = first_step_speeds(1, SwarmConfig::default());
    assert!((speeds[0] - max_accel).abs() < 1e-5);
}

#[test]
fn accel_factor_stays_at_minimum_above_max_ships() {
    let config = SwarmConfig {
        max_ships: 30,
        min_accel_factor: 0.5,
        ..Default::default()
    };
    let expected = ShipConfig::default().max_accel * 0.5;
    for speed in first_step_speeds(100, config) {
        assert!((speed - expected).abs() < 1e-5, "speed={speed}");
    }
}

#[test]
fn accel_factor_is_never_negative() {
    let config = SwarmConfig {
        max_ships: 10,
        min_accel_factor: 0.0,
        ..Default::default()
    };
    let swarm_speeds = first_step_speeds(1000, config);
    assert!(swarm_speeds.iter().all(|&speed| speed.abs() < 1e-6));
}

#[test]
fn finalize_sets_velocity_to_mean_ship_velocity() {
    let mut swarm = spawn(0, SELF_POS, 3, SwarmConfig::default());
    let velocities = [
        Vec2::new(3.0, 0.0),
        Vec2::new(0.0, 6.0),
        Vec2::new(0.0, 0.0),
    ];
    for ((ship, _), vel) in swarm.ships.iter_mut().zip(velocities) {
        ship.vel = vel;
    }
    swarm.finalize();
    assert!((swarm.velocity - Vec2::new(1.0, 2.0)).length() < 1e-5);
}

#[test]
fn finalize_sets_center_to_mean_ship_position() {
    let mut swarm = spawn(0, SELF_POS, 2, SwarmConfig::default());
    swarm.ships[0].0.pos = Vec2::new(0.0, 0.0);
    swarm.ships[1].0.pos = Vec2::new(10.0, 20.0);
    swarm.finalize();
    assert!((swarm.center - Vec2::new(5.0, 10.0)).length() < 1e-5);
}

#[test]
fn finalize_removes_dead_ships() {
    let mut swarm = spawn(0, SELF_POS, 3, SwarmConfig::default());
    swarm.ships[0].0.health = 0;
    swarm.finalize();
    assert_eq!(swarm.num_ships(), 2);
}

#[test]
fn finalize_on_empty_swarm_keeps_finite_center() {
    let mut swarm = spawn(0, SELF_POS, 0, SwarmConfig::default());
    swarm.finalize();
    assert!(swarm.center.is_finite());
    assert!(swarm.velocity.is_finite());
}

#[test]
fn finalize_on_fully_dead_swarm_keeps_finite_center() {
    let mut swarm = spawn(0, SELF_POS, 2, SwarmConfig::default());
    for (ship, _) in &mut swarm.ships {
        ship.health = 0;
    }
    swarm.finalize();
    assert_eq!(swarm.num_ships(), 0);
    assert!(swarm.center.is_finite());
}
