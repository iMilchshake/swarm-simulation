use std::collections::HashMap;

use glam::Vec2;
use std::rc::Rc;

use crate::repulsion::RepulsionMap;
use crate::ship::{Ship, ShipConfig, ShipId};
use crate::simulation::Bounds;

const GOLDEN_ANGLE: f32 = 2.399_963_1;
/// Speed factor for chasing and fleeing
const FULL_SPEED_FACTOR: f32 = 1.0;
/// Below this speed an idle swarm heads for the map center instead
const MIN_CRUISE_HEADING_SPEED: f32 = 0.1;

pub type SwarmId = u32;

/// A shot fired during one simulation step (for rendering).
#[derive(Clone, Copy, Debug)]
pub struct Shot {
    pub from: Vec2,
    pub to: Vec2,
    pub swarm: SwarmId,
}

#[derive(Clone)]
pub struct SwarmConfig {
    /// maximum number of ships in a swarm
    pub max_ships: u32,

    /// swarm position distribution scale
    pub scale: f32,

    /// maximum vision range to see other swarms
    pub vision_range: f32,

    /// minimum accel/decel multiplier at max swarm size (1.0 = no penalty, 0.4 = 40% accel at max_ships)
    pub min_accel_factor: f32,

    /// angular spread of enemy repulsion in radians (~45 degrees)
    pub enemy_sigma: f32,

    /// angular spread of wall repulsion in radians
    pub wall_sigma: f32,

    /// angular spread of the penalty against reversing direction
    pub velocity_sigma: f32,

    /// distance at which walls start repelling
    pub wall_detect_range: f32,

    /// distance of the flee target from the swarm center
    pub flee_distance: f32,

    /// minimum distance of the flee target to the bounds
    pub wall_margin: f32,

    /// strength of the penalty against reversing direction
    pub velocity_penalty_strength: f32,

    /// other swarms must be at least this much smaller to be considered prey
    pub prey_size_difference: u32,

    /// fraction of max speed used when idle and roaming
    pub cruise_speed_factor: f32,

    /// how much the speed factor drops per tick when slowing down to cruise
    pub slow_down_rate: f32,
}

impl Default for SwarmConfig {
    fn default() -> Self {
        SwarmConfig {
            max_ships: 30,
            scale: 10.0,
            vision_range: 500.0,
            min_accel_factor: 0.5,
            enemy_sigma: 0.8,
            wall_sigma: 0.5,
            velocity_sigma: 1.0,
            wall_detect_range: 150.0,
            flee_distance: 400.0,
            wall_margin: 50.0,
            velocity_penalty_strength: 0.3,
            prey_size_difference: 5,
            cruise_speed_factor: 0.4,
            slow_down_rate: 0.005,
        }
    }
}

/// Swarm consisting of multiple ships.
/// Ships that are part of the swarm are assigned a position releative to
/// the Swarms target position.
/// The swarms own position is the average position of all ships
pub struct Swarm {
    pub id: SwarmId,
    /// keeps track of all ships and their **relative** position to swarm's target position
    pub ships: Vec<(Ship, Vec2)>,
    pub target_pos: Vec2,
    pub direction: f32,
    pub center: Vec2,
    pub config: Rc<SwarmConfig>,
    /// Mean ship velocity per tick, used for momentum penalty
    pub velocity: Vec2,
    /// fraction of max ship speed the swarm currently aims for
    pub speed_factor: f32,
    /// speed factor of the current decision, `speed_factor` eases down towards it
    target_speed_factor: f32,
}

#[derive(Debug)]
pub struct SwarmDecision {
    pub target: Vec2,
    /// idle roaming at reduced speed
    pub cruising: bool,
}

impl Swarm {
    /// Spawn a new swarm with n ships at a given location
    pub fn spawn(
        id: SwarmId,
        pos: Vec2,
        num_ships: u32,
        swarm_config: Rc<SwarmConfig>,
        ship_config: Rc<ShipConfig>,
    ) -> Swarm {
        let mut ships = Vec::new();

        // spawn ships in spiral layout using golden angle (sunflower structure)
        for ship_idx in 0..num_ships {
            let n = ship_idx as f32;
            let x_local = f32::sqrt(n) * f32::cos(n * GOLDEN_ANGLE) * swarm_config.scale;
            let y_local = f32::sqrt(n) * f32::sin(n * GOLDEN_ANGLE) * swarm_config.scale;
            let ship = Ship::spawn(
                Vec2::new(pos.x + x_local, pos.y + y_local),
                Rc::clone(&ship_config),
            );
            ships.push((ship, Vec2::new(x_local, y_local)));
        }

        Swarm {
            id,
            ships,
            target_pos: pos,
            center: pos,
            direction: 0.0,
            config: swarm_config,
            velocity: Vec2::ZERO,
            speed_factor: FULL_SPEED_FACTOR,
            target_speed_factor: FULL_SPEED_FACTOR,
        }
    }

    pub fn set_target(&mut self, pos: Vec2) {
        let to_target = pos - self.center;

        // rotate all relative positions
        let new_direction = to_target.y.atan2(to_target.x);
        let rotation = Vec2::from_angle(new_direction - self.direction);
        for (_, relative_pos) in &mut self.ships {
            *relative_pos = relative_pos.rotate(rotation);
        }
        self.direction = new_direction;

        // update ship global target positions
        self.target_pos = pos;
        for (ship, relative_pos) in &mut self.ships {
            ship.set_target(pos + *relative_pos);
        }
    }

    /// Head for the decided target at the speed matching the decision
    pub fn apply(&mut self, decision: SwarmDecision) {
        self.set_target(decision.target);
        self.target_speed_factor = if decision.cruising {
            self.config.cruise_speed_factor
        } else {
            FULL_SPEED_FACTOR
        };
    }

    /// Move all ships in the given direction at their max speed
    pub fn launch(&mut self, direction: Vec2) {
        for (ship, _) in &mut self.ships {
            ship.vel = direction * ship.config.max_speed;
        }
        let count = self.ships.len().max(1) as f32;
        self.velocity = self.ships.iter().map(|(s, _)| s.vel).sum::<Vec2>() / count;
    }

    /// Each ship locks onto the nearest enemy in aim_range, fires after a
    /// delay that scales with enemy speed. Returns the shots fired with the hit enemy's ID.
    pub fn fight(&mut self, enemies: &[&Ship]) -> Vec<(ShipId, Shot)> {
        let mut hits = Vec::new();

        let mut targeted_count: HashMap<ShipId, u32> = HashMap::new();
        for (ship, _) in self.ships.iter() {
            if let Some(target_id) = ship.lock.target {
                *targeted_count.entry(target_id).or_default() += 1;
            }
        }

        for (ship, _) in &mut self.ships {
            ship.lock.target_pos = None;

            match validate_lock(ship, enemies, &mut targeted_count) {
                Some(target) => {
                    if let Some(shot) = progress_lock(ship, target, self.id, &mut targeted_count) {
                        hits.push((target.id, shot));
                    }
                }
                None => acquire_target(ship, enemies, &mut targeted_count),
            }
        }

        hits
    }

    pub fn movement(&mut self) {
        let num_ships = self.ships.len() as f32;
        let max_ships = self.config.max_ships as f32;
        let occupancy_ratio = ((num_ships - 1.0) / (max_ships - 1.0).max(1.0)).clamp(0.0, 1.0);
        let accel_factor =
            (1.0 - occupancy_ratio) + (self.config.min_accel_factor * occupancy_ratio);

        // lower the speed cap gradually, the ships' braking would be too abrupt;
        // raise it at once, the ships' acceleration limit already smooths that
        self.speed_factor =
            (self.speed_factor - self.config.slow_down_rate).max(self.target_speed_factor);

        for (ship, _) in &mut self.ships {
            ship.movement(accel_factor, self.speed_factor);
        }
    }

    pub fn finalize(&mut self) {
        self.ships.retain(|(ship, _)| ship.health > 0);
        if self.ships.is_empty() {
            return;
        }
        let count = self.ships.len() as f32;
        self.center = self.ships.iter().map(|(s, _)| s.pos).sum::<Vec2>() / count;
        self.velocity = self.ships.iter().map(|(s, _)| s.vel).sum::<Vec2>() / count;
    }

    /// Enemy is dangerous if it is not clearly smaller than this swarm
    fn is_threat(&self, enemy: &Swarm) -> bool {
        enemy.num_ships() + self.config.prey_size_difference >= self.num_ships()
    }

    pub fn num_ships(&self) -> u32 {
        self.ships.len() as u32
    }

    /// Decide where to go, given the swarms in vision range
    pub fn decide(
        &self,
        nearby_swarms: &[(&Swarm, f32)],
        bounds: &Bounds,
    ) -> Option<SwarmDecision> {
        let config = &self.config;
        let mut chase_target: Option<Vec2> = None;
        let mut has_threat = false;

        for (swarm, _dist) in nearby_swarms {
            if self.is_threat(swarm) {
                has_threat = true;
            } else if chase_target.is_none() {
                chase_target = Some(swarm.center);
            }
        }

        if has_threat {
            let mut repulsion = self.wall_repulsion(bounds);

            for (enemy, dist) in nearby_swarms {
                if self.is_threat(enemy) {
                    let angle = (enemy.center - self.center).to_angle();
                    // scale strength by ship count ratio and inverse distance
                    let ship_ratio = enemy.num_ships() as f32 / self.num_ships().max(1) as f32;
                    let dist_factor = 1.0 - (dist / self.config.vision_range).min(1.0);
                    let strength = ship_ratio * dist_factor;
                    repulsion.add_repulsor(angle, strength, config.enemy_sigma);
                }
            }
            repulsion.add_velocity_penalty(
                self.velocity,
                config.velocity_penalty_strength,
                config.velocity_sigma,
            );

            Some(SwarmDecision {
                target: self.target_along(&repulsion, bounds),
                cruising: false,
            })
        } else if let Some(target) = chase_target {
            Some(SwarmDecision {
                target,
                cruising: false,
            })
        } else if bounds.contains(self.center) {
            Some(self.cruise(bounds))
        } else {
            None
        }
    }

    /// Roam ahead along the current heading, steering away from walls
    fn cruise(&self, bounds: &Bounds) -> SwarmDecision {
        let heading = if self.velocity.length() > MIN_CRUISE_HEADING_SPEED {
            self.velocity
        } else {
            bounds.center() - self.center
        };

        let mut repulsion = self.wall_repulsion(bounds);
        // negative repulsion attracts towards the heading
        repulsion.add_repulsor(
            heading.to_angle(),
            -self.config.velocity_penalty_strength,
            self.config.velocity_sigma,
        );

        SwarmDecision {
            target: self.target_along(&repulsion, bounds),
            cruising: true,
        }
    }

    fn wall_repulsion(&self, bounds: &Bounds) -> RepulsionMap {
        let mut repulsion = RepulsionMap::new();
        repulsion.add_wall_repulsion(
            self.center,
            bounds,
            self.config.wall_detect_range,
            self.config.wall_sigma,
        );
        repulsion
    }

    /// Point at flee distance in the best direction, kept inside the bounds
    fn target_along(&self, repulsion: &RepulsionMap, bounds: &Bounds) -> Vec2 {
        let dir = Vec2::from_angle(repulsion.best_angle());
        bounds.clamp_with_margin(
            self.center + dir * self.config.flee_distance,
            self.config.wall_margin,
        )
    }
}

fn find_enemy<'a>(enemies: &[&'a Ship], id: ShipId) -> Option<&'a Ship> {
    enemies.iter().find(|enemy| enemy.id == id).copied()
}

fn release_target(counts: &mut HashMap<ShipId, u32>, id: ShipId) {
    *counts.entry(id).or_insert(1) -= 1;
}

/// Drops the lock if its target is gone or out of range, else returns the target.
fn validate_lock<'a>(
    ship: &mut Ship,
    enemies: &[&'a Ship],
    counts: &mut HashMap<ShipId, u32>,
) -> Option<&'a Ship> {
    let target_id = ship.lock.target?;
    let target = find_enemy(enemies, target_id)
        .filter(|target| ship.pos.distance(target.pos) <= ship.config.aim_range);

    if target.is_none() {
        release_target(counts, target_id);
        ship.lock.target = None;
        ship.lock.progress = 0;
    }
    target
}

/// Advances the lock on `target`. Returns the shot if the ship fired.
fn progress_lock(
    ship: &mut Ship,
    target: &Ship,
    swarm: SwarmId,
    counts: &mut HashMap<ShipId, u32>,
) -> Option<Shot> {
    ship.lock.target_pos = Some(target.pos);
    ship.lock.progress += 1;

    let speed_ratio = target.speed() / ship.config.max_speed;
    let multiplier = 1.0 + speed_ratio * (ship.config.lock_time_factor - 1.0);
    ship.lock.time = (ship.config.fire_delay as f32 * multiplier) as u32;

    if ship.lock.progress < ship.lock.time {
        return None;
    }
    release_target(counts, target.id);
    ship.lock.target = None;
    ship.lock.progress = 0;
    Some(Shot {
        from: ship.pos,
        to: target.pos,
        swarm,
    })
}

/// Locks onto the nearest enemy in range that is not over-targeted.
fn acquire_target(ship: &mut Ship, enemies: &[&Ship], counts: &mut HashMap<ShipId, u32>) {
    let best = enemies
        .iter()
        .filter(|enemy| {
            let dist = ship.pos.distance(enemy.pos);
            let count = counts.get(&enemy.id).copied().unwrap_or(0);
            dist <= ship.config.aim_range && count < enemy.health
        })
        .min_by(|a, b| {
            let dist_a = ship.pos.distance_squared(a.pos);
            let dist_b = ship.pos.distance_squared(b.pos);
            dist_a.total_cmp(&dist_b)
        });

    if let Some(target) = best {
        ship.lock.target = Some(target.id);
        ship.lock.progress = 0;
        ship.lock.target_pos = Some(target.pos);
        *counts.entry(target.id).or_default() += 1;
    }
}
