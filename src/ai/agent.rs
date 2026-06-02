use candle_core::{DType, Device, Tensor};
use candle_nn::{AdamW, Module, Optimizer, ParamsAdamW, VarBuilder, VarMap};
use serde::{Deserialize, Serialize};
use bevy::prelude::Component;

use crate::ai::dqn::DQN;

/// État discret du jeu pour l'IA
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct AIGameState {
    pub bird_height: f32,
    pub bird_speed: f32,
    pub pipe_top_height: f32,
    pub pipe_distance: f32
}

impl Into<Tensor> for AIGameState {
    fn into(self) -> Tensor {
        Tensor::from_slice(&[self.bird_height, self.bird_speed, self.pipe_top_height, self.pipe_distance], (1, 4), &Device::cuda_if_available(0).unwrap()).unwrap()
    }
}

impl AIGameState {
    pub fn normalize(bird_y: f32, bird_speed: f32, pipe_top_y: f32, pipe_x: f32, bird_x: f32, canvas_height: f32, canvas_width: f32) -> Self {
        let normalized_bird = ((bird_y + canvas_height / 2.0) / canvas_height).clamp(0.0, 1.0);

        let normalized_speed = ((bird_speed + 300.0) / 600.0).clamp(0.0, 1.0);

        let normalized_pipe = ((pipe_top_y + canvas_height / 2.0) / canvas_height).clamp(0.0, 1.0);

        let distance = (pipe_x - bird_x).max(0.0);
        let normalized_distance = (distance / (canvas_width * 0.5)).clamp(0.0, 1.0);

        AIGameState {
            bird_height: normalized_bird,
            bird_speed: normalized_speed,
            pipe_top_height: normalized_pipe,
            pipe_distance: normalized_distance,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Action {
    DoNothing = 0,
    Jump = 1,
}

impl Action {
    pub fn as_index(&self) -> usize {
        *self as usize
    }

    pub fn from_index(idx: usize) -> Option<Self> {
        match idx {
            0 => Some(Action::DoNothing),
            1 => Some(Action::Jump),
            _ => None,
        }
    }
}

pub struct QAgent {
    pub dqn: DQN,
    pub learning_rate: f32,
    pub discount_factor: f32,
    pub exploration_rate: f32,
    pub varmap: VarMap,
    device: Device,
    optimizer: AdamW,
}

impl QAgent {
    pub fn new(learning_rate: f32, discount_factor: f32, exploration_rate: f32) -> candle_core::Result<Self> {
        let device = Device::cuda_if_available(0).unwrap();
        let varmap = VarMap::new();
        let vb = VarBuilder::from_varmap(&varmap, DType::F32, &device);
        let dqn = DQN::new(vb)?;
        let optimizer = AdamW::new(varmap.all_vars(), ParamsAdamW{lr: learning_rate as f64, ..Default::default()})?;
        Ok(QAgent {
            dqn: dqn,
            learning_rate,
            discount_factor,
            exploration_rate,
            varmap: varmap,
            device: device,
            optimizer: optimizer,
        })
    }

    fn next_random(seed: u64) -> (f32, u64) {
        let mut state = seed;
        state ^= state << 13;
        state ^= state >> 7;
        state ^= state << 17;
        (((state >> 33) as f32) / (u32::MAX as f32), state)
    }

    /// Mettre à jour la Q-table avec l'équation Q-Learning
    pub fn learn(&mut self, state: AIGameState, action: Action, reward: f32, next_state: AIGameState, done: bool) {
        let state_tensor = state.into();
        let next_state_tensor = next_state.into();


        let prediction = self.dqn.forward(&state_tensor).unwrap();
        let next_prediction = self.dqn.forward(&next_state_tensor).unwrap();

        let max_next_q = next_prediction.max_all().unwrap().to_scalar::<f32>().unwrap();
        let target_value = if done {
            reward
        } else {
            reward + self.discount_factor * max_next_q
        };

        let mut target = prediction.to_vec2::<f32>().unwrap();
        target[0][action.as_index()] = target_value;

        let flat: Vec<f32> = target.into_iter().flatten().collect();
        let target_tensor = Tensor::from_slice(&flat, (1, 2), &self.device).unwrap();

        let loss = candle_nn::loss::mse(&prediction, &target_tensor).unwrap();

        self.optimizer.backward_step(&loss).unwrap();
    }

    /// Sélectionner une action avec ε-greedy
    pub fn select_action(&self, state: AIGameState, rng: &mut impl rand::Rng) -> candle_core::Result<Action> {
        let random = {
            let seed: u64 = rng.next_u64();
            let (val, _) = Self::next_random(seed);
            val
        };
        if random < self.exploration_rate {
            // Exploration
            let seed = rng.next_u64();
            let (r, _) = Self::next_random(seed);
            if r > 0.5 {
                Ok(Action::Jump)
            } else {
                Ok(Action::DoNothing)
            }
        } else {
            let prediction_tensor = self.dqn.forward(&state.into())?;
            let prediction = prediction_tensor.to_vec1::<f32>()?;
            if prediction[1] > prediction[0] {
                Ok(Action::Jump)
            } else {
                Ok(Action::DoNothing)
            }
        }
    }

    /// Sélectionner la meilleure action (inférence)
    pub fn best_action(&self, state: AIGameState) -> candle_core::Result<Action> {
        let q_values = self.dqn.forward(&state.into())?.to_vec1::<f32>()?;
        if q_values[1] > q_values[0] {
            Ok(Action::Jump)
        } else {
            Ok(Action::DoNothing)
        }
    }

    pub fn select_action_training(&self) -> Action {
        let rng = rand::random_bool(0.5);
        if rng {
            Action::Jump
        } else {
            Action::DoNothing
        }
    }

    const SAVE_PATH: &str = "assets/weights.safetensors";

    pub fn save(&self) -> candle_core::Result<()> {
        self.varmap.save(Self::SAVE_PATH)?;
        Ok(())
    }

    pub fn load(learning_rate: f32, discount_factor: f32, exploration_rate: f32) -> candle_core::Result<Self> {
        let device = Device::cuda_if_available(0).unwrap();
        let mut varmap = VarMap::new();
        let vb = VarBuilder::from_varmap(&varmap, DType::F32, &device);
        let dqn = DQN::new(vb)?;
        let optimizer = AdamW::new(varmap.all_vars(), ParamsAdamW{lr: learning_rate as f64, ..Default::default()})?;
        varmap.load(Self::SAVE_PATH)?;

        let q_agent = QAgent {
            dqn: dqn,
            learning_rate,
            discount_factor,
            exploration_rate,
            varmap: varmap,
            device: device,
            optimizer: optimizer,
        };
        Ok(q_agent)
    }
}

#[derive(Component)]
pub struct AIAgent {
    pub agent: QAgent,
    pub is_training: bool,
    pub last_state: Option<AIGameState>,
    pub last_action: Option<Action>,
}

impl AIAgent {
    pub fn new(agent: QAgent, is_training: bool) -> Self {
        AIAgent {
            agent,
            is_training,
            last_state: None,
            last_action: None,
        }
    }
}
