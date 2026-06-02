use bevy::prelude::*;
use crate::{EndGame, GameMode, GameState, ai::{AIAgent, TrainingState}, player::Player, score::{Score, ScorePoint}};

/// Plugin d'entraînement
pub struct TrainingPlugin;

pub fn update_ai_learning(
    mut query: Query<&mut AIAgent, With<Player>>,
    mut training_state: ResMut<TrainingState>,
    game_mode: Res<GameMode>,
) {
    if *game_mode != GameMode::Training {
        return;
    }

    for mut ai_agent in query.iter_mut() {
        let reward = 0.01;
        training_state.current_episode_reward += reward;
        if let (Some(last_state), Some(last_action)) = (ai_agent.last_state, ai_agent.last_action) {
            let next_state = last_state; 
            ai_agent.agent.learn(last_state, last_action, reward, next_state, false);
        }
    }
}

pub fn on_score_point(
    _: On<ScorePoint>,
    mut query: Query<&mut AIAgent, With<Player>>,
    mut training_state: ResMut<TrainingState>,
    game_mode: Res<GameMode>,
) {
    if *game_mode != GameMode::Training {
        return;
    }

    for mut ai_agent in query.iter_mut() {
        let reward = 10.0;
        training_state.current_episode_reward += reward;

        if let (Some(last_state), Some(last_action)) = (ai_agent.last_state, ai_agent.last_action) {
            let next_state = last_state; 
            ai_agent.agent.learn(last_state, last_action, reward, next_state, false);
        }
    }
}

pub fn on_game_over(
    _: On<EndGame>,
    mut query: Query<&mut AIAgent, With<Player>>,
    mut training_state: ResMut<TrainingState>,
    mut game_state: ResMut<NextState<GameState>>,
    game_mode: Res<GameMode>,
    score: Res<Score>,
) {
    if *game_mode != GameMode::Training {
        return;
    }

    for mut ai_agent in query.iter_mut() {
        let reward = -5.0;
        training_state.current_episode_reward += reward;

        if let (Some(last_state), Some(last_action)) = (ai_agent.last_state, ai_agent.last_action) {
            ai_agent.agent.learn(last_state, last_action, reward, last_state, true);
        }

        training_state.current_episode_score = score.0 as usize;
        
        ai_agent.agent.exploration_rate *= 0.99;
        if ai_agent.agent.exploration_rate < 0.05 {
            ai_agent.agent.exploration_rate = 0.05;
        }
        
        let epsilon = ai_agent.agent.exploration_rate;
        println!(
            "Episode: {}/{} | Score: {} | Reward: {:.2} | Epsilon: {:.3}",
            training_state.current_episode + 1,
            training_state.total_episodes,
            training_state.current_episode_score,
            training_state.current_episode_reward,
            epsilon,
        );
        
        match ai_agent.agent.save() {
            Ok(_) => println!("Model saved !"),
            Err(e) => println!("Model save failed : {}", e)
        }
    }

    training_state.current_episode += 1;
    
    if training_state.current_episode >= training_state.total_episodes {
        println!(
            "🎉 Training complete! {} episodes done.",
            training_state.current_episode
        );
        game_state.set(GameState::Menu);
    } else {
        training_state.current_episode_reward = 0.0;
        training_state.current_episode_score = 0;
    }
}

impl Plugin for TrainingPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(FixedUpdate, update_ai_learning.run_if(in_state(GameState::Training)))
        .add_observer(on_score_point)
        .add_observer(on_game_over);
    }
}