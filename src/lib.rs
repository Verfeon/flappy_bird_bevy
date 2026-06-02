use bevy::prelude::*;

pub mod score;
pub mod player;
pub mod pipe;
pub mod menu;
pub mod ai;

// Réexport pour commodité
pub use ai::agent::{AIGameState, Action as AIAction};

#[derive(States, Default, Debug, Clone, PartialEq, Eq, Hash)]
pub enum GameState {
    #[default]
    Menu,
    Playing,
    Training,
    GameOver,
}

#[derive(Resource, Default, Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum GameMode {
    #[default]
    Human,
    AI,
    Training,
}

pub const CANVAS_SIZE: Vec2 = Vec2::new(480., 270.);
pub const PIPE_SPEED: f32 = 150.;

#[derive(Event)]
pub struct EndGame;
