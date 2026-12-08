use macroquad::prelude::*;
use std::rc::Rc;

use swarm_simulation::render::draw_swarm;
use swarm_simulation::ship::ShipConfig;
use swarm_simulation::swarm::{Swarm, SwarmConfig};
use swarm_simulation::timestep::FixedTimestep;

#[macroquad::main("Move Swarm")]
async fn main() {
    let ship_config = Rc::new(ShipConfig::default());
    let swarm_config = Rc::new(SwarmConfig::default());

    let start_pos = Vec2::new(screen_width() / 2.0, screen_height() / 2.0);
    let mut swarm = Swarm::spawn(0, start_pos, 30, swarm_config, ship_config);
    let mut timestep = FixedTimestep::default();

    loop {
        if is_mouse_button_pressed(MouseButton::Left) {
            let (mx, my) = mouse_position();
            swarm.set_target(Vec2::new(mx, my));
        }

        for _ in 0..timestep.steps(get_frame_time() as f64) {
            swarm.movement();
        }

        clear_background(WHITE);
        draw_swarm(&swarm, BLUE);

        next_frame().await;
    }
}
