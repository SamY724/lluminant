use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum Strategy {
    Pure(usize),
    Mixed(Vec<f32>),
    Behavioral { decision_tree: Vec<StrategyNode> },
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StrategyNode {
    pub condition: String,
    pub action_probabilities: Vec<f32>,
    pub children: Vec<StrategyNode>,
}

impl Strategy {
    pub fn uniform_random(num_actions: usize) -> Self {
        let prob = 1.0 / num_actions as f32;
        Strategy::Mixed(vec![prob; num_actions])
    }

    pub fn pure(action: usize) -> Self {
        Strategy::Pure(action)
    }

    pub fn sample_action(&self, rng: &mut impl rand::Rng) -> usize {
        match self {
            Strategy::Pure(action) => *action,
            Strategy::Mixed(probs) => {
                let r: f32 = rng.gen();
                let mut cumulative = 0.0;
                for (i, &prob) in probs.iter().enumerate() {
                    cumulative += prob;
                    if r <= cumulative {
                        return i;
                    }
                }
                probs.len() - 1
            }
            Strategy::Behavioral { .. } => {
                todo!("Implement behavioral strategy sampling")
            }
        }
    }
}
