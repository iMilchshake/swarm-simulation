use macroquad::prelude::*;
use std::rc::Rc;

use swarm_simulation::render::draw_ship;
use swarm_simulation::ship::{Ship, ShipConfig};
use swarm_simulation::timestep::FixedTimestep;

#[macroquad::main("Move Ship")]
async fn main() {
    let config = Rc::new(ShipConfig::default());
    let start_pos = Vec2::new(screen_width() / 2.0, screen_height() / 2.0);
    let mut ship = Ship::spawn(start_pos, config);

    let mut timestep = FixedTimestep::default();

    loop {
        // Handle mouse click to set target
        if is_mouse_button_pressed(MouseButton::Left) {
            let (mx, my) = mouse_position();
            ship.set_target(Vec2::new(mx, my));
        }

        // Update ship
        for _ in 0..timestep.steps(get_frame_time() as f64) {
            ship.movement(1.0, 1.0);
        }

        // Render
        clear_background(WHITE);
        draw_ship(&ship, BLUE);

        next_frame().await;
    }
}
