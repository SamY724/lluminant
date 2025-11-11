use rand_chacha::ChaCha8Rng;
use rand::{SeedableRng, Rng};

#[derive(Debug, Clone)]
pub enum Action {
    Discrete(i32),
    Continuous(Vec<f32>),
}

#[derive(Debug, Default)]
pub struct StepResult {
    pub observations: Vec<Vec<f32>>,
    pub rewards: Vec<f32>,
    pub dones: Vec<bool>,
}

pub struct World {
    rng: ChaCha8Rng,
    step_count: u64,
    n_agents: usize,
}

impl World {
    pub fn new(seed: u64, n_agents: usize) -> Self {
        Self {
            rng: ChaCha8Rng::seed_from_u64(seed),
            step_count: 0,
            n_agents,
        }
    }

    pub fn reset(&mut self, seed: u64) -> Vec<Vec<f32>> {
        self.rng = ChaCha8Rng::seed_from_u64(seed);
        self.step_count = 0;

        (0..self.n_agents)
            .map(|_| vec![self.rng.gen::<f32>(), self.rng.gen::<f32>()])
            .collect()
    }

    pub fn step(&mut self, _actions: &[Action]) -> StepResult {
        self.step_count += 1;

        let observations = (0..self.n_agents)
            .map(|_| vec![self.rng.gen::<f32>(), self.rng.gen::<f32>()])
            .collect();

        let rewards = (0..self.n_agents)
            .map(|_| self.rng.gen::<f32>())
            .collect();

        let dones = vec![false; self.n_agents];

        StepResult {
            observations,
            rewards,
            dones,
        }
    }

    pub fn step_count(&self) -> u64 {
        self.step_count
    }
}