use glam::Vec2;
use std::rc::Rc;
use swarm_simulation::ship::{Ship, ShipConfig};

fn test_ship_reaches_target(config: ShipConfig, target_pos: Vec2, start_velocity: Vec2) {
    let mut ship = Ship::spawn(Vec2::ZERO, Rc::new(config));
    ship.vel = start_velocity;
    ship.set_target(target_pos);

    for _ in 0..100 {
        ship.movement(1.0);
    }

    let dist_to_target = (ship.pos - ship.target_pos).length();
    assert!(
        dist_to_target < 0.001,
        "failed to reach target: dist={dist_to_target}"
    );
    assert!(
        ship.vel.length() < 0.001,
        "failed to stop: vel={}",
        ship.vel.length()
    );
}

macro_rules! ship_tests {
    ($($name:ident: ($speed:expr, $accel:expr, $decel:expr), ($tx:expr, $ty:expr), ($vx:expr, $vy:expr);)*) => {
        $(
            #[test]
            fn $name() {
                test_ship_reaches_target(
                    ShipConfig {
                        max_speed: $speed,
                        max_accel: $accel,
                        max_decel: $decel,
                        ..Default::default()
                    },
                    Vec2::new($tx, $ty),
                    Vec2::new($vx, $vy),
                );
            }
        )*
    };
}

ship_tests! {
    ship_reaches_target_1d_balanced: (10.0, 1.0, 1.0), (50.0, 0.0), (0.0, 0.0);
    ship_reaches_target_1d_high_accel: (10.0, 5.0, 1.0), (50.0, 0.0), (0.0, 0.0);
    ship_reaches_target_1d_high_decel: (10.0, 1.0, 5.0), (50.0, 0.0), (0.0, 0.0);
    ship_reaches_target_1d_short_distance: (10.0, 1.0, 1.0), (5.0, 0.0), (0.0, 0.0);
    ship_reaches_target_1d_long_distance: (10.0, 1.0, 1.0), (500.0, 0.0), (0.0, 0.0);
    ship_reaches_target_1d_low_accel: (10.0, 0.1, 0.1), (50.0, 0.0), (0.0, 0.0);
    ship_reaches_target_2d_balanced: (10.0, 1.0, 1.0), (30.0, 40.0), (0.0, 0.0);
    ship_reaches_target_2d_high_accel: (10.0, 5.0, 1.0), (30.0, 40.0), (0.0, 0.0);
    ship_reaches_target_2d_high_decel: (10.0, 1.0, 5.0), (30.0, 40.0), (0.0, 0.0);
    ship_reaches_target_2d_short_distance: (10.0, 1.0, 1.0), (3.0, 4.0), (0.0, 0.0);
    ship_reaches_target_2d_long_distance: (10.0, 1.0, 1.0), (300.0, 400.0), (0.0, 0.0);
    ship_reaches_target_2d_low_accel: (10.0, 0.1, 0.1), (30.0, 40.0), (0.0, 0.0);
    ship_reaches_target_2d_diagonal: (10.0, 1.0, 1.0), (50.0, 50.0), (0.0, 0.0);
    ship_reaches_target_1d_high_speed: (1000.0, 10.0, 10.0), (50.0, 0.0), (0.0, 0.0);
    ship_reaches_target_2d_high_speed: (1000.0, 10.0, 10.0), (30.0, 40.0), (0.0, 0.0);
    ship_reaches_target_2d_small_turn: (10.0, 1.0, 1.0), (50.0, 0.0), (0.0, 1.0);
    ship_reaches_target_2d_large_turn: (10.0, 0.1, 0.1), (50.0, 0.0), (0.0, 2.5);
}
