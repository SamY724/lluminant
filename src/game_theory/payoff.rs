use crate::core::types::*;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PayoffMatrix {
    pub players: usize,
    pub actions_per_player: Vec<usize>,
    pub payoffs: Vec<Vec<f32>>,
}

impl PayoffMatrix {
    pub fn new(players: usize, actions_per_player: Vec<usize>) -> Self {
        let total_outcomes = actions_per_player.iter().product();
        let payoffs = vec![vec![0.0; total_outcomes]; players];

        Self {
            players,
            actions_per_player,
            payoffs,
        }
    }

    pub fn get_payoff(&self, player: usize, action_profile: &[usize]) -> f32 {
        let index = self.action_profile_to_index(action_profile);
        self.payoffs[player][index]
    }

    pub fn set_payoff(&mut self, player: usize, action_profile: &[usize], payoff: f32) {
        let index = self.action_profile_to_index(action_profile);
        self.payoffs[player][index] = payoff;
    }

    fn action_profile_to_index(&self, action_profile: &[usize]) -> usize {
        let mut index = 0;
        let mut multiplier = 1;

        for (&action, &num_actions) in action_profile.iter().zip(&self.actions_per_player) {
            index += action * multiplier;
            multiplier *= num_actions;
        }

        index
    }
}
