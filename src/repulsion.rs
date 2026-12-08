use glam::Vec2;
use std::f32::consts::{PI, TAU};

use crate::simulation::Bounds;

const NUM_ANGLES: usize = 64;
/// Cap on the summed wall repulsion so walls don't overwhelm enemy repulsors
const MAX_WALL_WEIGHT: f32 = 1.5;
const MIN_VELOCITY_SQ: f32 = 0.001;
const ANGLE_STEP: f32 = TAU / NUM_ANGLES as f32;

/// Gaussian function for smooth weight falloff
fn gaussian(x: f32, sigma: f32) -> f32 {
    (-x * x / (2.0 * sigma * sigma)).exp()
}

/// Computes the shortest angular distance between two angles (in radians)
fn angle_diff(a: f32, b: f32) -> f32 {
    let diff = (a - b).rem_euclid(TAU);
    if diff > PI { diff - TAU } else { diff }
}

/// Converts an angle bucket index to its corresponding angle in radians
fn bucket_to_angle(bucket: usize) -> f32 {
    bucket as f32 * ANGLE_STEP
}

/// A map of directional weights used to compute the best flee direction.
/// Each bucket represents a discrete angle. Repulsors subtract from weights,
/// and the angle with the highest remaining weight is chosen as the flee direction.
pub struct RepulsionMap {
    weights: [f32; NUM_ANGLES],
}

impl RepulsionMap {
    /// Create a new repulsion map with all weights initialized to 0
    pub fn new() -> Self {
        RepulsionMap {
            weights: [0.0; NUM_ANGLES],
        }
    }

    /// Add a repulsor at the given angle with gaussian decay to neighboring buckets.
    /// The strength is subtracted from the weight at the center angle and decays
    /// to neighboring angles based on sigma.
    pub fn add_repulsor(&mut self, angle: f32, strength: f32, sigma: f32) {
        for bucket in 0..NUM_ANGLES {
            let bucket_angle = bucket_to_angle(bucket);
            let diff = angle_diff(bucket_angle, angle).abs();
            let weight = strength * gaussian(diff, sigma);
            self.weights[bucket] -= weight;
        }
    }

    /// Add wall repulsion by raycasting from the given position in each direction.
    /// Walls closer than detect_range will add repulsion proportional to proximity.
    /// The total wall repulsion is normalized to prevent walls from overwhelming
    /// enemy repulsors.
    pub fn add_wall_repulsion(
        &mut self,
        pos: Vec2,
        bounds: &Bounds,
        detect_range: f32,
        sigma: f32,
    ) {
        // (angle, strength): 1.0 at the wall, 0.0 at the range limit
        let wall_repulsors = || {
            (0..NUM_ANGLES).filter_map(|bucket| {
                let angle = bucket_to_angle(bucket);
                let dist = raycast_to_bounds(pos, Vec2::from_angle(angle), bounds);
                (dist < detect_range).then(|| (angle, 1.0 - (dist / detect_range)))
            })
        };

        let total_strength: f32 = wall_repulsors().map(|(_, strength)| strength).sum();
        let scale = if total_strength > MAX_WALL_WEIGHT {
            MAX_WALL_WEIGHT / total_strength
        } else {
            1.0
        };

        for (angle, strength) in wall_repulsors() {
            self.add_repulsor(angle, strength * scale, sigma);
        }
    }

    /// Penalize angles that require sharp turns from the current velocity direction.
    /// This encourages smoother, more momentum-preserving movement.
    pub fn add_velocity_penalty(&mut self, velocity: Vec2, strength: f32, sigma: f32) {
        if velocity.length_squared() < MIN_VELOCITY_SQ {
            return;
        }

        let opposite = (velocity.to_angle() + PI).rem_euclid(TAU);

        self.add_repulsor(opposite, strength, sigma);
    }

    /// Return the angle with the highest weight (least repulsion)
    pub fn best_angle(&self) -> f32 {
        // reversed so ties resolve to the lowest bucket
        let (best_bucket, _) = self
            .weights
            .iter()
            .enumerate()
            .rev()
            .max_by(|a, b| a.1.total_cmp(b.1))
            .expect("NUM_ANGLES > 0");

        bucket_to_angle(best_bucket)
    }
}

impl Default for RepulsionMap {
    fn default() -> Self {
        Self::new()
    }
}

/// Distance from a position along a direction to the closest boundary wall.
fn raycast_to_bounds(pos: Vec2, dir: Vec2, bounds: &Bounds) -> f32 {
    (0..2)
        .filter(|&axis| dir[axis] != 0.0)
        .map(|axis| {
            let wall = if dir[axis] < 0.0 {
                bounds.min[axis]
            } else {
                bounds.max[axis]
            };
            (wall - pos[axis]) / dir[axis]
        })
        .filter(|&t| t > 0.0)
        .fold(f32::MAX, f32::min)
}
