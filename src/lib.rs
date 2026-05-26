use bevy::prelude::*;

pub mod score;
pub mod player;
pub mod pipe;

pub const CANVAS_SIZE: Vec2 = Vec2::new(480., 270.);
pub const PIPE_SPEED: f32 = 200.;

#[derive(Event)]
pub struct EndGame;
