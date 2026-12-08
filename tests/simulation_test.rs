use glam::Vec2;
use swarm_simulation::ship::ShipConfig;
use swarm_simulation::simulation::{Bounds, Simulation, SimulationConfig};
use swarm_simulation::swarm::Shot;

const MAX_STEPS: usize = 200;

fn total_health(sim: &Simulation) -> u32 {
    sim.swarms()
        .iter()
        .flat_map(|swarm| swarm.ships.iter().map(|(ship, _)| ship.health))
        .sum()
}

fn hostile_simulation() -> Simulation {
    let config = SimulationConfig {
        ship: ShipConfig {
            aim_range: 500.0,
            fire_delay: 2,
            lock_time_factor: 1.0,
            health: 100,
            ..Default::default()
        },
        ..Default::default()
    };
    let mut sim = Simulation::new(config, Bounds::new(1000.0, 1000.0));
    sim.spawn_swarm(Vec2::new(450.0, 500.0), 5);
    sim.spawn_swarm(Vec2::new(550.0, 500.0), 5);
    sim
}

fn spawn_and_get_id(sim: &mut Simulation, pos: Vec2) -> u32 {
    let idx = sim.spawn_swarm(pos, 3);
    sim.swarms()[idx].id
}

/// Steps until the first shots are fired.
fn step_until_shots(sim: &mut Simulation) -> Vec<Shot> {
    (0..MAX_STEPS)
        .map(|_| sim.step())
        .find(|shots| !shots.is_empty())
        .expect("no shots fired")
}

#[test]
fn hostile_swarms_in_range_fire_shots_with_swarm_ids() {
    let mut sim = hostile_simulation();
    let ids: Vec<_> = sim.swarms().iter().map(|swarm| swarm.id).collect();
    let shots = step_until_shots(&mut sim);
    assert!(shots.iter().all(|shot| ids.contains(&shot.swarm)));
}

#[test]
fn shots_start_at_firing_swarm_ships() {
    let mut sim = hostile_simulation();
    let shots = step_until_shots(&mut sim);
    for shot in shots {
        let swarm = sim.swarms().iter().find(|s| s.id == shot.swarm);
        let swarm = swarm.expect("firing swarm still alive");
        assert!(swarm.ships.iter().any(|(ship, _)| ship.pos == shot.from));
        assert_ne!(shot.from, shot.to);
    }
}

#[test]
fn shots_damage_ships() {
    let mut sim = hostile_simulation();
    let before = total_health(&sim);
    let shots = step_until_shots(&mut sim);
    assert!(total_health(&sim) <= before - shots.len() as u32);
}

#[test]
fn swarm_ids_are_unique_and_increasing_across_swarm_deaths() {
    let config = SimulationConfig {
        ship: ShipConfig {
            aim_range: 500.0,
            fire_delay: 1,
            lock_time_factor: 1.0,
            health: 1,
            ..Default::default()
        },
        ..Default::default()
    };
    let mut sim = Simulation::new(config, Bounds::new(1000.0, 1000.0));
    let mut ids = vec![
        spawn_and_get_id(&mut sim, Vec2::new(450.0, 500.0)),
        spawn_and_get_id(&mut sim, Vec2::new(550.0, 500.0)),
    ];
    for _ in 0..MAX_STEPS {
        sim.step();
    }
    assert!(sim.swarms().len() < 2, "no swarm died");
    ids.push(spawn_and_get_id(&mut sim, Vec2::new(500.0, 100.0)));
    ids.push(spawn_and_get_id(&mut sim, Vec2::new(500.0, 900.0)));
    assert!(ids.windows(2).all(|pair| pair[0] < pair[1]), "ids={ids:?}");
}

#[test]
fn distant_swarms_do_not_fire() {
    let mut sim = Simulation::new(SimulationConfig::default(), Bounds::new(5000.0, 5000.0));
    sim.spawn_swarm(Vec2::new(500.0, 500.0), 5);
    sim.spawn_swarm(Vec2::new(4500.0, 4500.0), 5);
    assert!((0..50).all(|_| sim.step().is_empty()));
}
