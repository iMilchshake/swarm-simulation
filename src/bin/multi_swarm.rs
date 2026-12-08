use macroquad::miniquad::conf::Platform;
use macroquad::prelude::*;

use macroquad_viewplane_camera::ViewplaneCamera;

use swarm_simulation::render::{draw_background_cover, draw_swarm};
use swarm_simulation::simulation::{Bounds, Simulation, SimulationConfig};

const NUM_SWARMS: usize = 15;
const MAP_WIDTH: f32 = 1980.;
const MAP_HEIGHT: f32 = 1980.;
const SIM_FRAME_TIME: f64 = 1. / 60.;
const SPAWN_MARGIN: f32 = 100.;
const MIN_SHIPS: u32 = 2;
const BACKGROUND_ASPECT: f32 = 16. / 9.;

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

fn generate_colors(n: usize) -> Vec<Color> {
    (0..n)
        .map(|_| {
            Color::new(
                rand::gen_range(0.0, 1.0),
                rand::gen_range(0.0, 1.0),
                rand::gen_range(0.0, 1.0),
                1.0,
            )
        })
        .collect()
}

fn random_pos(bounds: &Bounds) -> Vec2 {
    Vec2::new(
        rand::gen_range(SPAWN_MARGIN, bounds.max.x - SPAWN_MARGIN),
        rand::gen_range(SPAWN_MARGIN, bounds.max.y - SPAWN_MARGIN),
    )
}

fn random_edge_pos(bounds: &Bounds) -> Vec2 {
    let edge = rand::gen_range(0, 4);
    match edge {
        0 => Vec2::new(rand::gen_range(bounds.min.x, bounds.max.x), bounds.min.y),
        1 => Vec2::new(rand::gen_range(bounds.min.x, bounds.max.x), bounds.max.y),
        2 => Vec2::new(bounds.min.x, rand::gen_range(bounds.min.y, bounds.max.y)),
        _ => Vec2::new(bounds.max.x, rand::gen_range(bounds.min.y, bounds.max.y)),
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
    let mut sim = Simulation::new(config, bounds);

    let mut colors = generate_colors(num_swarms);

    let background = load_texture("assets/backgrounds/space_background1.png")
        .await
        .unwrap();

    for _ in 0..num_swarms {
        let num_ships = rand::gen_range(MIN_SHIPS, max_ships);
        sim.spawn_swarm(random_pos(sim.bounds()), num_ships);
    }

    let mut sim_time_lag = 0.0;

    loop {
        camera.set_viewport(0, 0, screen_width() as i32, screen_height() as i32);
        camera.handle_inputs();

        // respawn swarms at map edges if below target count
        while sim.swarms().len() < num_swarms {
            let num_ships = rand::gen_range(MIN_SHIPS, max_ships);
            sim.spawn_swarm(random_edge_pos(sim.bounds()), num_ships);
            colors.push(generate_colors(1)[0]);
        }

        // run simulation steps needed to catch up, but dont exceed target simulation speed
        sim_time_lag += get_frame_time() as f64;
        while sim_time_lag >= SIM_FRAME_TIME {
            sim.step();
            sim_time_lag -= SIM_FRAME_TIME;
        }

        clear_background(WHITE);

        draw_background_cover(&background, BACKGROUND_ASPECT);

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

        for (i, swarm) in sim.swarms().iter().enumerate() {
            let color = colors.get(i).copied().unwrap_or(GRAY);
            draw_swarm(swarm, color);
        }

        camera.reset_camera();

        next_frame().await;
    }
}
