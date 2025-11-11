use super::types::*;

pub trait Agent {
    fn act(&mut self, observation: &Observation) -> Action;
    fn update(&mut self, reward: f32, next_observation: &Observation, done: bool);
    fn reset(&mut self);
}

#[derive(Debug, Clone)]
pub struct RandomAgent {
    pub id: AgentId,
    action_space_size: usize,
}

impl RandomAgent {
    pub fn new(id: AgentId, action_space_size: usize) -> Self {
        Self {
            id,
            action_space_size,
        }
    }
}

impl Agent for RandomAgent {
    fn act(&mut self, _observation: &Observation) -> Action {
        use rand::Rng;
        let mut rng = rand::thread_rng();
        Action::Discrete(rng.gen_range(0..self.action_space_size as i32))
    }

    fn update(&mut self, _reward: f32, _next_observation: &Observation, _done: bool) {
        // Random agents don't learn
    }

    fn reset(&mut self) {
        // Nothing to reset for random agents
    }
}
