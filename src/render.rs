use macroquad::prelude::*;

use crate::ship::Ship;
use crate::swarm::{Shot, Swarm, SwarmId};

const SHIP_SIZE: f32 = 10.0;
const SHIP_MIN_SPEED: f32 = 0.001;
const SHIP_BACK_ANGLE: f32 = 2.4;
const SHIP_BACK_SCALE: f32 = 0.6;
const SHOT_LINE_WIDTH: f32 = 5.0;
const LOCK_LINE_WIDTH: f32 = 1.0;
const LOCK_MIN_ALPHA: f32 = 0.1;
const LOCK_ALPHA_RANGE: f32 = 0.9;
const TARGET_MARKER_RADIUS: f32 = 2.0;
const TARGET_MARKER_ALPHA: f32 = 0.50;
const CENTER_MARKER_RADIUS: f32 = 4.0;
const SWARM_OVERLAY_ALPHA: f32 = 0.25;
const SWARM_LINE_WIDTH: f32 = 1.0;

pub fn draw_ship(ship: &Ship, color: Color) {
    let pos = ship.pos;
    let vel = ship.vel;

    let angle = if vel.length() > SHIP_MIN_SPEED {
        vel.to_angle()
    } else {
        0.0
    };

    let front = Vec2::from_angle(angle) * SHIP_SIZE;
    let back_left = Vec2::from_angle(angle + SHIP_BACK_ANGLE) * SHIP_SIZE * SHIP_BACK_SCALE;
    let back_right = Vec2::from_angle(angle - SHIP_BACK_ANGLE) * SHIP_SIZE * SHIP_BACK_SCALE;

    draw_triangle(pos + front, pos + back_left, pos + back_right, color);

    // lock-on in progress: alpha scales with lock progress
    if let Some(target_pos) = ship.lock.target_pos {
        let progress = if ship.lock.time > 0 {
            ship.lock.progress as f32 / ship.lock.time as f32
        } else {
            0.0
        };
        let alpha = LOCK_MIN_ALPHA + progress * LOCK_ALPHA_RANGE;
        draw_line(
            pos.x,
            pos.y,
            target_pos.x,
            target_pos.y,
            LOCK_LINE_WIDTH,
            color.with_alpha(alpha),
        );
    }
}

pub fn draw_shots(shots: &[Shot], color_of: impl Fn(SwarmId) -> Color) {
    for shot in shots {
        let color = color_of(shot.swarm);
        draw_line(
            shot.from.x,
            shot.from.y,
            shot.to.x,
            shot.to.y,
            SHOT_LINE_WIDTH,
            color,
        );
    }
}

pub fn draw_swarm(swarm: &Swarm, color: Color) {
    for (ship, _) in &swarm.ships {
        draw_ship(ship, color);
    }

    draw_circle(
        swarm.target_pos.x,
        swarm.target_pos.y,
        TARGET_MARKER_RADIUS,
        color.with_alpha(TARGET_MARKER_ALPHA),
    );

    let overlay = color.with_alpha(SWARM_OVERLAY_ALPHA);

    draw_circle_lines(
        swarm.center.x,
        swarm.center.y,
        swarm.config.vision_range,
        SWARM_LINE_WIDTH,
        overlay,
    );

    draw_circle(
        swarm.center.x,
        swarm.center.y,
        CENTER_MARKER_RADIUS,
        overlay,
    );

    draw_line(
        swarm.center.x,
        swarm.center.y,
        swarm.target_pos.x,
        swarm.target_pos.y,
        SWARM_LINE_WIDTH,
        overlay,
    );
}

pub fn draw_background_cover(texture: &Texture2D, aspect_ratio: f32) {
    let screen_aspect = screen_width() / screen_height();

    let (render_w, render_h) = if screen_aspect > aspect_ratio {
        (screen_width(), screen_width() / aspect_ratio)
    } else {
        (screen_height() * aspect_ratio, screen_height())
    };

    draw_texture_ex(
        texture,
        0.0,
        0.0,
        WHITE,
        DrawTextureParams {
            dest_size: Some(vec2(render_w, render_h)),
            ..Default::default()
        },
    );
}
