pub mod agent;
pub mod dqn;
pub mod training;

pub use agent::{AIAgent, AIGameState, QAgent};

#[derive(bevy::ecs::resource::Resource)]
pub struct TrainingState {
    pub current_episode: usize,
    pub total_episodes: usize,
    pub current_episode_reward: f32,
    pub current_episode_score: usize,
}

impl Default for TrainingState {
    fn default() -> Self {
        Self {
            current_episode: 0,
            total_episodes: 100,
            current_episode_reward: 0.0,
            current_episode_score: 0,
        }
    }
}