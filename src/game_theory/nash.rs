use super::{PayoffMatrix, Strategy};

pub trait NashSolver {
    fn find_equilibrium(&self, payoff_matrix: &PayoffMatrix) -> Vec<Strategy>;
}

pub struct IterativeNashSolver {
    max_iterations: usize,
    tolerance: f32,
}

impl IterativeNashSolver {
    pub fn new(max_iterations: usize, tolerance: f32) -> Self {
        Self {
            max_iterations,
            tolerance,
        }
    }
}

impl NashSolver for IterativeNashSolver {
    fn find_equilibrium(&self, _payoff_matrix: &PayoffMatrix) -> Vec<Strategy> {
        todo!("Implement Nash equilibrium solver")
    }
}
