use glam::Vec2;
use std::collections::HashMap;
use std::rc::Rc;

use crate::ship::{Ship, ShipConfig, ShipId};
use crate::swarm::{Shot, Swarm, SwarmConfig, SwarmDecision, SwarmId};

pub struct SimulationConfig {
    /// number of swarms the caller keeps alive
    pub num_swarms: usize,
    pub swarm: SwarmConfig,
    pub ship: ShipConfig,
}

impl Default for SimulationConfig {
    fn default() -> Self {
        SimulationConfig {
            num_swarms: 15,
            swarm: SwarmConfig::default(),
            ship: ShipConfig::default(),
        }
    }
}

pub struct Bounds {
    pub min: Vec2,
    pub max: Vec2,
}

impl Bounds {
    pub fn new(width: f32, height: f32) -> Self {
        Bounds {
            min: Vec2::ZERO,
            max: Vec2::new(width, height),
        }
    }

    pub fn center(&self) -> Vec2 {
        (self.min + self.max) / 2.0
    }

    pub fn contains(&self, pos: Vec2) -> bool {
        pos.cmpge(self.min).all() && pos.cmple(self.max).all()
    }

    pub fn clamp_with_margin(&self, pos: Vec2, margin: f32) -> Vec2 {
        pos.clamp(
            self.min + Vec2::splat(margin),
            self.max - Vec2::splat(margin),
        )
    }
}

pub struct Simulation {
    swarms: Vec<Swarm>,
    ship_config: Rc<ShipConfig>,
    swarm_config: Rc<SwarmConfig>,
    bounds: Bounds,
    next_swarm_id: SwarmId,
}

impl Simulation {
    pub fn new(config: SimulationConfig, bounds: Bounds) -> Simulation {
        Simulation {
            swarms: vec![],
            next_swarm_id: 0,
            ship_config: Rc::new(config.ship),
            swarm_config: Rc::new(config.swarm),
            bounds,
        }
    }

    pub fn swarms(&self) -> &[Swarm] {
        &self.swarms
    }

    pub fn bounds(&self) -> &Bounds {
        &self.bounds
    }

    /// Spawn a new swarm at the given position, returns its index
    pub fn spawn_swarm(&mut self, pos: Vec2, num_ships: u32) -> usize {
        let swarm = Swarm::spawn(
            self.next_swarm_id,
            pos,
            num_ships,
            Rc::clone(&self.swarm_config),
            Rc::clone(&self.ship_config),
        );
        self.next_swarm_id += 1;
        self.swarms.push(swarm);
        self.swarms.len() - 1
    }

    /// Spawn a swarm at `pos` that flies towards `target` at max speed
    pub fn spawn_swarm_entering(&mut self, pos: Vec2, target: Vec2, num_ships: u32) -> usize {
        let idx = self.spawn_swarm(pos, num_ships);
        let swarm = &mut self.swarms[idx];
        swarm.set_target(target);
        swarm.launch((target - pos).normalize_or_zero());
        idx
    }

    /// Get other swarms within vision range with their distances, sorted by distance
    pub fn get_swarms_in_range(&self, swarm_idx: usize) -> Vec<(&Swarm, f32)> {
        let swarm = &self.swarms[swarm_idx];
        let range_sq = self.swarm_config.vision_range * self.swarm_config.vision_range;
        let mut in_range = Vec::new();

        for (idx, other) in self.swarms.iter().enumerate() {
            if idx == swarm_idx {
                continue;
            }
            let dist_sq = swarm.center.distance_squared(other.center);
            if dist_sq <= range_sq {
                in_range.push((other, dist_sq.sqrt()));
            }
        }

        in_range.sort_by(|a, b| a.1.total_cmp(&b.1));
        in_range
    }

    /// Perform one update of the simulation, returns the shots fired
    pub fn step(&mut self) -> Vec<Shot> {
        // Phase 1: Collect decisions (read-only)
        let decisions: Vec<Option<SwarmDecision>> = (0..self.swarms.len())
            .map(|idx| self.swarms[idx].decide(&self.get_swarms_in_range(idx), &self.bounds))
            .collect();

        // Phase 2: Apply decisions
        for (swarm, decision) in self.swarms.iter_mut().zip(decisions) {
            if let Some(d) = decision {
                swarm.apply(d);
            }
        }

        // Phase 3: Movement
        for swarm in &mut self.swarms {
            swarm.movement();
        }

        // Phase 4: Combat, each swarm fights nearby enemy ships
        let mut all_hits: Vec<ShipId> = Vec::new();
        let mut shots: Vec<Shot> = Vec::new();

        for swarm_idx in 0..self.swarms.len() {
            let (before, rest) = self.swarms.split_at_mut(swarm_idx);
            let (swarm, after) = rest.split_first_mut().unwrap();

            let enemies: Vec<&Ship> = before
                .iter()
                .chain(after.iter())
                .filter(|other| other.center.distance(swarm.center) <= swarm.config.vision_range)
                .flat_map(|s| s.ships.iter().map(|(ship, _)| ship))
                .collect();

            for (hit_id, shot) in swarm.fight(&enemies) {
                all_hits.push(hit_id);
                shots.push(shot);
            }
        }

        let mut hit_counts: HashMap<ShipId, u32> = HashMap::new();
        for hit_id in all_hits {
            *hit_counts.entry(hit_id).or_default() += 1;
        }
        for (ship, _) in self.swarms.iter_mut().flat_map(|s| s.ships.iter_mut()) {
            if let Some(hits) = hit_counts.get(&ship.id) {
                ship.health = ship.health.saturating_sub(*hits);
            }
        }

        // Phase 5: Finalize
        for swarm in &mut self.swarms {
            swarm.finalize();
        }

        // cleanup dead swarms
        self.swarms.retain(|s| !s.ships.is_empty());

        shots
    }
}
