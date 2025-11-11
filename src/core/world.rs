use rand::{Rng, SeedableRng};
use rand_chacha::ChaCha8Rng;

use super::types::{Action, AgentInfo, Observation, Seed, StepResult, Timestep};

pub struct World {
    rng: ChaCha8Rng,
    step_count: u64,
    n_agents: usize,
}

impl World {
    pub fn new(seed: Seed, n_agents: usize) -> Self {
        Self {
            rng: ChaCha8Rng::seed_from_u64(seed),
            step_count: 0,
            n_agents,
        }
    }

    pub fn reset(&mut self, seed: Seed) -> Vec<Observation> {
        self.rng = ChaCha8Rng::seed_from_u64(seed);
        self.step_count = 0;

        (0..self.n_agents)
            .map(|_| Observation::Vector(vec![self.rng.gen::<f32>(), self.rng.gen::<f32>()]))
            .collect()
    }

    pub fn step(&mut self, _actions: &[Action]) -> StepResult {
        self.step_count += 1;

        let observations = (0..self.n_agents)
            .map(|_| Observation::Vector(vec![self.rng.gen::<f32>(), self.rng.gen::<f32>()]))
            .collect();

        let rewards = (0..self.n_agents).map(|_| self.rng.gen::<f32>()).collect();

        let dones = vec![false; self.n_agents];

        let info = (0..self.n_agents)
            .map(|id| AgentInfo {
                id,
                position: Some((self.rng.gen::<f32>(), self.rng.gen::<f32>())),
                energy: Some(self.rng.gen::<f32>()),
                metadata: std::collections::HashMap::new(),
            })
            .collect();

        StepResult {
            observations,
            rewards,
            dones,
            info,
        }
    }

    pub fn step_count(&self) -> Timestep {
        self.step_count
    }
}
