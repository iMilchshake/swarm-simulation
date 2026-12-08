use macroquad::miniquad::conf::Platform;
use macroquad::prelude::*;
use std::collections::HashMap;

use macroquad_viewplane_camera::ViewplaneCamera;

use swarm_simulation::render::{draw_background_cover, draw_shots, draw_swarm, draw_swarm_debug};
use swarm_simulation::simulation::{Bounds, Simulation, SimulationConfig};
use swarm_simulation::swarm::SwarmId;
use swarm_simulation::timestep::FixedTimestep;

const NUM_SWARMS: usize = 15;
const MAP_WIDTH: f32 = 1980.;
const MAP_HEIGHT: f32 = 1980.;
const SPAWN_MARGIN: f32 = 100.;
const MIN_SHIPS: u32 = 2;

fn window_conf() -> Conf {
    Conf {
        window_title: "Multi Swarm".to_owned(),
        platform: Platform {
            swap_interval: Some(1), // vsync on
            ..Default::default()
        },
        ..Default::default()
    }
}

fn random_color() -> Color {
    Color::new(
        rand::gen_range(0.0, 1.0),
        rand::gen_range(0.0, 1.0),
        rand::gen_range(0.0, 1.0),
        1.0,
    )
}

fn random_pos(bounds: &Bounds) -> Vec2 {
    Vec2::new(
        rand::gen_range(SPAWN_MARGIN, bounds.max.x - SPAWN_MARGIN),
        rand::gen_range(SPAWN_MARGIN, bounds.max.y - SPAWN_MARGIN),
    )
}

/// Random point along a random edge, pushed outward by `offset`
fn random_outside_pos(bounds: &Bounds, offset: f32) -> Vec2 {
    let x = rand::gen_range(bounds.min.x, bounds.max.x);
    let y = rand::gen_range(bounds.min.y, bounds.max.y);
    match rand::gen_range(0, 4) {
        0 => Vec2::new(x, bounds.min.y - offset),
        1 => Vec2::new(x, bounds.max.y + offset),
        2 => Vec2::new(bounds.min.x - offset, y),
        _ => Vec2::new(bounds.max.x + offset, y),
    }
}

#[macroquad::main(window_conf)]
async fn main() {
    let bounds = Bounds::new(MAP_WIDTH, MAP_HEIGHT);
    let mut camera = ViewplaneCamera::new(MAP_WIDTH, MAP_HEIGHT);

    let config = SimulationConfig {
        num_swarms: NUM_SWARMS,
        ..Default::default()
    };
    let num_swarms = config.num_swarms;
    let max_ships = config.swarm.max_ships;
    let swarm_scale = config.swarm.scale;
    let mut sim = Simulation::new(config, bounds);

    let mut colors: HashMap<SwarmId, Color> = HashMap::new();

    let background = load_texture("assets/backgrounds/space_background1.png")
        .await
        .unwrap();

    for _ in 0..num_swarms {
        let num_ships = rand::gen_range(MIN_SHIPS, max_ships);
        sim.spawn_swarm(random_pos(sim.bounds()), num_ships);
    }

    let background_aspect = background.width() / background.height();
    let mut timestep = FixedTimestep::default();
    let mut show_debug = true;

    loop {
        camera.set_viewport(0, 0, screen_width() as i32, screen_height() as i32);
        camera.handle_inputs();

        if is_key_pressed(KeyCode::F1) {
            show_debug = !show_debug;
        }

        // respawn swarms outside the map if below target count
        while sim.swarms().len() < num_swarms {
            let num_ships = rand::gen_range(MIN_SHIPS, max_ships);
            let offset = swarm_scale * (num_ships as f32).sqrt() + SPAWN_MARGIN;
            let pos = random_outside_pos(sim.bounds(), offset);
            let target = random_pos(sim.bounds());
            sim.spawn_swarm_entering(pos, target, num_ships);
        }

        for swarm in sim.swarms() {
            colors.entry(swarm.id).or_insert_with(random_color);
        }

        let mut shots = Vec::new();
        for _ in 0..timestep.steps(get_frame_time() as f64) {
            shots.extend(sim.step());
        }

        clear_background(WHITE);

        draw_background_cover(&background, background_aspect);

        camera.apply();

        let bounds = sim.bounds();
        draw_rectangle_lines(
            bounds.min.x,
            bounds.min.y,
            bounds.max.x - bounds.min.x,
            bounds.max.y - bounds.min.y,
            4.0,
            BLACK,
        );

        for swarm in sim.swarms() {
            draw_swarm(swarm, colors[&swarm.id]);
            if show_debug {
                draw_swarm_debug(swarm, colors[&swarm.id]);
            }
        }

        draw_shots(&shots, |id| colors.get(&id).copied().unwrap_or(GRAY));

        // shots of swarms destroyed this frame are drawn before pruning
        colors.retain(|id, _| sim.swarms().iter().any(|swarm| swarm.id == *id));

        camera.reset_camera();

        next_frame().await;
    }
}
